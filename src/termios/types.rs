//! Defines newtypes around the bitflags types in [`rustix::termios`].
//!
//! Another option instead of using this whole module would be to just
//! re-export the types in `rustix::termios`; but that exposes our backend and
//! if it were to be changed to something else, it would be a breaking change
//! to instead re-export different types.
//!
//! It also has the added benefit of being able to have custom documentation
//! that links to this API's documentation and not the backend's API
//! documentation.

use std::fmt;

use rustix::termios;

/// Specifies optional actions to do before setting the terminal mode.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum OptionalActions {
	/// `TCSADRAIN` – Wait until all output written to stdout has actually been
	/// transmitted to the terminal before making the change.
	///
	/// This should be used when changing parameters that affect output. This
	/// ensures that any output that has already been written to the terminal
	/// uses the termios state that was active when it was written. This
	/// does not matter so much when the program hasn't yet written any output
	/// into stdout.
	Drain,

	/// `TCSAFLUSH` – Same as `Self::Drain` but also discards any input which
	/// the user has entered but the program has not yet read.
	///
	/// For example, if the terminal is currently in canonical mode (the normal
	/// mode), input is accumulated into lines and sent when the user presses
	/// enter. If the program changes termios state to noncanonical (raw) mode
	/// while the user is still typing, all the input the user had typed gets
	/// sent to the program and new input just gets sent as-is, without
	/// line-buffering. However, if the program uses `TCSAFLUSH`, the input
	/// that the user had typed just gets discarded and only new input gets
	/// sent to the program as-is without line-buffering.
	Flush,
}

pub(super) trait HasInner {
	type Inner;
}

pub(super) trait FromInner: HasInner {
	fn from_inner(inner: Self::Inner) -> Self;
}

#[allow(unused)]
pub(super) trait IntoInner: HasInner {
	fn into_inner(self) -> Self::Inner;
}

pub(super) trait AsInner: HasInner {
	fn as_inner(&self) -> &Self::Inner;
}

/// Defines a newtype with a bitflags-like API around an existing bitflags type 
/// in `rustix::termios`. 
/// 
/// Most of the API are just wrappers around the inner type's API.
///
/// Note that the generated tests may fail if there are less than 2 flags on
/// the type.
macro_rules! define_type {
	(flags_only
		$(#[$($attrs:tt)*])*
		$vis:vis struct $name:ident {$(
			$(#[$($flag_attrs:tt)*])*
			$flagname:ident
		);* $(;)?}
	) => {
		$(#[$($attrs)*])*
		#[derive(Copy, Clone, Eq, PartialEq, Hash)]
		$vis struct $name(rustix::termios::$name);

		impl $name {$(
			$(#[$($flag_attrs)*])*
			pub const $flagname: Self = Self(rustix::termios::$name::$flagname);
		)*}

		impl core::fmt::Debug for $name {
			fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
				core::fmt::Debug::fmt(&self.0, f)
			}
		}

		impl HasInner for $name {
			type Inner = rustix::termios::$name;
		}

		impl FromInner for $name {
			#[inline]
			fn from_inner(inner: Self::Inner) -> Self {
				Self(inner)
			}
		}

		impl IntoInner for $name {
			#[inline]
			fn into_inner(self) -> Self::Inner {
				self.0
			}
		}

		impl AsInner for $name {
			#[inline]
			fn as_inner(&self) -> &Self::Inner {
				&self.0
			}
		}
	};

	(
		$(#[$($attrs:tt)*])*
		$vis:vis struct $name:ident {$(
			$(#[$($flag_attrs:tt)*])*
			$flagname:ident
		);* $(;)?}

		mod $tests_ident:ident;
	) => {
		define_type! {flags_only
			$(#[$($attrs)*])*
			$vis struct $name {$(
				$(#[$($flag_attrs)*])*
				$flagname
			);*}
		}

		impl core::ops::Not for $name {
			type Output = Self;

			#[inline]
			fn not(self) -> Self::Output {
				Self(!self.0)
			}
		}

		impl core::ops::BitAnd for $name {
			type Output = Self;

			#[inline]
			fn bitand(self, rhs: Self) -> Self::Output {
        		Self(self.0 & rhs.0)
    		}
		}

		impl core::ops::BitOr for $name {
			type Output = Self;

			#[inline]
			fn bitor(self, rhs: Self) -> Self::Output {
				Self(self.0 | rhs.0)
			}
		}

		impl core::ops::BitXor for $name {
			type Output = Self;

			#[inline]
			fn bitxor(self, rhs: Self) -> Self::Output {
        		Self(self.0 ^ rhs.0)
    		}
		}

		impl core::ops::BitAndAssign for $name {
			#[inline]
			fn bitand_assign(&mut self, rhs: Self) {
        		*self = *self & rhs
    		}
		}

		impl core::ops::BitOrAssign for $name {
			#[inline]
			fn bitor_assign(&mut self, rhs: Self) {
        		*self = *self | rhs
    		}
		}

		impl core::ops::BitXorAssign for $name {
			#[inline]
			fn bitxor_assign(&mut self, rhs: Self) {
        		*self = *self ^ rhs
    		}
		}

		impl $name {
			/// Returns a value with all flags unset.
			#[inline]
			pub fn empty() -> Self {
				Self(rustix::termios::$name::empty())
			}

			/// Returns a value with all known flags set.
			#[inline]
			pub fn all() -> Self {
				Self(rustix::termios::$name::all())
			}
		}

		impl $name {
			/// Whether all the bits in `self` are unset.
			#[inline]
			pub fn is_empty(&self) -> bool {
				self.0.is_empty()
			}

			/// Whether all the known bits in `self` are set.
			#[inline]
			pub fn is_all(&self) -> bool {
				self.0.is_all()
			}

			/// Whether any flags set in `other` are also set in `self`.
			#[inline]
			pub fn intersects(&self, other: Self) -> bool {
				self.0.intersects(other.0)
			}

			/// Whether all the flags set in `other` are also set in `self`.
			#[inline]
			pub fn contains(&self, other: Self) -> bool {
				self.0.contains(other.0)
			}

			/// Changes `self` to the bitwise or (`|`) of `self` and `other`.
			#[inline]
			pub fn insert(&mut self, other: Self) {
				*self |= other
			}

			/// The intersection of `self` with the complement of `other`.
			///
			/// Unlike `self & !other`, this method will not remove any unknown
			/// bits in `self` if `other` has any unknown bits set.
			#[inline]
			pub fn remove(&mut self, other: Self) {
				self.0.remove(other.0)
			}

			/// The bitwise exclusive-or (`^`) of `self` and `other`.
			#[inline]
			pub fn toggle(&mut self, other: Self) {
				*self ^= other
			}

			/// Calls `self.insert()` when `value` is `true`; `self.remove()`
			/// when `value` is `false`.
			#[inline]
			pub fn set(&mut self, other: Self, value: bool) {
				match value {
					true => self.insert(other),
					false => self.remove(other),
				}
			}

			/// The bitwise and (`&`) of `self` and `other`.
			#[inline]
			pub fn intersection(self, other: Self) -> Self {
				Self(self.0.intersection(other.0))
			}

			/// The bitwise or (`|`) of `self` and `other`
			#[inline]
			pub fn union(self, other: Self) -> Self {
				Self(self.0.union(other.0))
			}
		}

		#[cfg(test)]
		mod $tests_ident {
			use rand::prelude::*;
			use super::$name;

			const FLAGS: &[$name] = &[$(
				$(#[$($flag_attrs)*])*
				$name::$flagname,
			)*];
			
			const NAME: &'static str = stringify!($name);

			#[inline]
			fn get_flag(
				index: usize,
			) -> $name {
				match FLAGS.get(index) {
					Some(flag) => flag.clone(),
					None => panic!("Could not find flag for flags type {NAME} at index {index}"),
				}
			}

			fn get_random_flag() -> $name {
				if FLAGS.len() > 0 {
					let random_number_in_range = rand::random_range(0..FLAGS.len());

					get_flag(random_number_in_range)
				} else {
					panic!("No flags in flags type!")
				}
			}

			fn get_2_random_flags() -> ($name, $name) {
				if FLAGS.len() > 1 {
					let mut rng = rand::rng();

					let (rand_n_a, rand_n_b) = (
						rng.random_range(0..FLAGS.len()),
						rng.random_range(0..FLAGS.len())
					);

					(
						get_flag(rand_n_a),
						get_flag(rand_n_b)
					)
				} else {
					panic!("Less than 2 flags in flags type!")
				}
			}

			// Here we are testing that the behavour of the API on the
			// generated type is the same as the behaviour of the inner type.
				
			#[test]
			fn not() {
				let a = get_random_flag();

				assert_eq!(
					(!a).0,
					!(a.0)
				);

				assert_eq!(
					!a,
					$name(!a.0)
				)
			}

			#[test]
			fn and() {
				let (a, b) = get_2_random_flags();

				assert_eq!(
					(a & b).0,
					a.0 & b.0
				);

				assert_eq!(
					a & b,
					$name(a.0 & b.0)
				);
			}

			#[test]
			fn or() {
				let (a, b) = get_2_random_flags();

				assert_eq!(
					(a | b).0,
					a.0 | b.0,
				);

				assert_eq!(
					a | b,
					$name(a.0 | b.0)
				);
			}

			#[test]
			fn xor() {
				let (a, b) = get_2_random_flags();

				assert_eq!(
					(a ^ b).0,
					a.0 ^ b.0,
				);

				assert_eq!(
					a ^ b,
					$name(a.0 ^ b.0),
				);
			}

			#[test]
			fn and_assign() {
				let (a, b) = get_2_random_flags();

				let mut a_b_intersection = a;
				a_b_intersection &= b;

				assert_eq!(a_b_intersection, a & b);
				assert_eq!(
					a_b_intersection.0,
					a.0 & b.0
				);
			}

			#[test]
			fn or_assign() {
				let (a, b) = get_2_random_flags();

				let mut a_b_union = a;
				a_b_union |= b;

				assert_eq!(a_b_union, a | b);
				assert_eq!(
					a_b_union.0,
					a.0 | b.0,
				);
			}

			#[test]
			fn xor_assign() {
				let (a, b) = get_2_random_flags();

				let mut a_xor_b = a;
				a_xor_b ^= b;

				assert_eq!(a_xor_b, a ^ b);
				assert_eq!(
					a_xor_b.0,
					a.0 ^ b.0,
				);
			}
			
			#[test]
			fn empty() {
				assert!($name::empty().is_empty());
				
				let a = get_random_flag();
				
				assert_eq!(a.is_empty(), a.0.is_empty());
			}
			
			#[test]
			fn all() {
				assert!($name::all().is_all());
				
				let a = get_random_flag();
				
				assert_eq!(a.is_empty(), a.0.is_empty());
			}
		}
	}
}

define_type! {
	/// Flags controlling how input from the user is processed before it is
	/// read by programs.
	pub struct InputModes {
		IGNBRK;
		BRKINT;
		IGNPAR;
		PARMRK;
		INPCK;
		ISTRIP;
		INLCR;
		IGNCR;
		ICRNL;
		IXON;
		#[cfg(not(target_os = "redox"))]
		IXANY;
		IXOFF;
		#[cfg(not(any(target_os = "haiku", target_os = "redox")))]
		IMAXBEL;
		#[cfg(not(any(
            target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
            target_os = "aix",
            target_os = "emscripten",
            target_os = "haiku",
            target_os = "hurd",
            target_os = "redox",
        )))]
		IUTF8;
	}
	mod input_modes_tests;
}

define_type! {
	/// Flags controlling how output written into stdout is translated before
	/// it is displayed on a terminal.
	pub struct OutputModes {
		OPOST;
		ONLCR;
		ONOCR;
		ONLRET;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd"
		)))]
		OFILL;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd"
		)))]
		OFDEL;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "redox",
		)))]
		NLDLY;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "fuchsia",
			target_os = "redox",
		)))]
		NL0;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "fuchsia",
			target_os = "redox",
		)))]
		NL1;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "redox",
		)))]
		CRDLY;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "fuchsia",
			target_os = "redox",
		)))]
		CR0;
		#[cfg(not(any(
			target_env = "musl",
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "emscripten",
			target_os = "fuchsia",
			target_os = "redox",
		)))]
		CR1;
		#[cfg(not(any(
            target_env = "musl",
            target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
            target_os = "emscripten",
            target_os = "fuchsia",
            target_os = "redox",
        )))]
		CR2;
		#[cfg(not(any(
            target_env = "musl",
            target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
            target_os = "emscripten",
            target_os = "fuchsia",
            target_os = "redox",
        )))]
		CR3;
		#[cfg(not(any(
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "dragonfly",
			target_os = "redox",
		)))]
		TABDLY;
		#[cfg(not(any(
            target_os = "openbsd",
			target_os = "netbsd",
            target_os = "dragonfly",
            target_os = "fuchsia",
            target_os = "redox",
        )))]
		TAB0;
		#[cfg(not(any(
            target_env = "musl",
            target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
            target_os = "emscripten",
            target_os = "fuchsia",
            target_os = "redox",
        )))]
		TAB1;
		#[cfg(not(any(
            target_env = "musl",
            target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
            target_os = "emscripten",
            target_os = "fuchsia",
            target_os = "redox",
        )))]
		TAB2;
		#[cfg(not(any(
            target_env = "musl",
            target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
            target_os = "emscripten",
            target_os = "fuchsia",
            target_os = "redox",
        )))]
		TAB3;
		#[cfg(not(any(
            target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
            target_os = "emscripten",
            target_os = "fuchsia",
            target_os = "redox",
        )))]
		XTABS;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "redox",
		)))]
		BSDLY;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "fuchsia",
			target_os = "redox",
		)))]
		BS0;
		#[cfg(not(any(
            target_env = "musl",
            target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
            target_os = "emscripten",
            target_os = "fuchsia",
            target_os = "redox",
        )))]
		BS1;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "redox",
		)))]
		FFDLY;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "fuchsia",
			target_os = "redox",
		)))]
		FF0;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "emscripten",
			target_os = "fuchsia",
			target_os = "redox",
		)))]
		FF1;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "redox",
		)))]
		VTDLY;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "fuchsia",
			target_os = "redox",
		)))]
		VT0;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "emscripten",
			target_os = "fuchsia",
			target_os = "redox",
		)))]
		VT1;
	}
	mod output_modes_tests;
}

define_type! {
	/// Low-level settings controlling how data is transferred.
	pub struct ControlModes {
		CSIZE;
		CS5;
		CS6;
		CS7;
		CS8;
		CSTOPB;
		CREAD;
		PARENB;
		PARODD;
		HUPCL;
		CLOCAL;
		#[cfg(not(any(target_os = "aix", target_os = "nto", target_os = "redox")))]
		CRTSCTS;
		#[cfg(not(any(
            target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
            target_os = "aix",
            target_os = "emscripten",
            target_os = "haiku",
            target_os = "hurd",
            target_os = "nto",
            target_os = "redox",
        )))]
		CMSPAR;
	}
	mod control_modes_tests;
}

define_type! {
	/// General high-level settings.
	pub struct LocalModes {
		#[cfg(not(target_os = "redox"))]
		ECHOCTL;
		#[cfg(not(any(target_os = "cygwin", target_os = "nto", target_os = "redox")))]
		ECHOPRT;
		#[cfg(not(target_os = "redox"))]
		ECHOKE;
		#[cfg(not(any(target_os = "nto", target_os = "redox")))]
		FLUSHO;
		#[cfg(not(any(target_os = "cygwin", target_os = "nto", target_os = "redox")))]
		PENDIN;
		#[cfg(not(any(
            target_os = "aix",
            target_os = "cygwin",
            target_os = "haiku",
            target_os = "nto",
            target_os = "redox",
        )))]
		EXTPROC;
		ISIG;
		ICANON;
		ECHO;
		ECHOE;
		ECHOK;
		ECHONL;
		NOFLSH;
		TOSTOP;
		IEXTEN;
	}
	mod local_modes_tests;
}

/// Speeds constants for use in [`super::TerminalMode::set_speed`]
pub mod speed {
	pub use rustix::termios::speed::*;
}

#[derive(Clone)]
pub struct SpecialCodes(termios::SpecialCodes);

impl HasInner for SpecialCodes {
	type Inner = termios::SpecialCodes;
}

impl FromInner for SpecialCodes {
	#[inline]
	fn from_inner(inner: Self::Inner) -> Self {
		Self(inner)
	}
}

impl IntoInner for SpecialCodes {
	#[inline]
	fn into_inner(self) -> Self::Inner {
		self.0
	}
}

impl AsInner for SpecialCodes {
	#[inline]
	fn as_inner(&self) -> &Self::Inner {
		&self.0
	}
}

impl core::ops::Index<SpecialCodeIndex> for SpecialCodes {
	type Output = u8;

	#[inline]
	fn index(&self, index: SpecialCodeIndex) -> &Self::Output {
		&self.0[index.0]
	}
}

impl core::ops::IndexMut<SpecialCodeIndex> for SpecialCodes {
	#[inline]
	fn index_mut(&mut self, index: SpecialCodeIndex) -> &mut Self::Output {
		&mut self.0[index.0]
	}
}

impl fmt::Debug for SpecialCodes {
	#[inline]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		fmt::Debug::fmt(&self.0, f)
	}
}

// Despite being defined by `define_type!`, the bits of the integer do not
// correspond to flags. Instead, each constant is a different number
// representing a control character.
define_type! {flags_only
	pub struct SpecialCodeIndex {
		VINTR;
		VQUIT;
		VERASE;
		VKILL;
		VEOF;
		VTIME;
		VMIN;
		#[cfg(not(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "aix",
			target_os = "haiku",
			target_os = "hurd",
			target_os = "nto",
		)))]
		VSWTC;
		VSTART;
		VSTOP;
		VSUSP;
		VEOL;
		#[cfg(not(target_os = "haiku"))]
		VREPRINT;
		#[cfg(not(any(target_os = "aix", target_os = "haiku")))]
		VDISCARD;
		#[cfg(not(any(target_os = "aix", target_os = "haiku")))]
		VWERASE;
		#[cfg(not(target_os = "haiku"))]
		VLNEXT;
		VEOL2;
		#[cfg(any(target_os = "haiku", target_os = "nto"))]
		VSWTCH;
		#[cfg(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "aix",
			target_os = "hurd",
			target_os = "nto"
		))]
		VDSUSP;
		#[cfg(any(
			target_vendor = "apple",
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "openbsd",
			target_os = "netbsd",
			target_os = "hurd",
			target_os = "illumos"
		))]
		VSTATUS;
		#[cfg(any(
			target_os = "freebsd",
			target_os = "dragonfly",
			target_os = "illumos"
		))]
		VERASE2;
	}
}
