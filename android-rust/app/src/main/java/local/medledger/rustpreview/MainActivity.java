package local.medledger.rustpreview;

import com.google.androidgamesdk.GameActivity;

/** Android IME host only. All screens, records and synchronization are implemented in Rust. */
public final class MainActivity extends GameActivity {
    static { System.loadLibrary("medledger_android"); }
}
