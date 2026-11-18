Remove 60 Hz mouse limit in window manipulation
--- kbfunc.c.orig	2026-11-18 05:18:21 UTC
+++ kbfunc.c
@@ -176,9 +176,6 @@ kbfunc_client_move_mb(void *ctx, struct cargs *cargs)
 		XMaskEvent(X_Dpy, MOUSEMASK, &ev);
 		switch (ev.type) {
 		case MotionNotify:
-			/* not more than 60 times / second */
-			if ((ev.xmotion.time - ltime) <= (1000 / 60))
-				continue;
 			ltime = ev.xmotion.time;
 
 			cc->geom.x = ev.xmotion.x_root - cc->ptr.x - cc->bwidth;
@@ -265,9 +262,6 @@ kbfunc_client_resize_mb(void *ctx, struct cargs *cargs
 		XMaskEvent(X_Dpy, MOUSEMASK, &ev);
 		switch (ev.type) {
 		case MotionNotify:
-			/* not more than 60 times / second */
-			if ((ev.xmotion.time - ltime) <= (1000 / 60))
-				continue;
 			ltime = ev.xmotion.time;
 
 			cc->geom.w = ev.xmotion.x - cc->geom.x - cc->bwidth;
