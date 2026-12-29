// O cxx-qt-lib não expõe o QFontDatabase, e o QML não sabe qual é a fonte de largura fixa do sistema.
#pragma once
#include <QtCore/QString>
#include <QtGui/QFontDatabase>

inline QString fixedFontFamily()
{
    return QFontDatabase::systemFont(QFontDatabase::FixedFont).family();
}
