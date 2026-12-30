//! Utilities for styling text on the terminal.
//!
//! This crate generalises over any 'style' of text supported by terminals with
//! the [`Style`] trait. The [`general`], [`colors`], and [`underlines`]
//! submodules contain types which implement this trait. The `Style` trait is
//! also automatically implemented by tuples of types that implement it for
//! tuple sizes up to (and including) 12. This allows you to combine styles
//! together.
//!
//! To turn a combination of styles into something actionable by the terminal,
//! you have to convert it into a [`SetStyleCmd<S>`]. `S` can be any type
//! implementing `Style`. Internally, This stores an escape code as an array of
//! `u8`s which is then used to set the style. The length of the array is
//! determined at compile time based on the maximum number of bytes the escape
//! code could take up. Doing this requires both const traits and generic
//! constant expressions, which are both nightly Rust features as of writing.
//! Also, anything that uses `SetStyleCmd` seems to need to have the
//! `generic_const_exprs` nightly feature enabled even if you are not using the
//! feature directly otherwise you get a compiler error.
//!
//! To actually set the style, you can use the `.set_style()` method on any
//! writer (that is a terminal), provided by the [`SetStyle`] trait. The next
//! text you write to that terminal will be of that style. To reset the style
//! back to the default, you can use [`ResetStyle`], which implements [`Style`].
//! ```
//! #![feature(generic_const_exprs)]
//!
//! use std::io::{self, Write};
//! use chromoterm::style::{SetStyle, SetStyleCmd, general::Bold, ResetStyle};
//!
//! let mut stdout = io::stdout().lock();
//!
//! stdout.set_style(SetStyleCmd::new(Bold))?;
//! stdout.write_all(b"In bold text\n")?;
//! stdout.set_style(SetStyleCmd::new(ResetStyle))?;
//! stdout.write_all(b"In normal text\n")?;
//! #
//! # io::Result::Ok(())
//! ```
//! This prints 'In bold text' in bold and 'In normal text' as normal, unstyled 
//! text. 
//! 
//! Alternatively, you can use `SetStyleCmd<S>`'s `Display` implementation.
//! ```
//! # #![feature(generic_const_exprs)]
//! #
//! # use std::io::{self, Write};
//! use chromoterm::style::{
//!     SetStyle,
//!     SetStyleCmd,
//!     general::{Bold, ResetWeight},
//!     colors::{DefaultBgColor, standard::*},
//!     underlines::StraightUnderline,
//! };
//! 
//! println!(
//!     "{}Blue, bold text.{}\nBlue text with a cyan background.{}\nUnderlined, blue text.{}", 
//!     SetStyleCmd::new((Bold, BlueFg)),
//!     SetStyleCmd::new((ResetWeight, CyanBg)),
//!     SetStyleCmd::new((DefaultBgColor, StraightUnderline)),
//!     SetStyleCmd::reset_style(),
//! );
//! ```
//! In the above example, tuples are used to combine styles together. 
//! [`SetStyleCmd::reset_style()`] is a convenience function for 
//! `SetStyleCmd::new(ResetStyle)`.


use std::{
    io::{self, Write},
    fmt,
    ascii::Char as AsciiChar,
};

pub mod general;
pub mod colors;
pub mod underlines;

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

define_mode! {
    ResetStyle: b"0"
}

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

