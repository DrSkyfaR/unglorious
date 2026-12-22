#include "signals.h"

#include <QtCore/QCoreApplication>
#include <QtCore/QSocketNotifier>

#include <cerrno>
#include <csignal>
#include <fcntl.h>
#include <unistd.h>

namespace {
// A signal handler may do next to nothing, but it may write to a pipe.
int ends[2] = {-1, -1};

void remember(int)
{
    const int before = errno;
    const char byte = 0;
    [[maybe_unused]] const auto written = write(ends[1], &byte, 1);
    errno = before;
}
}

void catchSignals()
{
    if (pipe2(ends, O_CLOEXEC | O_NONBLOCK) != 0)
        return;
    for (const int number : {SIGTERM, SIGINT, SIGHUP}) {
        struct sigaction old = {};
        // With `nohup` the program should go on after the terminal is closed.
        if (sigaction(number, nullptr, &old) != 0 || old.sa_handler == SIG_IGN)
            continue;
        struct sigaction action = {};
        action.sa_handler = remember;
        action.sa_flags = SA_RESTART;
        sigemptyset(&action.sa_mask);
        sigaction(number, &action, nullptr);
    }
}

void quitOnSignal()
{
    if (ends[0] < 0)
        return;
    auto *notifier = new QSocketNotifier(ends[0], QSocketNotifier::Read, QCoreApplication::instance());
    QObject::connect(notifier, &QSocketNotifier::activated, notifier, [notifier] {
        notifier->setEnabled(false);
        // The write that is running is finished when the session is destroyed.
        QCoreApplication::exit(0);
    });
}
