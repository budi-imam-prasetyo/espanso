/* Run only on the disposable Xvfb display created by benchmark_worker.py. */
#include <X11/Xatom.h>
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <X11/extensions/XTest.h>
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

static double now_ms(void) {
    struct timespec value;
    clock_gettime(CLOCK_MONOTONIC, &value);
    return value.tv_sec * 1000.0 + value.tv_nsec / 1e6;
}

int main(void) {
    Display *display = XOpenDisplay(NULL);
    assert(display);
    Window root = DefaultRootWindow(display);
    Window window = XCreateSimpleWindow(display, root, 0, 0, 320, 200, 0, 0, 0);
    XStoreName(display, window, "Espanso audit probe");
    XSelectInput(display, window, KeyPressMask);
    XMapWindow(display, window);
    XSetInputFocus(display, window, RevertToParent, CurrentTime);
    XChangeProperty(
        display, root, XInternAtom(display, "_NET_ACTIVE_WINDOW", False),
        XA_WINDOW, 32, PropModeReplace, (unsigned char *)&window, 1);
    XSync(display, False);
    usleep(500000);
    printf("{\"samples_ms\":[");
    fflush(stdout);
    for (int round = 0; round < 32; ++round) {
        const char *trigger = "zztest";
        for (int i = 0; trigger[i]; ++i) {
            char letter[2] = {trigger[i], 0};
            KeyCode code = XKeysymToKeycode(display, XStringToKeysym(letter));
            XTestFakeKeyEvent(display, code, True, CurrentTime);
            XTestFakeKeyEvent(display, code, False, CurrentTime);
            XSync(display, False);
            if (trigger[i + 1])
                usleep(20000);
        }
        double start = now_ms();
        char text[1024] = {0};
        size_t length = 0;
        while (strcmp(text, "expanded") && now_ms() - start < 5000) {
            while (XPending(display)) {
                XEvent event;
                XNextEvent(display, &event);
                if (event.type == KeyPress) {
                    char buffer[64];
                    KeySym symbol;
                    int count = XLookupString(&event.xkey, buffer,
                                              sizeof(buffer), &symbol, NULL);
                    for (int i = 0; i < count; ++i) {
                        if (buffer[i] == '\b' || buffer[i] == 127) {
                            if (length)
                                --length;
                        } else if (length + 1 < sizeof(text)) {
                            text[length++] = buffer[i];
                        }
                        text[length] = 0;
                    }
                }
            }
            usleep(1000);
        }
        if (strcmp(text, "expanded")) {
            fprintf(stderr, "expansion failed in round %d, received: %s\n",
                    round, text);
            return 1;
        }
        double elapsed = now_ms() - start;
        if (round)
            printf("%s%.6f", round > 1 ? "," : "", elapsed);
        fflush(stdout);
        // Local text buffer resets between rounds; separate detector state with
        // a space.
        KeyCode space = XKeysymToKeycode(display, XK_space);
        XTestFakeKeyEvent(display, space, True, CurrentTime);
        XTestFakeKeyEvent(display, space, False, CurrentTime);
        XSync(display, False);
        usleep(200000);
        while (XPending(display)) {
            XEvent event;
            XNextEvent(display, &event);
        }
    }
    printf("]}\n");
    XDestroyWindow(display, window);
    XCloseDisplay(display);
    return 0;
}
