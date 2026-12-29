// O cxx-qt-lib não expõe o ícone da janela. No Plasma ele vem do arquivo .desktop; este vale sem instalar e no Windows.
#pragma once
#include <QtCore/QString>
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>

inline void setWindowIcon(const QString& path)
{
    QGuiApplication::setWindowIcon(QIcon(path));
}
