#ifndef UNGLORIOUS_SIGNALS_H
#define UNGLORIOUS_SIGNALS_H

// Being asked to stop (Ctrl+C, end of the session, `kill`) ends the event loop
// like closing the window. Otherwise the program would vanish in the middle of a
// write, and the keyboard would keep half of it.

// Before anything else runs. What comes too early is kept.
void catchSignals();
// With a running application.
void quitOnSignal();

#endif
