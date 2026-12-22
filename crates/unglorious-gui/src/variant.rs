//! Values for QML.

use cxx_qt_lib::{QList, QMap, QMapPair_QString_QVariant, QString, QVariant};

pub type Map = QMap<QMapPair_QString_QVariant>;
pub type List = QList<QVariant>;

pub trait ToVariant {
    fn to_variant(self) -> QVariant;
}

macro_rules! directly {
    ($($name:ty),*) => { $(
        impl ToVariant for $name {
            fn to_variant(self) -> QVariant {
                QVariant::from(&self)
            }
        }
    )* };
}
directly!(bool, i32, f64, Map, List);

impl ToVariant for &str {
    fn to_variant(self) -> QVariant {
        QVariant::from(&QString::from(self))
    }
}

impl ToVariant for String {
    fn to_variant(self) -> QVariant {
        self.as_str().to_variant()
    }
}

impl ToVariant for u8 {
    fn to_variant(self) -> QVariant {
        i32::from(self).to_variant()
    }
}

impl ToVariant for u16 {
    fn to_variant(self) -> QVariant {
        i32::from(self).to_variant()
    }
}

impl ToVariant for usize {
    fn to_variant(self) -> QVariant {
        i32::try_from(self).unwrap_or(i32::MAX).to_variant()
    }
}

/// Unknown is `undefined` in QML.
impl<T: ToVariant> ToVariant for Option<T> {
    fn to_variant(self) -> QVariant {
        self.map_or_else(QVariant::default, ToVariant::to_variant)
    }
}

pub fn list<T: ToVariant>(items: impl IntoIterator<Item = T>) -> List {
    let mut list = List::default();
    for item in items {
        list.append(item.to_variant());
    }
    list
}

/// `map! { "name" => value, ... }`
macro_rules! map {
    ($($name:literal => $value:expr),* $(,)?) => {{
        #[allow(unused_mut, reason = "it can be empty")]
        let mut map = $crate::variant::Map::default();
        $(map.insert(
            cxx_qt_lib::QString::from($name),
            $crate::variant::ToVariant::to_variant($value),
        );)*
        map
    }};
}
pub(crate) use map;
