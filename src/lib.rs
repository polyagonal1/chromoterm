/*
    chromoterm – terminal manipulation library
    Copyright (C) 2026  @polyagonal1

    This program is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    This program is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with this program.  If not, see <https://www.gnu.org/licenses/>
*/

#![cfg_attr(docsrs, feature(doc_cfg))]
#![feature(const_trait_impl, generic_const_exprs, const_convert, ascii_char, ascii_char_variants)]

//! This is a low-level terminal manipulation library that aims to be simple to 
//! use and ergonomic and fast. ('Low-level' meaning that it does not provide 
//! any sort of TUI, just the commands used to make the TUI.)
//! 
//! This crate does not currently support Windows, but I would like to add 
//! support at some point in the future.

#[cfg(feature = "terminal_mode")]
#[cfg_attr(docsrs, doc(cfg(feature = "terminal_mode")))]
pub mod termios;

#[cfg(feature = "window_size")]
#[cfg_attr(docsrs, doc(cfg(feature = "window_size")))]
pub mod winsize;

#[cfg(feature = "erase_functions")]
#[cfg_attr(docsrs, doc(cfg(feature = "erase_functions")))]
pub mod erase;

#[cfg(feature = "alternate_screen")]
#[cfg_attr(docsrs, doc(cfg(feature = "alternate_screen")))]
pub mod screen;

#[cfg(feature = "cursor_controls")]
#[cfg_attr(docsrs, doc(cfg(feature = "alternate_screen")))]
pub mod cursor;

#[cfg(feature = "style")]
#[cfg_attr(docsrs, doc(cfg(feature = "style")))]
pub mod style;

macro_rules! as_ascii {
    ($byte_literal:literal) => {
        const { $byte_literal.as_ascii().expect("Must be valid ASCII") }
    };
}
use as_ascii;

use const_format::{format_u8, format_u16};

/// Const function to format a `u16` into a buffer, supporting both const
/// contexts and runtime contexts.
///
/// # Licensing
/// The implementation is a modified version of the implementation in
/// [lexical-core][<https://github.com/Alexhuszagh/rust-lexical>] (in the
/// lexical-write-integer crate). lexical-core is dual-licenced under either
/// of the MIT licence or the Apache-2.0 licence and so this module, unlike the
/// rest of the crate, is also dual-licensed under either of the MIT licence or
/// the Apache-2.0 licence.
mod const_format {
	use core::ascii::Char as AsciiChar;

	const DIGIT_TO_BASE10_FIRST_DIGIT: [AsciiChar; 100] = *[
		b'0', b'0', b'0', b'0', b'0', b'0', b'0', b'0', b'0', b'0',
		b'1', b'1', b'1', b'1', b'1', b'1', b'1', b'1', b'1', b'1',
		b'2', b'2', b'2', b'2', b'2', b'2', b'2', b'2', b'2', b'2',
		b'3', b'3', b'3', b'3', b'3', b'3', b'3', b'3', b'3', b'3',
		b'4', b'4', b'4', b'4', b'4', b'4', b'4', b'4', b'4', b'4',
		b'5', b'5', b'5', b'5', b'5', b'5', b'5', b'5', b'5', b'5',
		b'6', b'6', b'6', b'6', b'6', b'6', b'6', b'6', b'6', b'6',
		b'7', b'7', b'7', b'7', b'7', b'7', b'7', b'7', b'7', b'7',
		b'8', b'8', b'8', b'8', b'8', b'8', b'8', b'8', b'8', b'8',
		b'9', b'9', b'9', b'9', b'9', b'9', b'9', b'9', b'9', b'9',
	].as_ascii().expect("Must be valid ASCII");

	const DIGIT_TO_BASE10_SECOND_DIGIT: [AsciiChar; 100] = *[
		b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9',
		b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9',
		b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9',
		b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9',
		b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9',
		b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9',
		b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9',
		b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9',
		b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9',
		b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9',
	].as_ascii().expect("Must be valid ASCII");

	#[inline(always)]
	const fn digit_to_char_base10(digit: u32) -> AsciiChar {
		AsciiChar::from_u8(digit as u8 + b'0').unwrap()
	}

	const LO32: u64 = u32::MAX as u64;

	#[inline(always)]
	const fn next2(prod: &mut u64) -> u32 {
		*prod = (*prod & LO32) * 100;
		(*prod >> 32) as u32
	}

	pub(crate) const fn format_u8(n: u8, buffer: &mut [AsciiChar]) -> usize {

		let (buffer, _) = buffer.split_at_mut_checked(3)
			.expect("Buffer size insufficient (length was less than 3).");

		if n >= 100 {
			// first digit

			// 42949673 = ceil(2^32 / 100)
			let mut y = n as u64 * 42949673u64;
            buffer[0] = digit_to_char_base10((y >> 32) as u32);

			// next 2 digits
			let r = next2(&mut y) as usize;

			debug_assert!(r < DIGIT_TO_BASE10_FIRST_DIGIT.len());
			debug_assert!(r < DIGIT_TO_BASE10_SECOND_DIGIT.len());

			buffer[1] = unsafe { *DIGIT_TO_BASE10_FIRST_DIGIT.as_ptr().add(r) };
			buffer[2] = unsafe { *DIGIT_TO_BASE10_SECOND_DIGIT.as_ptr().add(r) };

			3
		} else if n >= 10 {
			let r = n as usize;

			debug_assert!(r < DIGIT_TO_BASE10_FIRST_DIGIT.len());
			debug_assert!(r < DIGIT_TO_BASE10_SECOND_DIGIT.len());

			buffer[0] = unsafe { *DIGIT_TO_BASE10_FIRST_DIGIT.as_ptr().add(r) };
			buffer[1] = unsafe { *DIGIT_TO_BASE10_SECOND_DIGIT.as_ptr().add(r) };

			2
		} else {
			buffer[0] = digit_to_char_base10(n as u32);
			1
		}
	}

	/// Formats a `u16` into a buffer, using the jeaii algorithm, returning
	/// the number of bytes written.
	#[inline(always)]
	pub(crate) const fn format_u16(n: u16, buffer: &mut [AsciiChar]) -> usize {

		let (buffer, _) = buffer.split_at_mut_checked(5)
			.expect("Buffer size insufficient (length was less than 5).");

		if n >= 1_0000 {
			let mut y = n as u64 * 429497u64;

            buffer[0] = digit_to_char_base10((y >> 32) as u32);

			_ = {
				let r = next2(&mut y) as usize;

				debug_assert!(r < DIGIT_TO_BASE10_FIRST_DIGIT.len());
				debug_assert!(r < DIGIT_TO_BASE10_SECOND_DIGIT.len());

				buffer[1] = unsafe { *DIGIT_TO_BASE10_FIRST_DIGIT.as_ptr().add(r) };
				buffer[2] = unsafe { *DIGIT_TO_BASE10_SECOND_DIGIT.as_ptr().add(r) };
			};
			{
				let index = 3;
				let r = next2(&mut y) as usize;

				debug_assert!(r < DIGIT_TO_BASE10_FIRST_DIGIT.len());
				debug_assert!(r < DIGIT_TO_BASE10_SECOND_DIGIT.len());

				buffer[index] = unsafe { *DIGIT_TO_BASE10_FIRST_DIGIT.as_ptr().add(r) };
				buffer[index + 1] = unsafe { *DIGIT_TO_BASE10_SECOND_DIGIT.as_ptr().add(r) };
				index + 2
			}
		} else if n >= 100 {
			let mut index = 0;
			{
				let mut prod = (n as u64) * 42949673u64;
				prod >>= 0;
				let two = (prod >> 32) as u32;
				if two < 10 {
					index = {
						let index = index;
						let digit = digit_to_char_base10(two);
						buffer[index] = digit;
						index + 1
					};
					index = {
						let index = index;
						let r = next2(&mut prod) as usize;

						debug_assert!(r < DIGIT_TO_BASE10_FIRST_DIGIT.len());
						debug_assert!(r < DIGIT_TO_BASE10_SECOND_DIGIT.len());

						buffer[index] = unsafe { *DIGIT_TO_BASE10_FIRST_DIGIT.as_ptr().add(r) };
						buffer[index + 1] = unsafe { *DIGIT_TO_BASE10_SECOND_DIGIT.as_ptr().add(r) };
						index + 2
					};
				} else {
					index = {
						let index = index;
						let r = two as usize;


						debug_assert!(r < DIGIT_TO_BASE10_FIRST_DIGIT.len());
						debug_assert!(r < DIGIT_TO_BASE10_SECOND_DIGIT.len());

						buffer[index] = unsafe { *DIGIT_TO_BASE10_FIRST_DIGIT.as_ptr().add(r) };
						buffer[index + 1] = unsafe { *DIGIT_TO_BASE10_SECOND_DIGIT.as_ptr().add(r) };
						index + 2
					};
					index = {
						let index = index;
						let r = next2(&mut prod) as usize;


						debug_assert!(r < DIGIT_TO_BASE10_FIRST_DIGIT.len());
						debug_assert!(r < DIGIT_TO_BASE10_SECOND_DIGIT.len());

						buffer[index] = unsafe { *DIGIT_TO_BASE10_FIRST_DIGIT.as_ptr().add(r) };
						buffer[index + 1] = unsafe { *DIGIT_TO_BASE10_SECOND_DIGIT.as_ptr().add(r) };
						index + 2
					};
				}
				index
			}
		} else if n >= 10 {
			let index = 0;
			let r = n as usize;

			debug_assert!(r < DIGIT_TO_BASE10_FIRST_DIGIT.len());
			debug_assert!(r < DIGIT_TO_BASE10_SECOND_DIGIT.len());

			buffer[index] = unsafe { *DIGIT_TO_BASE10_FIRST_DIGIT.as_ptr().add(r) };
			buffer[index + 1] = unsafe { *DIGIT_TO_BASE10_SECOND_DIGIT.as_ptr().add(r) };
			index + 2
		} else {
			let index = 0;
			let digit = digit_to_char_base10(n as u32);
			buffer[index] = digit;
			index + 1
		}
	}
}
