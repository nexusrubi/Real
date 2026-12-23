package app.real.studio;

/** The Rust side (src/mobile.rs). Everything but init runs on the drawing thread. */
final class Core {
    static { System.loadLibrary("real"); }
    static native void init(Object context, String settings, String projects, String scratch);
    static native void start();
    static native void resize(float w, float h, float scale, float left, float top, float right, float bottom);
    static native void touch(int phase, int id, float x, float y);
    static native void text(String s);
    static native void key(int k);
    static native void picked(String kind, String path);
    static native void pause();
    static native boolean work();
    static native int frame();
    static native String ask();
}
