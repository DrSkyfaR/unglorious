#include "desktop.h"

#include <QtCore/QLocale>
#include <QtDBus/QDBusArgument>
#include <QtDBus/QDBusConnection>
#include <QtDBus/QDBusMessage>
#include <QtDBus/QDBusMetaType>
#include <QtDBus/QDBusPendingCallWatcher>
#include <QtDBus/QDBusPendingReply>
#include <QtGui/QClipboard>
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>
#include <QtGui/QImage>

using SettingGroups = QMap<QString, QVariantMap>;

namespace {
const QString service = QStringLiteral("org.freedesktop.portal.Desktop");
const QString path = QStringLiteral("/org/freedesktop/portal/desktop");
const QString interface = QStringLiteral("org.freedesktop.portal.Settings");
// The common setting is new, so also the ones of GNOME and Plasma are read.
const QString common = QStringLiteral("org.freedesktop.appearance/reduced-motion");
const QString gnome = QStringLiteral("org.gnome.desktop.interface/enable-animations");
const QString plasma = QStringLiteral("org.kde.kdeglobals.KDE/AnimationDurationFactor");
}

Desktop::Desktop(QObject *parent)
    : QObject(parent)
{
    // Wayland takes the icon from the desktop file, X11 from here.
    QGuiApplication::setWindowIcon(QIcon(QStringLiteral(":/qt/qml/Unglorious/qml/images/icon.svg")));

    qDBusRegisterMetaType<SettingGroups>();
    QDBusConnection bus = QDBusConnection::sessionBus();
    if (!bus.isConnected())
        return;
    bus.connect(service, path, interface, QStringLiteral("SettingChanged"), this,
                SLOT(settingChanged(QString, QString, QDBusVariant)));
    QDBusMessage call = QDBusMessage::createMethodCall(service, path, interface, QStringLiteral("ReadAll"));
    QStringList groups;
    for (const QString &name : {common, gnome, plasma})
        groups << name.section(QLatin1Char('/'), 0, 0);
    call << groups;
    auto *watcher = new QDBusPendingCallWatcher(bus.asyncCall(call), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this, [this, watcher] {
        watcher->deleteLater();
        const QDBusPendingReply<SettingGroups> reply = *watcher;
        if (reply.isError())
            return;
        const SettingGroups all = reply.value();
        for (auto group = all.begin(); group != all.end(); ++group) {
            for (auto entry = group->begin(); entry != group->end(); ++entry)
                m_settings.insert(group.key() + QLatin1Char('/') + entry.key(), entry.value());
        }
        judgeMotion();
    });

    // A theme that the user has chosen decides itself, see portals.h.
    if (qgetenv("QT_QPA_PLATFORMTHEME") != "xdgdesktopportal") {
        m_fileDialogs = true;
        return;
    }
    QDBusMessage ask = QDBusMessage::createMethodCall(service, path, QStringLiteral("org.freedesktop.DBus.Properties"),
                                                      QStringLiteral("Get"));
    ask << QStringLiteral("org.freedesktop.portal.FileChooser") << QStringLiteral("version");
    auto *answer = new QDBusPendingCallWatcher(bus.asyncCall(ask), this);
    connect(answer, &QDBusPendingCallWatcher::finished, this, [this, answer] {
        answer->deleteLater();
        m_fileDialogs = !answer->isError();
        Q_EMIT fileDialogsChanged();
    });
}

void Desktop::settingChanged(const QString &group, const QString &key, const QDBusVariant &value)
{
    m_settings.insert(group + QLatin1Char('/') + key, value.variant());
    judgeMotion();
}

void Desktop::judgeMotion()
{
    bool reduced;
    if (m_settings.contains(common)) {
        reduced = m_settings.value(common).toUInt() == 1;
    } else {
        const bool stillGnome = m_settings.contains(gnome) && !m_settings.value(gnome).toBool();
        bool isNumber = false;
        const double factor = m_settings.value(plasma).toDouble(&isNumber);
        reduced = stillGnome || (isNumber && factor == 0);
    }
    if (reduced == m_reducedMotion)
        return;
    m_reducedMotion = reduced;
    Q_EMIT reducedMotionChanged();
}

QString Desktop::locale() const
{
    // The language of the texts can differ from the one of dates and numbers.
    const QStringList languages = QLocale::system().uiLanguages();
    const QString first = languages.value(0, QStringLiteral("en"));
    const QString country = QLocale::system().name().section(QLatin1Char('_'), 1);
    const QString language = first.section(QLatin1Char('-'), 0, 0);
    const QString own = first.section(QLatin1Char('-'), -1);
    const bool hasCountry = own != language && own.size() == 2;
    return language + QLatin1Char('_') + (hasCountry ? own : country);
}

void Desktop::watch(QQuickWindow *window)
{
    if (m_window)
        m_window->removeEventFilter(this);
    m_window = window;
    if (window)
        window->installEventFilter(this);
}

bool Desktop::eventFilter(QObject *object, QEvent *event)
{
    if (object == m_window) {
        switch (event->type()) {
        case QEvent::Expose:
            if (m_window->isExposed() != m_exposed) {
                m_exposed = m_window->isExposed();
                Q_EMIT exposedChanged();
            }
            break;
        case QEvent::KeyPress:
            setKeyboardUsed(true);
            break;
        case QEvent::MouseButtonPress:
        case QEvent::TouchBegin:
            setKeyboardUsed(false);
            break;
        default:
            break;
        }
    }
    return QObject::eventFilter(object, event);
}

void Desktop::setKeyboardUsed(bool used)
{
    if (used == m_keyboardUsed)
        return;
    m_keyboardUsed = used;
    Q_EMIT keyboardUsedChanged();
}

void Desktop::copy(const QString &text) const
{
    QGuiApplication::clipboard()->setText(text);
}

bool Desktop::grab(QQuickWindow *window, const QString &file) const
{
    return window && window->grabWindow().save(file);
}
