package app.real.studio;

import android.app.*;
import android.content.*;
import android.os.*;

/** Keeps the phone from putting Real to sleep while an AI builds, and says so in a notification. */
public final class Stay extends Service {
    private PowerManager.WakeLock lock;
    /** Still wanted, and up with its notification. Both only change on the main thread. */
    private static boolean wanted, up;
    /** Android may refuse this. Real then just goes to sleep like any other app. */
    static void start(Context c) { wanted = true; try { c.startForegroundService(new Intent(c, Stay.class)); } catch (RuntimeException e) { wanted = false; } }
    /** Android ends an app that takes a service back before its notification was up, so one on its way stops itself. */
    static void stop(Context c) { wanted = false; if (up) c.stopService(new Intent(c, Stay.class)); }
    @Override public IBinder onBind(Intent i) { return null; }
    @Override public int onStartCommand(Intent i, int flags, int id) {
        getSystemService(NotificationManager.class).createNotificationChannel(new NotificationChannel("ai", "Building in the background", NotificationManager.IMPORTANCE_LOW));
        PendingIntent open = PendingIntent.getActivity(this, 0, new Intent(this, MainActivity.class), PendingIntent.FLAG_IMMUTABLE);
try { startForeground(1, new Notification.Builder(this, "ai").setSmallIcon(android.R.drawable.ic_menu_edit).setContentTitle("Real is ready to build").setContentText("Your AI can keep building. Tap to open Real.").setContentIntent(open).setOngoing(true).build()); up = true; } catch (RuntimeException e) { wanted = false; }
        if (!wanted) { stopSelf(); return START_NOT_STICKY; }
        if (lock == null) { lock = getSystemService(PowerManager.class).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "real:ai"); lock.acquire(6 * 3600_000L); }
        return START_NOT_STICKY;
    }
    @Override public void onTaskRemoved(Intent i) { stopSelf(); }
    @Override public void onDestroy() { up = false; if (lock != null && lock.isHeld()) lock.release(); super.onDestroy(); }
}
