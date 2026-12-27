/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

/* WHY: XMLの名前、列挙値、逆引きの定義を一つにし、生成済みのハッシュ表と別々に保守しない。 */
macro_rules! svg_names {
    ($kind:ident, $($id:ident => $text:literal),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq)]
        pub enum $kind {
            $(#[doc = $text] $id,)+
        }

        impl $kind {
            pub(crate) fn from_str(text: &str) -> Option<Self> {
                match text {
                    $($text => Some(Self::$id),)+
                    _ => None,
                }
            }

            pub fn to_str(self) -> &'static str {
                match self {
                    $(Self::$id => $text,)+
                }
            }
        }

        impl std::fmt::Debug for $kind {
            fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str(self.to_str())
            }
        }

        impl std::fmt::Display for $kind {
            fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str(self.to_str())
            }
        }

        #[cfg(test)]
        #[test]
        fn svg_names_round_trip_without_normalization() {
            let names = [$(($text, $kind::$id)),+];
            for (text, id) in names {
                assert_eq!($kind::from_str(text), Some(id));
                assert_eq!(id.to_str(), text);
                assert_eq!(format!("{id}"), text);
                assert_eq!(format!("{id:?}"), text);
            }
            assert_eq!($kind::from_str(""), None);
            assert_eq!($kind::from_str("unknown-name"), None);
        }
    };
}

mod attributes;
mod elements;

pub use attributes::AId;
pub use elements::EId;
