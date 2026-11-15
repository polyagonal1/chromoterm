use std::{
	fmt,
	cell::{RefCell, Ref, RefMut}
};

use rustix::termios::Termios;

use super::{
	HasInner, FromInner, IntoInner, AsInner,
	InputModes, OutputModes, LocalModes, ControlModes,
	SpecialCodes,
};

/// Terminal attributes.
///
/// See [the module documentation][`super`] for more info.
#[derive(Clone)]
pub struct TerminalMode {
	pub(super) termios: RefCell<Termios>,
	pub input_modes: InputModes,
	pub output_modes: OutputModes,
	pub local_modes: LocalModes,
	pub control_modes: ControlModes,
	pub special_codes: SpecialCodes,
}

impl HasInner for TerminalMode {
	type Inner = Termios;
}

impl FromInner for TerminalMode {
	#[inline]
	fn from_inner(termios: Termios) -> Self {
		TerminalMode {
			termios: RefCell::new(termios.clone()),
			input_modes: InputModes::from_inner(termios.input_modes),
			output_modes: OutputModes::from_inner(termios.output_modes),
			local_modes: LocalModes::from_inner(termios.local_modes),
			control_modes: ControlModes::from_inner(termios.control_modes),
			special_codes: SpecialCodes::from_inner(termios.special_codes),
		}
	}
}

impl IntoInner for TerminalMode {
	/// Returns the inner `Termios` struct as-is, without pre-updating them to 
	/// match the user-facing fields.
	#[inline]
	fn into_inner(self) -> Self::Inner {
		self.termios.into_inner()
	}
}

impl fmt::Debug for TerminalMode {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("TerminalMode")
			.field("output_modes", &self.output_modes)
			.field("input_modes", &self.input_modes)
			.field("local_modes", &self.local_modes)
			.field("control_modes", &self.control_modes)
			.field("special_codes", &self.special_codes)
			.field("input_speed", &self.termios.borrow().input_speed())
			.field("output_speed", &self.termios.borrow().output_speed())
			.finish()
	}
}

impl TerminalMode {
	/// Changes the fields of `termios_mut_ref` to the values of the
	/// user-facing fields.
	#[inline]
	pub(super) fn update_inner(&self, termios_mut_ref: &mut RefMut<Termios>) {
		termios_mut_ref.output_modes = *self.output_modes.as_inner();
		termios_mut_ref.input_modes = *self.input_modes.as_inner();
		termios_mut_ref.local_modes = *self.local_modes.as_inner();
		termios_mut_ref.control_modes = *self.control_modes.as_inner();
		termios_mut_ref.special_codes.clone_from(self.special_codes.as_inner());
	}

	/// Changes the user-facing fields of the struct to the ones in the inner
	/// termios struct.
	///
	/// This function takes an immutable borrow of `self.termios` which means
	/// ***no mutable borrows to `self.termios` must exist when calling this
	/// function otherwise it panics.***
	#[inline]
	pub(super) fn update_fields(&mut self) {
		let termios_ref: Ref<Termios> = self.termios.borrow();

		self.output_modes = OutputModes::from_inner(termios_ref.output_modes);
		self.input_modes = InputModes::from_inner(termios_ref.input_modes);
		self.local_modes = LocalModes::from_inner(termios_ref.local_modes);
		self.control_modes = ControlModes::from_inner(termios_ref.control_modes);
		self.special_codes = SpecialCodes::from_inner(termios_ref.special_codes.clone());
	}

	/// Makes `Self` represent raw mode.
	pub fn make_raw(&mut self) {
		// no other borrows to `self.termios` can be made while this borrow exists
		let mut termios_mut_ref: RefMut<Termios> = self.termios.borrow_mut();

		// Make sure the inner Termios struct is up-to-date with any changes
		// the user may have made to the public fields, reusing the same
		// mutable borrow to `self.termios`.
		TerminalMode::update_inner(&*self, &mut termios_mut_ref);

		termios_mut_ref.make_raw();
		// `self.update_fields` takes an immutable reference to `self.termios`
		// so `termios_mut_ref` must be dropped before `update_fields` is called.
		drop(termios_mut_ref);

		self.update_fields();
	}

	/// Tries to infer whether `self` has raw mode enabled.
	pub fn is_raw(&self) -> bool {
		// Flags set by cfmakeraw:
		// https://man7.org/linux/man-pages/man3/termios.3.html#:~:text=Raw%20mode,CS8;

		if self.input_modes.intersects(
			InputModes::PARMRK
				| InputModes::ISTRIP
				| InputModes::INLCR
				| InputModes::IGNCR
				| InputModes::ICRNL
				| InputModes::IXON
		) {
			return false
		}

		if self.output_modes.intersects(
			OutputModes::OPOST
		) {
			return false
		}

		if self.local_modes.intersects(
			LocalModes::ECHO
				| LocalModes::ECHONL
				| LocalModes::ICANON
				| LocalModes::ISIG
				| LocalModes::IEXTEN
		) {
			return false
		}

		true
	}
}