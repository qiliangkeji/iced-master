package rs.iced.demo;

import android.app.NativeActivity;
import android.content.Context;
import android.os.Build;
import android.os.Bundle;
import android.os.ParcelFileDescriptor;
import android.text.Editable;
import android.text.InputType;
import android.text.SpannableStringBuilder;
import android.util.Log;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import android.window.OnBackInvokedDispatcher;
import android.widget.EditText;
import android.widget.FrameLayout;

import java.io.BufferedOutputStream;
import java.io.DataOutputStream;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;

/**
 * A {@link NativeActivity} that can host a software keyboard.
 *
 * <p>{@code NativeActivity} never creates an {@code InputConnection}, so no IME
 * can attach to it. This activity adds a 1x1 invisible {@link EditText}: when a
 * text widget in iced gains focus, Rust asks the activity to focus that editor
 * and show the keyboard. The editor's input connection forwards every edit to
 * Rust through a socket pair, where it becomes an iced input method event.
 *
 * <p>Wire format (big endian, written with {@link DataOutputStream}):
 *
 * <pre>
 *   'C' + length + text   commit text
 *   'P' + length + text   composing (preedit) text
 *   'F' + length(0)       composing finished
 *   'D' + length + count  delete characters
 *   'K' + length + code   key press (13 = enter, 8 = backspace)
 *   'H' + length(0)       keyboard hidden
 *   'B' + length(0)       back button pressed
 * </pre>
 */
public class IcedActivity extends NativeActivity {
    private static final String TAG = "iced-ime";

    private EditText editor;
    private InputMethodManager inputMethodManager;
    private DataOutputStream messages;
    private ParcelFileDescriptor imeDescriptor;
    private boolean keyboardVisible;
    private int navigationBarHeight;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        inputMethodManager =
                (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);

        editor = new ImeEditor(this);
        editor.setAlpha(0.0f);
        editor.setCursorVisible(false);
        editor.setBackground(null);
        editor.setInputType(InputType.TYPE_CLASS_TEXT
                | InputType.TYPE_TEXT_FLAG_MULTI_LINE
                | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);

        // Keep it out of the way: one pixel in the top-left corner, shifted
        // slightly off-screen so it can never swallow a touch.
        FrameLayout.LayoutParams params = new FrameLayout.LayoutParams(1, 1);
        params.leftMargin = -2;
        params.topMargin = -2;

        addContentView(editor, params);

        watchKeyboard();

        // Apps targeting API 33+ never see `onBackPressed`: the system
        // dispatches back through an `OnBackInvokedCallback`.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::handleBack);
        }
    }

    /**
     * Reports the real visibility of the IME to Rust.
     *
     * <p>The system can hide the keyboard without telling the activity — the
     * back button, for instance — and the input connection is not closed in
     * that case. The window insets, on the other hand, always change when the
     * IME appears or disappears.
     */
    private void watchKeyboard() {
        getWindow().getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
            boolean visible;

            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                visible = insets.isVisible(WindowInsets.Type.ime());
            } else {
                int bottom = insets.getSystemWindowInsetBottom();

                if (bottom < navigationBarHeight || navigationBarHeight == 0) {
                    navigationBarHeight = Math.max(navigationBarHeight, bottom);
                }

                visible = bottom > navigationBarHeight;
            }

            if (visible != keyboardVisible) {
                keyboardVisible = visible;
                Log.i(TAG, "keyboard visible: " + visible);
                send(visible ? 'S' : 'H', "");
            }

            return insets;
        });
    }

    /**
     * Takes ownership of the write end of the socket pair created by Rust.
     *
     * <p>Called from the native thread through JNI.
     */
    public void setImeFd(int fd) {
        try {
            // Keep the descriptor in a field: a `ParcelFileDescriptor` closes
            // the file descriptor when it is finalized, and a local would be
            // collected while the stream is still in use.
            imeDescriptor = ParcelFileDescriptor.adoptFd(fd);
            messages = new DataOutputStream(new BufferedOutputStream(
                    new FileOutputStream(imeDescriptor.getFileDescriptor())));
        } catch (Throwable error) {
            Log.e(TAG, "cannot adopt the IME socket", error);
        }
    }

    /** Shows the software keyboard. Called from Rust through JNI. */
    public void showKeyboard() {
        runOnUiThread(() -> {
            if (editor == null) {
                return;
            }

            editor.setFocusableInTouchMode(true);
            editor.requestFocus();

            // The window may not have finished gaining focus in the same
            // frame; posting gives the view root a chance to settle.
            editor.postDelayed(
                    () -> inputMethodManager.showSoftInput(
                            editor, InputMethodManager.SHOW_IMPLICIT),
                    50);
        });
    }

    /** Hides the software keyboard. Called from Rust through JNI. */
    public void hideKeyboard() {
        runOnUiThread(() -> {
            if (editor == null) {
                return;
            }

            inputMethodManager.hideSoftInputFromWindow(editor.getWindowToken(), 0);
            editor.clearFocus();
        });
    }

    @Override
    public void onBackPressed() {
        handleBack();
    }

    /** The single place where "back" is handled, whatever dispatched it. */
    private void handleBack() {
        Log.i(TAG, "back, keyboardVisible=" + keyboardVisible);

        if (editor != null && keyboardVisible) {
            hideKeyboard();
            send('H', "");

            return;
        }

        // Let iced decide: this turns into `window::Event::CloseRequested`.
        send('B', "");
    }

    private synchronized void send(char tag, String payload) {
        if (messages == null) {
            return;
        }

        try {
            byte[] bytes = payload.getBytes(StandardCharsets.UTF_8);

            messages.writeByte(tag);
            messages.writeInt(bytes.length);
            messages.write(bytes);
            messages.flush();
        } catch (Throwable error) {
            Log.e(TAG, "cannot reach the native side", error);
        }
    }

    /** The invisible editor that owns the input connection. */
    private final class ImeEditor extends EditText {
        ImeEditor(Context context) {
            super(context);
        }

        @Override
        public boolean onCheckIsTextEditor() {
            return true;
        }

        @Override
        public InputConnection onCreateInputConnection(EditorInfo outAttrs) {
            outAttrs.inputType = InputType.TYPE_CLASS_TEXT
                    | InputType.TYPE_TEXT_FLAG_MULTI_LINE
                    | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
            outAttrs.imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI
                    | EditorInfo.IME_FLAG_NO_FULLSCREEN;

            return new Bridge(this);
        }
    }

    /**
     * Forwards input method edits to Rust.
     *
     * <p>A shadow buffer keeps {@code getTextBeforeCursor} and friends
     * plausible for IMEs that inspect the surrounding text.
     */
    private final class Bridge extends BaseInputConnection {
        private final SpannableStringBuilder buffer = new SpannableStringBuilder();
        private int composing = -1;

        Bridge(View view) {
            super(view, true);
        }

        @Override
        public Editable getEditable() {
            return buffer;
        }

        // `BaseInputConnection` keeps its own `Editable`, which stays null
        // here, so the text queries an IME makes have to be answered from the
        // shadow buffer directly.

        @Override
        public CharSequence getTextBeforeCursor(int length, int flags) {
            int end = buffer.length();
            int start = Math.max(0, end - length);

            return buffer.subSequence(start, end);
        }

        @Override
        public CharSequence getTextAfterCursor(int length, int flags) {
            return "";
        }

        @Override
        public CharSequence getSelectedText(int flags) {
            return null;
        }

        @Override
        public int getCursorCapsMode(int reqModes) {
            return 0;
        }

        @Override
        public boolean commitText(CharSequence text, int newCursorPosition) {
            if (text == null) {
                return true;
            }

            if (composing >= 0) {
                buffer.replace(composing, buffer.length(), text);
                composing = -1;
            } else {
                buffer.append(text);
            }

            Log.i(TAG, "commit: " + text);
            send('C', text.toString());

            return true;
        }

        @Override
        public boolean setComposingText(CharSequence text, int newCursorPosition) {
            CharSequence value = text == null ? "" : text;

            if (composing < 0) {
                composing = buffer.length();
            }

            buffer.replace(composing, buffer.length(), value);
            send('P', value.toString());

            return true;
        }

        @Override
        public boolean finishComposingText() {
            // Hiding the keyboard (back button, tapping outside, the IME
            // itself) drops the connection without ever calling
            // `commitText`, so whatever the IME was composing has to be
            // committed here or the text is lost with the preedit.
            if (composing >= 0 && composing < buffer.length()) {
                String text = buffer.subSequence(composing, buffer.length()).toString();
                composing = -1;
                send('F', "");

                if (!text.isEmpty()) {
                    Log.i(TAG, "commit (composing): " + text);
                    send('C', text);
                }
            } else {
                composing = -1;
                send('F', "");
            }

            return true;
        }

        @Override
        public boolean deleteSurroundingText(int beforeLength, int afterLength) {
            if (beforeLength > 0) {
                int start = Math.max(0, buffer.length() - beforeLength);
                buffer.delete(start, buffer.length());
                send('D', Integer.toString(beforeLength));
            }

            return true;
        }

        @Override
        public boolean sendKeyEvent(KeyEvent event) {
            if (event.getAction() == KeyEvent.ACTION_DOWN) {
                switch (event.getKeyCode()) {
                    case KeyEvent.KEYCODE_ENTER:
                    case KeyEvent.KEYCODE_NUMPAD_ENTER:
                        send('K', "13");
                        break;
                    case KeyEvent.KEYCODE_DEL:
                        send('K', "8");
                        break;
                    default:
                        int unicode = event.getUnicodeChar();
                        if (unicode != 0) {
                            send('C', new String(Character.toChars(unicode)));
                        }
                }
            }

            return true;
        }

        @Override
        public boolean performEditorAction(int actionCode) {
            send('K', "13");

            return true;
        }

        @Override
        public void closeConnection() {
            // The IME dropped the session: the back button, another app
            // stealing focus, the keyboard being switched...
            finishComposingText();

            send('H', "");

            super.closeConnection();
        }
    }
}
