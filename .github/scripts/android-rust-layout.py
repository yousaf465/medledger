"""Exercise the Rust Android issue screen with a disposable local clinic."""
import csv
import re
import subprocess
import time
from pathlib import Path


def run(*args):
    return subprocess.check_output(args, text=True).strip()


def screen_size():
    matches = re.findall(r'(\d+)x(\d+)', run('adb', 'shell', 'wm', 'size'))
    return tuple(map(int, matches[-1]))


def snap(name):
    run('adb', 'shell', 'screencap', '-p', '/sdcard/screen.png')
    subprocess.check_call(['adb', 'pull', '/sdcard/screen.png', f'{name}.png'], stdout=subprocess.DEVNULL)
    rows = list(csv.DictReader(run('tesseract', f'{name}.png', 'stdout', 'tsv').splitlines(), delimiter='\t'))
    groups = {}
    for row in rows:
        text = (row['text'] or '').strip()
        if text:
            key = tuple(row[k] for k in ('page_num', 'block_num', 'par_num', 'line_num'))
            groups.setdefault(key, []).append(row)
    return list(groups.values())


def tap_label(phrase, *, below=False, exact=False, name='screen'):
    groups = snap(name)
    for group in groups:
        line = ' '.join(r['text'] for r in group)
        if (line.strip().casefold() == phrase.casefold() if exact else phrase.casefold() in line.casefold()):
            # OCR often groups the Menu button and adjacent page title on one line.
            if len(phrase.split()) == 1:
                exact_word = [r for r in group if r['text'].strip().casefold() == phrase.casefold()]
                if exact_word:
                    group = exact_word
            x1 = min(int(r['left']) for r in group)
            x2 = max(int(r['left']) + int(r['width']) for r in group)
            y1 = min(int(r['top']) for r in group)
            y2 = max(int(r['top']) + int(r['height']) for r in group)
            x = screen_size()[0] // 2 if below else (x1 + x2) // 2
            y = y2 + 65 if below else (y1 + y2) // 2
            print(f'Tap {phrase}: {line}, ({x}, {y})', flush=True)
            run('adb', 'shell', 'input', 'tap', str(x), str(y))
            time.sleep(2)
            return
    raise AssertionError(f'{phrase!r} missing in screen OCR: ' + ' | '.join(' '.join(r['text'] for r in g) for g in groups))


def check_visible(phrase, name):
    groups = snap(name)
    lines = [' '.join(r['text'] for r in g) for g in groups]
    assert any(phrase.casefold() in line.casefold() for line in lines), (phrase, lines)


def check_text(phrase, name):
    groups = snap(name)
    screen_text = ' '.join(' '.join(r['text'] for r in g) for g in groups)
    assert phrase.casefold() in screen_text.casefold(), (phrase, screen_text)


def scroll_down():
    width, height = screen_size()
    run('adb', 'shell', 'input', 'swipe', str(width // 2), str(int(height * .80)), str(width // 2), str(int(height * .28)), '350')
    time.sleep(1)


def edit(label, value, name):
    tap_label(label, below=True, name=name)
    run('adb', 'shell', 'input', 'text', value)
    run('adb', 'shell', 'input', 'keyevent', '4')  # dismiss keyboard, leave editor visible
    time.sleep(1)
    run('adb', 'shell', 'uiautomator', 'dump', '/sdcard/window.xml')
    xml = run('adb', 'shell', 'cat', '/sdcard/window.xml')
    match = re.search(r'text="SAVE"[^>]*bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', xml)
    assert match, xml
    x1, y1, x2, y2 = map(int, match.groups())
    run('adb', 'shell', 'input', 'tap', str((x1 + x2) // 2), str((y1 + y2) // 2))
    time.sleep(2)


if __name__ == '__main__':
    time.sleep(10)
    edit('Docker server URL', 'http://10.0.2.2:3000', 'wrong-port-url')
    edit('Administrator password', 'PreviewTestPasswordOnly2026', 'wrong-port-password')
    tap_label('Connect device', name='wrong-port-connect')
    check_text('MedLedger sync data', 'wrong-port-error')
    run('adb', 'shell', 'pm', 'clear', 'local.medledger.rustpreview')
    run('adb', 'shell', 'am', 'start', '-n', 'local.medledger.rustpreview/.MainActivity')
    time.sleep(10)
    edit('Docker server URL', 'http://10.0.2.2:8080', 'pair')
    edit('Administrator password', 'PreviewTestPasswordOnly2026', 'pair-password')
    tap_label('Connect device', name='connect')
    time.sleep(5)
    edit('Username', 'admin', 'sign-in-username')
    edit('Password', 'PreviewTestPasswordOnly2026', 'sign-in')
    snap('login')
    run('adb', 'shell', 'input', 'tap', '540', '1275')
    time.sleep(5)
    # Exercise a narrower display than the default emulator profile.
    run('adb', 'shell', 'wm', 'size', '720x1480')
    time.sleep(5)
    tap_label('Issue medicine', name='overview')
    groups = snap('issue-screen')
    screen_text = ' '.join(r['text'] for g in groups for r in g)
    for expected in ('Issue medicine', 'Search employees', 'Employee', 'Disease', 'Medicine 1'):
        assert expected.casefold() in screen_text.casefold(), (expected, screen_text)
    check_visible('Menu', 'issue-menu')
    scroll_down()
    check_visible('Search medicine', 'issue-medicine')
    for _ in range(3):
        scroll_down()
    check_visible('Confirm & create slip', 'issue-bottom')
    tap_label('Menu', name='open-menu')
    tap_label('Settings', name='choose-settings')
    check_visible('Make the clinic and printed slips your', 'settings-top')
    for _ in range(3):
        scroll_down()
    check_visible('Create private safety snapshot', 'settings-bottom')
    print('Phone layout, navigation reset and lower controls rendered after pairing and sign-in.', flush=True)
