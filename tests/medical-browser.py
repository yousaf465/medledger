"""Run after npm run build:web; needs Playwright and an installed Chrome browser."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import json, os, re, shutil, subprocess
root=Path(__file__).resolve().parent.parent
output=root/'out'/'browser-checks';output.mkdir(parents=True,exist_ok=True)
executable=os.environ.get('CHROME_PATH') or shutil.which('google-chrome') or shutil.which('chromium')
server=subprocess.Popen(['node',str(root/'tests/medical-browser-server.cjs')],cwd=root,stdout=subprocess.PIPE,text=True)
try:
 fixture=json.loads(server.stdout.readline())
 base=fixture['url']
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=executable,args=['--no-sandbox'])
  context=browser.new_context(viewport={'width':1440,'height':1100})
  response=context.request.post(base+'/api/login',headers={'Origin':base,'X-MedLedger-Web':'1'},data={'username':'admin','password':fixture['password']})
  assert response.status==200
  page=context.new_page(); errors=[]
  page.on('pageerror',lambda e:errors.append(str(e)))
  page.goto(base);page.get_by_role('button',name='Medical profiles',exact=True).click()
  page.get_by_label('Find employee by clock ID or partial name').fill('001')
  page.get_by_role('button',name='Start hiring checklist',exact=True).click()
  page.get_by_text('Hiring laboratory and imaging checklist',exact=True).wait_for()
  assert page.get_by_role('button',name='Review & issue fitness',exact=True).is_disabled()
  for i,label in enumerate(['CBC','LFT','RFTs','Hep B','Hep C','HIV','CXR']):
   page.get_by_role('button',name='Add lab / CXR report',exact=True).click()
   print('LAB_FORM_DEBUG',page.locator('.medicaldetail').inner_text()[-1800:],flush=True)
   print('LAB_FORM_HTML',page.locator('.medicaldetail').inner_html()[-3000:],flush=True)
   page.get_by_label('Purpose',exact=True).select_option('hiring')
   page.get_by_label('Hiring test',exact=True).select_option(label=label)
   page.get_by_label('Result / laboratory notes',exact=True).fill('Test fixture: laboratory report reviewed for '+label)
   if i==0:
    page.get_by_label('Scanned report',exact=False).set_input_files({'name':'CBC.pdf','mimeType':'application/pdf','buffer':b'%PDF-1.4\nTest report\n%%EOF'})
   page.get_by_role('button',name='Save record',exact=True).click()
   page.get_by_role('heading',name='Add laboratory / imaging report',exact=True).wait_for(state='hidden')
  page.get_by_role('button',name='Review & issue fitness',exact=True).click()
  page.get_by_label('Decision',exact=True).select_option('Fit')
  page.get_by_label('Designation',exact=True).fill('Medical Officer')
  page.get_by_label('Professional registration number',exact=True).fill('TEST-123')
  page.get_by_label('I have assessed this employee',exact=False).check()
  page.get_by_role('button',name='Record fitness decision',exact=True).click()
  page.get_by_role('button',name='View / print',exact=True).click()
  page.locator('.medical-certificate').wait_for()
  page.pdf(path=str(output/'fitness-check.pdf'),prefer_css_page_size=True,print_background=True)
  page.screenshot(path=str(output/'fitness-check.png'),full_page=True)
  page.get_by_role('button',name='Close certificate',exact=True).click()
  with page.expect_download() as info:
   page.get_by_role('button',name='CBC.pdf',exact=True).click()
  assert info.value.suggested_filename=='CBC.pdf'
  page.get_by_role('button',name='Monthly sampling',exact=True).click()
  page.get_by_role('button',name='Draw and save this month’s list',exact=True).click()
  page.get_by_role('button',name='Record collection',exact=True).first.wait_for()
  assert page.locator('.monthlysampling table').first.locator('tbody tr').count()==5
  page.get_by_role('button',name='Record collection',exact=True).first.click()
  page.get_by_role('button',name='Confirm sample collected',exact=True).click()
  page.get_by_text('Collected',exact=True).wait_for()
  page.screenshot(path=str(output/'sampling-check.png'),full_page=True)
  context.add_init_script("localStorage.setItem('medledger-appearance',JSON.stringify({theme:'black',font:'Arial',size:120}))")
  page.set_viewport_size({'width':412,'height':915});page.reload()
  page.get_by_role('button',name='Medical profiles',exact=True).click()
  page.get_by_label('Find employee by clock ID or partial name').fill('001')
  page.screenshot(path=str(output/'medical-mobile-check.png'),full_page=True)
  assert not errors,errors
  pdf=(output/'fitness-check.pdf').read_bytes()
  assert len(re.findall(rb'/Type\s*/Page(?:\s|/)',pdf))==1,'Certificate should fit one A4 page for the fixture'
  print(json.dumps({'browser_checks':'passed','sample_size':5,'hiring_tests':7,'certificate_pdf':str(output/'fitness-check.pdf'),'page_errors':errors}))
  browser.close()
finally:
 server.terminate()
 server.wait(timeout=15)
