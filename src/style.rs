use std::{
    io::{self, Write},
    fmt,
    ascii::Char as AsciiChar,
};

pub mod general;
pub mod colors;
pub mod underlines;

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub struct ResetStyle;

const impl Style for ResetStyle {
    const MAX_LEN: usize = 1;

    #[inline]
    fn write_to_buf(&self, buf: &mut [AsciiChar]) -> usize {
        buf[0] = AsciiChar::Digit0;
        1
    }
}

macro_rules! define_mode {
	(custom_impl $(
		$(#[$($attrs:tt)*])*
		$name:ident $fields:tt $(; $($semicolon:ident)?)? {
			$max_len_ident:ident = $max_len:expr;
			$write_to_buf_ident:ident = |$self_ident:ident $(: &Self)?, $buf_ident:ident $(: $buf_ty:ty)?| $write_to_buf_impl:block $(;)?
		}
	)+) => {$(
		$(#[$($attrs)*])*
		#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
		pub struct $name $fields $(; $($semicolon)?)?

		const impl $crate::style::Style for $name {
			const $max_len_ident: usize = $max_len;

			#[inline]
			fn $write_to_buf_ident(
                $self_ident: &Self,
                $buf_ident: define_mode!(__fill_type: &mut [core::ascii::Char], $($buf_ty)?),
            ) -> usize $write_to_buf_impl
		}
	)+};
    ($(
        $(#[$($attrs:tt)*])*
        $name:ident: $bytes:literal
    )+) => {
        define_mode! {custom_impl$(
            $(#[$($attrs)*])*
            $name; {
                MAX_LEN = $bytes.len();
                write_to_buf = |self: &Self, buf: &mut [core::ascii::Char]| {
                    *buf
                        .first_chunk_mut::<{ Self::MAX_LEN }>()
                        .expect("`buf` must have a length of at least `MAX_LEN`")
                        = *$crate::as_ascii!($bytes);
                    
			        Self::MAX_LEN
                }
            }
        )+}
    };
    (__fill_type:
        $real_type:ty,
        $t:ty
    ) => {
        $t
    };
    (__fill_type:
        $real_type:ty,

    ) => {
        $real_type
    }
}

use define_mode;

pub trait SetStyle {
    fn set_style<S: const Style>(
        &mut self,
        style: SetStyleCmd<S>
    ) -> io::Result<()>
    where
        [u8; get_max_len::<S>()]:;
}

impl<W: Write> SetStyle for W {
    #[inline]
    fn set_style<S: const Style>(&mut self, style: SetStyleCmd<S>) -> io::Result<()>
    where
        [u8; get_max_len::<S>()]:,
    {
        self.write_all(style.escape_code().as_bytes())
    }
}

pub const trait Style {
    const MAX_LEN: usize;

    fn write_to_buf(&self, buf: &mut [AsciiChar]) -> usize;
}

const impl<S> From<S> for SetStyleCmd<S>
where
    S: const Style + Copy,
    [u8; get_max_len::<S>()]:
{
    #[inline]
    fn from(style: S) -> SetStyleCmd<S> {
        SetStyleCmd::new(style)
    }
}

// TODO: Write macro for `Style` impls

macro_rules! impl_style {
    ($(
        ($first_generic:ident $(, $generics:ident)* $(,)?)
    )+) => {$(
        const impl<$first_generic: const Style $(, $generics: const Style)+> Style for ($first_generic $(, $generics)*) {
            const MAX_LEN: usize = $first_generic::MAX_LEN $(+ 1 + $generics::MAX_LEN)*;
            
            fn write_to_buf(&self, buf: &mut [AsciiChar]) -> usize {
                debug_assert!(buf.len() >= Self::MAX_LEN);
                
                let mut bytes_written: usize = 0;
                
                #[allow(non_snake_case)]
                let ($first_generic $(, $generics)*) = self;
                
                bytes_written += $first_generic.write_to_buf(&mut *buf);
                
                $(
                    buf[bytes_written] = core::ascii::Char::Semicolon;
                    bytes_written += 1;
                    
                    bytes_written += $generics.write_to_buf(buf.split_at_mut(bytes_written).1);
                )*
                
                debug_assert!(bytes_written <= Self::MAX_LEN);
                
                bytes_written
            }
        }
    )+}
}

impl_style! {
    (S0, S1)
    (S0, S1, S2)
    (S0, S1, S2, S3)
    (S0, S1, S2, S3, S4)
    (S0, S1, S2, S3, S4, S5)
    (S0, S1, S2, S3, S4, S5, S6)
    (S0, S1, S2, S3, S4, S5, S6, S7)
    (S0, S1, S2, S3, S4, S5, S6, S7, S8)
    (S0, S1, S2, S3, S4, S5, S6, S7, S8, S9)
    (S0, S1, S2, S3, S4, S5, S6, S7, S8, S9, S10)
    (S0, S1, S2, S3, S4, S5, S6, S7, S8, S9, S10, S11)
}

pub const fn get_max_len<S: const Style>() -> usize {
    S::MAX_LEN + 3
}

#[derive(Clone)]
pub struct SetStyleCmd<S: const Style>
where
    [u8; get_max_len::<S>()]:,
{
    buf: [AsciiChar; get_max_len::<S>()],
    len: u8,
}

impl<S: const Style> fmt::Debug for SetStyleCmd<S>
where
    [u8; get_max_len::<S>()]:,
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct(std::any::type_name::<Self>())
            .field("escape_code",
                &fmt::from_fn(
                    |f| fmt::Display::fmt(&self.escape_code().as_bytes().escape_ascii(), f)
                )
            )
            .finish()
    }
}

impl<S: const Style> fmt::Display for SetStyleCmd<S>
where
    [u8; get_max_len::<S>()]:,
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.escape_code().as_str())
    }
}

impl<S: const Style> SetStyleCmd<S>
where
    [u8; get_max_len::<S>()]:
{
    pub const fn new(style: S) -> Self
    where
        S: Copy
    {
        let mut buf: [AsciiChar; _] = [AsciiChar::Null; get_max_len::<S>()];
        buf[0] = AsciiChar::Escape;
        buf[1] = AsciiChar::LeftSquareBracket;
        let mut len: usize = 2;

        len += style.write_to_buf(buf.split_at_mut(len).1);

        buf[len] = AsciiChar::SmallM;
        len += 1;

        Self {
            buf,
            len: len as u8,
        }
    }

    #[inline]
    const fn escape_code(&self) -> &[AsciiChar] {
        self.buf.split_at(self.len as usize).0
    }
}

impl SetStyleCmd<ResetStyle> {
    #[inline]
    pub const fn reset_style() -> SetStyleCmd<ResetStyle> {
        Self::new(ResetStyle)
    }
}

