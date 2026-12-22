#pragma once

#include <QtCore/QObject>
#include <QtCore/QPointer>
#include <QtCore/QVariantMap>
#include <QtDBus/QDBusVariant>
#include <QtQml/qqmlregistration.h>
#include <QtQuick/QQuickWindow>

// What Qt 6.8 does not offer to QML.
class Desktop : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    // The user asked the desktop for less motion.
    Q_PROPERTY(bool reducedMotion READ reducedMotion NOTIFY reducedMotionChanged)
    // Language and country, for example "de_DE".
    Q_PROPERTY(QString locale READ locale CONSTANT)
    // False while the window is minimised or completely covered, as far as the
    // window system tells.
    Q_PROPERTY(bool exposed READ exposed NOTIFY exposedChanged)
    // The last input came from the keyboard, so the focus has to be visible.
    Q_PROPERTY(bool keyboardUsed READ keyboardUsed NOTIFY keyboardUsedChanged)

    // The desktop has dialogs for files.
    Q_PROPERTY(bool fileDialogs MEMBER m_fileDialogs NOTIFY fileDialogsChanged)

public:
    explicit Desktop(QObject *parent = nullptr);

    bool reducedMotion() const { return m_reducedMotion; }
    QString locale() const;
    bool exposed() const { return m_exposed; }

    bool keyboardUsed() const { return m_keyboardUsed; }

    Q_INVOKABLE void watch(QQuickWindow *window);
    Q_INVOKABLE void copy(const QString &text) const;
    // The window with all its real pixels.
    Q_INVOKABLE bool grab(QQuickWindow *window, const QString &file) const;

    bool eventFilter(QObject *object, QEvent *event) override;

public Q_SLOTS:
    void settingChanged(const QString &group, const QString &key, const QDBusVariant &value);

Q_SIGNALS:
    void reducedMotionChanged();
    void exposedChanged();
    void keyboardUsedChanged();
    void fileDialogsChanged();

private:
    void judgeMotion();
    void setKeyboardUsed(bool used);

    QPointer<QQuickWindow> m_window;
    QVariantMap m_settings;
    bool m_reducedMotion = false;
    bool m_exposed = true;
    bool m_keyboardUsed = false;
    bool m_fileDialogs = false;
};
