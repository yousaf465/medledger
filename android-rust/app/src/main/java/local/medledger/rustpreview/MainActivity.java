package local.medledger.rustpreview;

import android.app.AlertDialog;
import android.content.DialogInterface;
import android.text.InputType;
import android.widget.EditText;
import com.google.androidgamesdk.GameActivity;

/** Rust owns the clinic screens and records; Android supplies its native text editor/IME. */
public final class MainActivity extends GameActivity {
    static { System.loadLibrary("medledger_android"); }
    private static native void deliverText(String key, String value);

    public void editText(String key, String title, String current, boolean secret) {
        runOnUiThread(() -> {
            EditText input = new EditText(this);
            input.setSingleLine(true);
            input.setInputType(secret ? InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD
                                     : InputType.TYPE_CLASS_TEXT);
            input.setText(current);
            input.setSelection(input.length());
            int padding = (int) (20 * getResources().getDisplayMetrics().density);
            AlertDialog dialog = new AlertDialog.Builder(this).setTitle(title).setView(input)
                .setPositiveButton("Save", (d, which) -> deliverText(key, input.getText().toString()))
                .setNegativeButton("Cancel", null).create();
            dialog.setOnShowListener(d -> {
                input.requestFocus();
                dialog.getWindow().setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE);
            });
            dialog.show();
        });
    }
}
