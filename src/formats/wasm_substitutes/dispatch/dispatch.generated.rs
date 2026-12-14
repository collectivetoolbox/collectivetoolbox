// SPDX-License-Identifier: AGPL-3.0-or-later
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

//! Generated shared dispatch types for native Rust WebAssembly substitutes.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap,
};

pub enum TailStep_i32 {
    Done(i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(usize, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(usize, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(usize, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(usize, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(usize, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(usize, i32, i32, i32, i32, i32, i32, i64),
    Call_p_i32_i32_i32_i32_i32_i32_ret_i32(usize, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(usize, i32, i32, i32, i32, i32, i64, i64, i64, i32),
    Call_p_i32_i32_i32_i32_i32_ret_i32(usize, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32(usize, i32, i32, i32, i32, i64, i64, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(usize, i32, i32, i32, i32, i64, i64, i64, i32),
    Call_p_i32_i32_i32_i32_i64_ret_i32(usize, i32, i32, i32, i32, i64),
    Call_p_i32_i32_i32_i32_ret_i32(usize, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i64_i32_i32_i32_ret_i32(usize, i32, i32, i32, i64, i32, i32, i32),
    Call_p_i32_i32_i32_i64_i32_i32_ret_i32(usize, i32, i32, i32, i64, i32, i32),
    Call_p_i32_i32_i32_i64_i32_ret_i32(usize, i32, i32, i32, i64, i32),
    Call_p_i32_i32_i32_i64_i64_i32_ret_i32(usize, i32, i32, i32, i64, i64, i32),
    Call_p_i32_i32_i32_i64_i64_i64_i32_ret_i32(usize, i32, i32, i32, i64, i64, i64, i32),
    Call_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32(usize, i32, i32, i32, i64, i64, i64, i64, i32),
    Call_p_i32_i32_i32_i64_i64_ret_i32(usize, i32, i32, i32, i64, i64),
    Call_p_i32_i32_i32_i64_ret_i32(usize, i32, i32, i32, i64),
    Call_p_i32_i32_i32_ret_i32(usize, i32, i32, i32),
    Call_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32(usize, i32, i32, i64, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i64_i32_i32_i32_i32_ret_i32(usize, i32, i32, i64, i32, i32, i32, i32),
    Call_p_i32_i32_i64_i32_i32_i32_ret_i32(usize, i32, i32, i64, i32, i32, i32),
    Call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(usize, i32, i32, i64, i32, i32, i64, i32),
    Call_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(usize, i32, i32, i64, i32, i32, i64, i64, i32),
    Call_p_i32_i32_i64_i32_i32_ret_i32(usize, i32, i32, i64, i32, i32),
    Call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(usize, i32, i32, i64, i32, i64, i64, i32),
    Call_p_i32_i32_i64_i32_ret_i32(usize, i32, i32, i64, i32),
    Call_p_i32_i32_i64_i64_i32_i32_ret_i32(usize, i32, i32, i64, i64, i32, i32),
    Call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(usize, i32, i32, i64, i64, i32, i64, i64, i32),
    Call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(usize, i32, i32, i64, i64, i32, i64, i64),
    Call_p_i32_i32_i64_i64_i32_ret_i32(usize, i32, i32, i64, i64, i32),
    Call_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(usize, i32, i32, i64, i64, i64, i32, i32, i32),
    Call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(usize, i32, i32, i64, i64, i64, i32, i32),
    Call_p_i32_i32_i64_i64_i64_i32_ret_i32(usize, i32, i32, i64, i64, i64, i32),
    Call_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32(usize, i32, i32, i64, i64, i64, i64, i64, i32),
    Call_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32(usize, i32, i32, i64, i64, i64, i64, i64, i64, i32),
    Call_p_i32_i32_i64_i64_i64_ret_i32(usize, i32, i32, i64, i64, i64),
    Call_p_i32_i32_i64_i64_ret_i32(usize, i32, i32, i64, i64),
    Call_p_i32_i32_i64_ret_i32(usize, i32, i32, i64),
    Call_p_i32_i32_ret_i32(usize, i32, i32),
    Call_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32(usize, i32, i64, i32, i32, i32, i32, i32, i32, i64, i64),
    Call_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(usize, i32, i64, i32, i32, i32, i32, i32, i64, i64),
    Call_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32(usize, i32, i64, i32, i32, i32, i32, i64, i64),
    Call_p_i32_i64_i32_i32_i32_i32_ret_i32(usize, i32, i64, i32, i32, i32, i32),
    Call_p_i32_i64_i32_i32_i32_ret_i32(usize, i32, i64, i32, i32, i32),
    Call_p_i32_i64_i32_i32_i64_i64_ret_i32(usize, i32, i64, i32, i32, i64, i64),
    Call_p_i32_i64_i32_i32_ret_i32(usize, i32, i64, i32, i32),
    Call_p_i32_i64_i32_i64_i32_i32_i32_ret_i32(usize, i32, i64, i32, i64, i32, i32, i32),
    Call_p_i32_i64_i32_i64_i32_i64_i64_ret_i32(usize, i32, i64, i32, i64, i32, i64, i64),
    Call_p_i32_i64_i32_i64_i64_ret_i32(usize, i32, i64, i32, i64, i64),
    Call_p_i32_i64_i32_i64_ret_i32(usize, i32, i64, i32, i64),
    Call_p_i32_i64_i32_ret_i32(usize, i32, i64, i32),
    Call_p_i32_i64_i64_i32_i32_i64_ret_i32(usize, i32, i64, i64, i32, i32, i64),
    Call_p_i32_i64_i64_i32_i64_i32_ret_i32(usize, i32, i64, i64, i32, i64, i32),
    Call_p_i32_i64_i64_i32_ret_i32(usize, i32, i64, i64, i32),
    Call_p_i32_i64_i64_i64_i32_i32_i32_ret_i32(usize, i32, i64, i64, i64, i32, i32, i32),
    Call_p_i32_i64_i64_i64_i32_i32_ret_i32(usize, i32, i64, i64, i64, i32, i32),
    Call_p_i32_i64_i64_i64_i32_i64_ret_i32(usize, i32, i64, i64, i64, i32, i64),
    Call_p_i32_i64_i64_i64_i32_ret_i32(usize, i32, i64, i64, i64, i32),
    Call_p_i32_i64_i64_i64_i64_i32_ret_i32(usize, i32, i64, i64, i64, i64, i32),
    Call_p_i32_i64_i64_i64_i64_ret_i32(usize, i32, i64, i64, i64, i64),
    Call_p_i32_i64_i64_i64_ret_i32(usize, i32, i64, i64, i64),
    Call_p_i32_i64_i64_ret_i32(usize, i32, i64, i64),
    Call_p_i32_i64_ret_i32(usize, i32, i64),
    Call_p_i32_ret_i32(usize, i32),
    Call_p_i64_i32_i32_i32_i32_i32_ret_i32(usize, i64, i32, i32, i32, i32, i32),
    Call_p_i64_i32_i32_i32_ret_i32(usize, i64, i32, i32, i32),
    Call_p_i64_i32_ret_i32(usize, i64, i32),
    Call_p_i64_i64_i32_i32_i32_ret_i32(usize, i64, i64, i32, i32, i32),
    Call_p_i64_i64_i32_i32_ret_i32(usize, i64, i64, i32, i32),
    Call_p_i64_i64_i32_ret_i32(usize, i64, i64, i32),
    Call_p_i64_i64_i64_i64_ret_i32(usize, i64, i64, i64, i64),
    Call_p_i64_i64_ret_i32(usize, i64, i64),
    Call_p_i64_ret_i32(usize, i64),
    Call_p_unit_ret_i32(usize),
}

pub enum TailStep_i64 {
    Done(i64),
    Call_p_i32_i32_i64_i64_ret_i64(usize, i32, i32, i64, i64),
    Call_p_i32_i32_i64_ret_i64(usize, i32, i32, i64),
    Call_p_i32_i32_ret_i64(usize, i32, i32),
    Call_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(usize, i32, i64, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i64_i32_i32_i32_i32_ret_i64(usize, i32, i64, i32, i32, i32, i32),
    Call_p_i32_i64_i32_i32_ret_i64(usize, i32, i64, i32, i32),
    Call_p_i32_i64_i32_ret_i64(usize, i32, i64, i32),
    Call_p_i32_i64_i64_i32_i32_ret_i64(usize, i32, i64, i64, i32, i32),
    Call_p_i32_i64_i64_i32_ret_i64(usize, i32, i64, i64, i32),
    Call_p_i32_i64_i64_i64_ret_i64(usize, i32, i64, i64, i64),
    Call_p_i32_i64_i64_ret_i64(usize, i32, i64, i64),
    Call_p_i32_i64_ret_i64(usize, i32, i64),
    Call_p_i32_ret_i64(usize, i32),
    Call_p_i64_i32_ret_i64(usize, i64, i32),
    Call_p_i64_i64_i32_ret_i64(usize, i64, i64, i32),
    Call_p_i64_i64_ret_i64(usize, i64, i64),
    Call_p_i64_ret_i64(usize, i64),
    Call_p_unit_ret_i64(usize),
}

pub enum TailStep_void {
    Done(()),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_i32_i64_ret_void(usize, i32, i32, i32, i32, i32, i64),
    Call_p_i32_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i32_ret_void(usize, i32, i32, i32, i32),
    Call_p_i32_i32_i32_i64_ret_void(usize, i32, i32, i32, i64),
    Call_p_i32_i32_i32_ret_void(usize, i32, i32, i32),
    Call_p_i32_i32_i64_ret_void(usize, i32, i32, i64),
    Call_p_i32_i32_ret_void(usize, i32, i32),
    Call_p_i32_i64_i32_ret_void(usize, i32, i64, i32),
    Call_p_i32_i64_i64_i32_ret_void(usize, i32, i64, i64, i32),
    Call_p_i32_i64_i64_ret_void(usize, i32, i64, i64),
    Call_p_i32_i64_ret_void(usize, i32, i64),
    Call_p_i32_ret_void(usize, i32),
    Call_p_i64_i32_i32_ret_void(usize, i64, i32, i32),
    Call_p_i64_i32_ret_void(usize, i64, i32),
    Call_p_unit_ret_void(usize),
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i64_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i64_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_i64_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i64, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i64, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i64_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i64_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i64_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_ret_void {
    pub func: Callee_p_i32_i32_i32_i64_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_i64_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_i32_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i32_i32_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i32_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i32_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_i32_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i64_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_i64_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_ret_i64 {
    pub func: Callee_p_i32_i32_i64_i64_ret_i64,
    pub step: Option<StepCallee_p_i32_i32_i64_i64_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i32_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i32_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_ret_i64 {
    pub func: Callee_p_i32_i32_i64_ret_i64,
    pub step: Option<StepCallee_p_i32_i32_i64_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_ret_void {
    pub func: Callee_p_i32_i32_i64_ret_void,
    pub step: Option<StepCallee_p_i32_i32_i64_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_ret_i64 {
    pub func: Callee_p_i32_i32_ret_i64,
    pub step: Option<StepCallee_p_i32_i32_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64,
    pub step: Option<StepCallee_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i32_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i32_i32_i32_i32_ret_i64,
    pub step: Option<StepCallee_p_i32_i64_i32_i32_i32_i32_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i32_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i32_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i32_i32_ret_i64,
    pub step: Option<StepCallee_p_i32_i64_i32_i32_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i64_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i64_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i64_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i64_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i64, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i64_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i64, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i64_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i64_i32_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i64_i32_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i32_ret_i64,
    pub step: Option<StepCallee_p_i32_i64_i32_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i64_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_ret_void {
    pub func: Callee_p_i32_i64_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i64_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i32_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i32_i32_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_i32_i32_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i32_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i64_i32_i32_ret_i64,
    pub step: Option<StepCallee_p_i32_i64_i64_i32_i32_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i32_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i32_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_i32_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i64_i32_ret_i64,
    pub step: Option<StepCallee_p_i32_i64_i64_i32_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i32_ret_void {
    pub func: Callee_p_i32_i64_i64_i32_ret_void,
    pub step: Option<StepCallee_p_i32_i64_i64_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i64_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_i64_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i64_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_i64_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i64_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i64_i32_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_i64_i32_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_ret_i64 {
    pub func: Callee_p_i32_i64_i64_i64_ret_i64,
    pub step: Option<StepCallee_p_i32_i64_i64_i64_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_ret_i64 {
    pub func: Callee_p_i32_i64_i64_ret_i64,
    pub step: Option<StepCallee_p_i32_i64_i64_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i64_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_ret_void {
    pub func: Callee_p_i32_i64_i64_ret_void,
    pub step: Option<StepCallee_p_i32_i64_i64_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i64_ret_i32,
    pub step: Option<StepCallee_p_i32_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_ret_i64 {
    pub func: Callee_p_i32_i64_ret_i64,
    pub step: Option<StepCallee_p_i32_i64_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_ret_void {
    pub func: Callee_p_i32_i64_ret_void,
    pub step: Option<StepCallee_p_i32_i64_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_ret_i32 {
    pub func: Callee_p_i32_ret_i32,
    pub step: Option<StepCallee_p_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_ret_i64 {
    pub func: Callee_p_i32_ret_i64,
    pub step: Option<StepCallee_p_i32_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_ret_void {
    pub func: Callee_p_i32_ret_void,
    pub step: Option<StepCallee_p_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i64_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i64_i32_i32_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i64_i32_i32_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i64_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i64_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i64_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i32_i32_ret_void {
    pub func: Callee_p_i64_i32_i32_ret_void,
    pub step: Option<StepCallee_p_i64_i32_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i32_ret_i32 {
    pub func: Callee_p_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i32_ret_i64 {
    pub func: Callee_p_i64_i32_ret_i64,
    pub step: Option<StepCallee_p_i64_i32_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_i64_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i32_ret_void {
    pub func: Callee_p_i64_i32_ret_void,
    pub step: Option<StepCallee_p_i64_i32_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i64_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i64_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i64_i64_i32_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i64_i64_i32_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i64_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i64_i64_i32_i32_ret_i32,
    pub step: Option<StepCallee_p_i64_i64_i32_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i64_i64_i32_ret_i32,
    pub step: Option<StepCallee_p_i64_i64_i32_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i64_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i64_i32_ret_i64 {
    pub func: Callee_p_i64_i64_i32_ret_i64,
    pub step: Option<StepCallee_p_i64_i64_i32_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i64_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i64_i64_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i64_i64_i64_ret_i32 {
    pub func: Callee_p_i64_i64_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i64_i64_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i64_ret_i32 {
    pub func: Callee_p_i64_i64_ret_i32,
    pub step: Option<StepCallee_p_i64_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i64_ret_i64 {
    pub func: Callee_p_i64_i64_ret_i64,
    pub step: Option<StepCallee_p_i64_i64_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_ret_i32 {
    pub func: Callee_p_i64_ret_i32,
    pub step: Option<StepCallee_p_i64_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_ret_i64 {
    pub func: Callee_p_i64_ret_i64,
    pub step: Option<StepCallee_p_i64_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_unit_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

pub type StepCallee_p_unit_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_unit_ret_i32 {
    pub func: Callee_p_unit_ret_i32,
    pub step: Option<StepCallee_p_unit_ret_i32>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_unit_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

pub type StepCallee_p_unit_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_unit_ret_i64 {
    pub func: Callee_p_unit_ret_i64,
    pub step: Option<StepCallee_p_unit_ret_i64>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_unit_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

pub type StepCallee_p_unit_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_unit_ret_void {
    pub func: Callee_p_unit_ret_void,
    pub step: Option<StepCallee_p_unit_ret_void>,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub struct ModuleDispatch {
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_i64_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i64_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i64_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i64_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i64_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i64_ret_i32],
    pub sig_p_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i64_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i64_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i64_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i64_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i64_i32_ret_i32],
    pub sig_p_i32_i32_i32_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i32_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i64_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i32_i64_i64_ret_i32: &'static [Bound_p_i32_i32_i32_i64_i64_ret_i32],
    pub sig_p_i32_i32_i32_i64_ret_i32: &'static [Bound_p_i32_i32_i32_i64_ret_i32],
    pub sig_p_i32_i32_i32_i64_ret_void: &'static [Bound_p_i32_i32_i32_i64_ret_void],
    pub sig_p_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i64_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i64_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_i32_ret_i32],
    pub sig_p_i32_i32_i64_i32_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i32_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i32_i64_i64_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i32_i64_i64_ret_i32],
    pub sig_p_i32_i32_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i64_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i64_i32_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i64_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i64_ret_i32],
    pub sig_p_i32_i32_i64_i64_ret_i32: &'static [Bound_p_i32_i32_i64_i64_ret_i32],
    pub sig_p_i32_i32_i64_i64_ret_i64: &'static [Bound_p_i32_i32_i64_i64_ret_i64],
    pub sig_p_i32_i32_i64_ret_i32: &'static [Bound_p_i32_i32_i64_ret_i32],
    pub sig_p_i32_i32_i64_ret_i64: &'static [Bound_p_i32_i32_i64_ret_i64],
    pub sig_p_i32_i32_i64_ret_void: &'static [Bound_p_i32_i32_i64_ret_void],
    pub sig_p_i32_i32_ret_i32: &'static [Bound_p_i32_i32_ret_i32],
    pub sig_p_i32_i32_ret_i64: &'static [Bound_p_i32_i32_ret_i64],
    pub sig_p_i32_i32_ret_void: &'static [Bound_p_i32_i32_ret_void],
    pub sig_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32: &'static [Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32],
    pub sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64: &'static [Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64],
    pub sig_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32: &'static [Bound_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32],
    pub sig_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32: &'static [Bound_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32],
    pub sig_p_i32_i64_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i64_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i64_i32_i32_i32_i32_ret_i64: &'static [Bound_p_i32_i64_i32_i32_i32_i32_ret_i64],
    pub sig_p_i32_i64_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i64_i32_i32_i32_ret_i32],
    pub sig_p_i32_i64_i32_i32_i64_i64_ret_i32: &'static [Bound_p_i32_i64_i32_i32_i64_i64_ret_i32],
    pub sig_p_i32_i64_i32_i32_ret_i32: &'static [Bound_p_i32_i64_i32_i32_ret_i32],
    pub sig_p_i32_i64_i32_i32_ret_i64: &'static [Bound_p_i32_i64_i32_i32_ret_i64],
    pub sig_p_i32_i64_i32_i64_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i64_i32_i64_i32_i32_i32_ret_i32],
    pub sig_p_i32_i64_i32_i64_i32_i64_i64_ret_i32: &'static [Bound_p_i32_i64_i32_i64_i32_i64_i64_ret_i32],
    pub sig_p_i32_i64_i32_i64_i64_ret_i32: &'static [Bound_p_i32_i64_i32_i64_i64_ret_i32],
    pub sig_p_i32_i64_i32_i64_ret_i32: &'static [Bound_p_i32_i64_i32_i64_ret_i32],
    pub sig_p_i32_i64_i32_ret_i32: &'static [Bound_p_i32_i64_i32_ret_i32],
    pub sig_p_i32_i64_i32_ret_i64: &'static [Bound_p_i32_i64_i32_ret_i64],
    pub sig_p_i32_i64_i32_ret_void: &'static [Bound_p_i32_i64_i32_ret_void],
    pub sig_p_i32_i64_i64_i32_i32_i64_ret_i32: &'static [Bound_p_i32_i64_i64_i32_i32_i64_ret_i32],
    pub sig_p_i32_i64_i64_i32_i32_ret_i64: &'static [Bound_p_i32_i64_i64_i32_i32_ret_i64],
    pub sig_p_i32_i64_i64_i32_i64_i32_ret_i32: &'static [Bound_p_i32_i64_i64_i32_i64_i32_ret_i32],
    pub sig_p_i32_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i64_i64_i32_ret_i32],
    pub sig_p_i32_i64_i64_i32_ret_i64: &'static [Bound_p_i32_i64_i64_i32_ret_i64],
    pub sig_p_i32_i64_i64_i32_ret_void: &'static [Bound_p_i32_i64_i64_i32_ret_void],
    pub sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32],
    pub sig_p_i32_i64_i64_i64_i32_i32_ret_i32: &'static [Bound_p_i32_i64_i64_i64_i32_i32_ret_i32],
    pub sig_p_i32_i64_i64_i64_i32_i64_ret_i32: &'static [Bound_p_i32_i64_i64_i64_i32_i64_ret_i32],
    pub sig_p_i32_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i64_i64_i64_i32_ret_i32],
    pub sig_p_i32_i64_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i64_i64_i64_i64_i32_ret_i32],
    pub sig_p_i32_i64_i64_i64_i64_ret_i32: &'static [Bound_p_i32_i64_i64_i64_i64_ret_i32],
    pub sig_p_i32_i64_i64_i64_ret_i32: &'static [Bound_p_i32_i64_i64_i64_ret_i32],
    pub sig_p_i32_i64_i64_i64_ret_i64: &'static [Bound_p_i32_i64_i64_i64_ret_i64],
    pub sig_p_i32_i64_i64_ret_i32: &'static [Bound_p_i32_i64_i64_ret_i32],
    pub sig_p_i32_i64_i64_ret_i64: &'static [Bound_p_i32_i64_i64_ret_i64],
    pub sig_p_i32_i64_i64_ret_void: &'static [Bound_p_i32_i64_i64_ret_void],
    pub sig_p_i32_i64_ret_i32: &'static [Bound_p_i32_i64_ret_i32],
    pub sig_p_i32_i64_ret_i64: &'static [Bound_p_i32_i64_ret_i64],
    pub sig_p_i32_i64_ret_void: &'static [Bound_p_i32_i64_ret_void],
    pub sig_p_i32_ret_i32: &'static [Bound_p_i32_ret_i32],
    pub sig_p_i32_ret_i64: &'static [Bound_p_i32_ret_i64],
    pub sig_p_i32_ret_void: &'static [Bound_p_i32_ret_void],
    pub sig_p_i64_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i64_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i64_i32_i32_i32_ret_i32: &'static [Bound_p_i64_i32_i32_i32_ret_i32],
    pub sig_p_i64_i32_i32_ret_void: &'static [Bound_p_i64_i32_i32_ret_void],
    pub sig_p_i64_i32_ret_i32: &'static [Bound_p_i64_i32_ret_i32],
    pub sig_p_i64_i32_ret_i64: &'static [Bound_p_i64_i32_ret_i64],
    pub sig_p_i64_i32_ret_void: &'static [Bound_p_i64_i32_ret_void],
    pub sig_p_i64_i64_i32_i32_i32_ret_i32: &'static [Bound_p_i64_i64_i32_i32_i32_ret_i32],
    pub sig_p_i64_i64_i32_i32_ret_i32: &'static [Bound_p_i64_i64_i32_i32_ret_i32],
    pub sig_p_i64_i64_i32_ret_i32: &'static [Bound_p_i64_i64_i32_ret_i32],
    pub sig_p_i64_i64_i32_ret_i64: &'static [Bound_p_i64_i64_i32_ret_i64],
    pub sig_p_i64_i64_i64_i64_ret_i32: &'static [Bound_p_i64_i64_i64_i64_ret_i32],
    pub sig_p_i64_i64_ret_i32: &'static [Bound_p_i64_i64_ret_i32],
    pub sig_p_i64_i64_ret_i64: &'static [Bound_p_i64_i64_ret_i64],
    pub sig_p_i64_ret_i32: &'static [Bound_p_i64_ret_i32],
    pub sig_p_i64_ret_i64: &'static [Bound_p_i64_ret_i64],
    pub sig_p_unit_ret_i32: &'static [Bound_p_unit_ret_i32],
    pub sig_p_unit_ret_i64: &'static [Bound_p_unit_ret_i64],
    pub sig_p_unit_ret_void: &'static [Bound_p_unit_ret_void],
}

impl ModuleDispatch {
    pub const EMPTY: Self = Self {
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i64_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i64_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i64_ret_i32: &[],
        sig_p_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i64_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i64_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i64_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i64_i64_ret_i32: &[],
        sig_p_i32_i32_i32_i64_ret_i32: &[],
        sig_p_i32_i32_i32_i64_ret_void: &[],
        sig_p_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i32_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i32_i64_i64_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i64_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i64_ret_i32: &[],
        sig_p_i32_i32_i64_i64_ret_i32: &[],
        sig_p_i32_i32_i64_i64_ret_i64: &[],
        sig_p_i32_i32_i64_ret_i32: &[],
        sig_p_i32_i32_i64_ret_i64: &[],
        sig_p_i32_i32_i64_ret_void: &[],
        sig_p_i32_i32_ret_i32: &[],
        sig_p_i32_i32_ret_i64: &[],
        sig_p_i32_i32_ret_void: &[],
        sig_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32: &[],
        sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64: &[],
        sig_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32: &[],
        sig_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32: &[],
        sig_p_i32_i64_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i64_i32_i32_i32_i32_ret_i64: &[],
        sig_p_i32_i64_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i64_i32_i32_i64_i64_ret_i32: &[],
        sig_p_i32_i64_i32_i32_ret_i32: &[],
        sig_p_i32_i64_i32_i32_ret_i64: &[],
        sig_p_i32_i64_i32_i64_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i64_i32_i64_i32_i64_i64_ret_i32: &[],
        sig_p_i32_i64_i32_i64_i64_ret_i32: &[],
        sig_p_i32_i64_i32_i64_ret_i32: &[],
        sig_p_i32_i64_i32_ret_i32: &[],
        sig_p_i32_i64_i32_ret_i64: &[],
        sig_p_i32_i64_i32_ret_void: &[],
        sig_p_i32_i64_i64_i32_i32_i64_ret_i32: &[],
        sig_p_i32_i64_i64_i32_i32_ret_i64: &[],
        sig_p_i32_i64_i64_i32_i64_i32_ret_i32: &[],
        sig_p_i32_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i64_i64_i32_ret_i64: &[],
        sig_p_i32_i64_i64_i32_ret_void: &[],
        sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i64_i64_i64_i32_i32_ret_i32: &[],
        sig_p_i32_i64_i64_i64_i32_i64_ret_i32: &[],
        sig_p_i32_i64_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i64_i64_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i64_i64_i64_i64_ret_i32: &[],
        sig_p_i32_i64_i64_i64_ret_i32: &[],
        sig_p_i32_i64_i64_i64_ret_i64: &[],
        sig_p_i32_i64_i64_ret_i32: &[],
        sig_p_i32_i64_i64_ret_i64: &[],
        sig_p_i32_i64_i64_ret_void: &[],
        sig_p_i32_i64_ret_i32: &[],
        sig_p_i32_i64_ret_i64: &[],
        sig_p_i32_i64_ret_void: &[],
        sig_p_i32_ret_i32: &[],
        sig_p_i32_ret_i64: &[],
        sig_p_i32_ret_void: &[],
        sig_p_i64_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i64_i32_i32_i32_ret_i32: &[],
        sig_p_i64_i32_i32_ret_void: &[],
        sig_p_i64_i32_ret_i32: &[],
        sig_p_i64_i32_ret_i64: &[],
        sig_p_i64_i32_ret_void: &[],
        sig_p_i64_i64_i32_i32_i32_ret_i32: &[],
        sig_p_i64_i64_i32_i32_ret_i32: &[],
        sig_p_i64_i64_i32_ret_i32: &[],
        sig_p_i64_i64_i32_ret_i64: &[],
        sig_p_i64_i64_i64_i64_ret_i32: &[],
        sig_p_i64_i64_ret_i32: &[],
        sig_p_i64_i64_ret_i64: &[],
        sig_p_i64_ret_i32: &[],
        sig_p_i64_ret_i64: &[],
        sig_p_unit_ret_i32: &[],
        sig_p_unit_ret_i64: &[],
        sig_p_unit_ret_void: &[],
    };

    #[inline(never)]
    pub fn trampoline_i32(&'static self, vm: &mut SubstituteVm, mut step: TailStep_i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        loop {
            match step {
                TailStep_i32::Done(val) => return Ok(val),
                TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i64_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i32_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i64_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i32_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i64_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7) => {
                    let bound = self.sig_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_i64_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8) => {
                    let bound = self.sig_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i32_i64_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7) => {
                    let bound = self.sig_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i32_i64_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i32_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7) => {
                    let bound = self.sig_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i32_i64_i64_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7) => {
                    let bound = self.sig_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i32_i64_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7) => {
                    let bound = self.sig_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8) => {
                    let bound = self.sig_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i32_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_i64_ret_i32(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_i32::Call_p_i32_i32_ret_i32(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9) => {
                    let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8) => {
                    let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7) => {
                    let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i64_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i32_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i64_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i64_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i64_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i64_i32_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i64_i32_i64_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i64_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_i64_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i64_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i32_ret_i32(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_i32_i32_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i64_i64_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_i32_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i64_i64_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_i64_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_i64_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i64_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_i64_i32_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i64_i64_i64_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i64_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_i64_ret_i32(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_i32::Call_p_i32_i64_ret_i32(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_i32::Call_p_i32_ret_i32(bound_idx, p0) => {
                    let bound = self.sig_p_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
                    }
                }
                TailStep_i32::Call_p_i64_i32_i32_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i64_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i32::Call_p_i64_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i64_i32_ret_i32(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_i32::Call_p_i64_i64_i32_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i32::Call_p_i64_i64_i32_i32_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i64_i64_i32_ret_i32(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_i32::Call_p_i64_i64_i64_i64_ret_i32(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i64_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i32::Call_p_i64_i64_ret_i32(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_i32::Call_p_i64_ret_i32(bound_idx, p0) => {
                    let bound = self.sig_p_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
                    }
                }
                TailStep_i32::Call_p_unit_ret_i32(bound_idx) => {
                    let bound = self.sig_p_unit_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, host);
                    }
                }
            }
        }
    }

    #[inline(never)]
    pub fn trampoline_i64(&'static self, vm: &mut SubstituteVm, mut step: TailStep_i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        loop {
            match step {
                TailStep_i64::Done(val) => return Ok(val),
                TailStep_i64::Call_p_i32_i32_i64_i64_ret_i64(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i32_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i64::Call_p_i32_i32_i64_ret_i64(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i32_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_i64::Call_p_i32_i32_ret_i64(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_i64::Call_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7) => {
                    let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
                    }
                }
                TailStep_i64::Call_p_i32_i64_i32_i32_i32_i32_ret_i64(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i64_i32_i32_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_i64::Call_p_i32_i64_i32_i32_ret_i64(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i64_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i64::Call_p_i32_i64_i32_ret_i64(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_i64::Call_p_i32_i64_i64_i32_i32_ret_i64(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i64_i64_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_i64::Call_p_i32_i64_i64_i32_ret_i64(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i64_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i64::Call_p_i32_i64_i64_i64_ret_i64(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i64_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_i64::Call_p_i32_i64_i64_ret_i64(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_i64::Call_p_i32_i64_ret_i64(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i32_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_i64::Call_p_i32_ret_i64(bound_idx, p0) => {
                    let bound = self.sig_p_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
                    }
                }
                TailStep_i64::Call_p_i64_i32_ret_i64(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_i64::Call_p_i64_i64_i32_ret_i64(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i64_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_i64::Call_p_i64_i64_ret_i64(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_i64::Call_p_i64_ret_i64(bound_idx, p0) => {
                    let bound = self.sig_p_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
                    }
                }
                TailStep_i64::Call_p_unit_ret_i64(bound_idx) => {
                    let bound = self.sig_p_unit_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, host);
                    }
                }
            }
        }
    }

    #[inline(never)]
    pub fn trampoline_void(&'static self, vm: &mut SubstituteVm, mut step: TailStep_void, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        loop {
            match step {
                TailStep_void::Done(val) => return Ok(val),
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_i64_ret_void(bound_idx, p0, p1, p2, p3, p4, p5) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3, p4) => {
                    let bound = self.sig_p_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i32_ret_void(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_i64_ret_void(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i32_ret_void(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_i64_ret_void(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_void::Call_p_i32_i32_ret_void(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_void::Call_p_i32_i64_i32_ret_void(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i64_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_void::Call_p_i32_i64_i64_i32_ret_void(bound_idx, p0, p1, p2, p3) => {
                    let bound = self.sig_p_i32_i64_i64_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
                    }
                }
                TailStep_void::Call_p_i32_i64_i64_ret_void(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i32_i64_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_void::Call_p_i32_i64_ret_void(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_void::Call_p_i32_ret_void(bound_idx, p0) => {
                    let bound = self.sig_p_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
                    }
                }
                TailStep_void::Call_p_i64_i32_i32_ret_void(bound_idx, p0, p1, p2) => {
                    let bound = self.sig_p_i64_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, p2, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
                    }
                }
                TailStep_void::Call_p_i64_i32_ret_void(bound_idx, p0, p1) => {
                    let bound = self.sig_p_i64_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, p0, p1, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
                    }
                }
                TailStep_void::Call_p_unit_ret_void(bound_idx) => {
                    let bound = self.sig_p_unit_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
                    if let Some(step_fn) = bound.step {
                        step = step_fn(vm, self, bound.globals, bound.callees, host)?;
                    } else {
                        return (bound.func)(vm, self, bound.globals, bound.callees, host);
                    }
                }
            }
        }
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6, p7))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i64, p7: i64, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i64, p7: i64, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i64, p7: i64, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i64, p7: i64, p8: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_i64_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_i64_ret_void(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, p5: i64, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, p5: i64, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, p5: i64, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, p5: i64, p6: i32, p7: i32, p8: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, p5: i64, p6: i64, p7: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_i64_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i32_ret_void(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i64_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i64_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i64_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i64_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i64, p6: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i64_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i64, p6: i64, p7: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i64_i64_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_i64_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_i64_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_i64_ret_void(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i32_ret_i32(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i32_ret_void(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, p6: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i64, p7: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i32_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64, p7: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, p7: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i64, p6: i64, p7: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i64, p6: i64, p7: i64, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i64, p6: i64, p7: i64, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i64, p6: i64, p7: i64, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i64, p6: i64, p7: i64, p8: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_i64_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_i64_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_i64_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i32_i64_i64_ret_i64(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_i64_ret_i32(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i32_i64_ret_i64(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_i64_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_i64_ret_void(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i32_ret_i32(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i32_ret_i64(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i32_ret_void(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i64, p9: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i64, p9: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i64, p9: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i64, p9: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(idx, p0, p1, p2, p3, p4, p5, p6, p7))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i64, p8: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i64, p8: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i64, p8: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i64, p8: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7, p8))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64, p7: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64, p7: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64, p7: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64, p7: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6, p7))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i32_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i32_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i32_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i32_i32_i32_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i64_i32_i32_i32_i32_ret_i64(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i64, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i64, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i64, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i32_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i64, p5: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i32_i64_i64_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i32_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i32_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i64_i32_i32_ret_i64(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i64_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i64_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i64_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i64_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i64, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i64_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i64_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i64, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i64_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i64_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i64, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i64_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i64_i32_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i64, p6: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i64_i32_i64_i64_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i64, p4: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i64_i64_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_i64_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i32_ret_i32(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i64_i32_ret_i64(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i64_i32_ret_void(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i32_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i32_i32_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, p5: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_i32_i32_i64_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i32_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i32_i32_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i32) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i64_i64_i32_i32_ret_i64(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i32_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i32_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i64, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_i32_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i32_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i64_i64_i32_ret_i64(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i64_i64_i32_ret_void(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i64_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, p6: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_i64_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5, p6))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i64_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_i64_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i64_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i64_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i64_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i64_i32_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_i64_i32_i64_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_i64_i64_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_i64_i64_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_i64_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_i64_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i64_i64_i64_ret_i64(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_i64_ret_i32(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i64_i64_ret_i64(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_i64_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_i64_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i64_i64_ret_void(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_i64_ret_i32(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_i64_ret_i64(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_i64_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_i64_ret_void(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i32_ret_i32(idx, p0))
    }

    #[inline(never)]
    pub fn call_p_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i32_ret_i64(idx, p0))
    }

    #[inline(never)]
    pub fn call_p_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i32_ret_void(idx, p0))
    }

    #[inline(never)]
    pub fn call_p_i64_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i32_i32_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i64_i32_i32_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4, p5))
    }

    #[inline(never)]
    pub fn call_p_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32, p2: i32, p3: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i64_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i64_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i64_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i64_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i32_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32, p2: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i64_i32_i32_ret_void(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i64_i32_ret_i32(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i32_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i64_i32_ret_i64(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i64_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i64_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i32_ret_void(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_i64_i32_ret_void(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i64_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i64_i32_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i32, p3: i32, p4: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i64_i64_i32_i32_i32_ret_i32(idx, p0, p1, p2, p3, p4))
    }

    #[inline(never)]
    pub fn call_p_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i64_i32_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i32, p3: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i64_i64_i32_i32_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i64_i32_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i32) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i64_i64_i32_ret_i32(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i64_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i64_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i64_i32_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i32) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i64_i64_i32_ret_i64(idx, p0, p1, p2))
    }

    #[inline(never)]
    pub fn call_p_i64_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i64_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i64_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i64_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i64, p3: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i64_i64_i64_i64_ret_i32(idx, p0, p1, p2, p3))
    }

    #[inline(never)]
    pub fn call_p_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i64_i64_ret_i32(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_i64_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i64_i64_ret_i64(idx, p0, p1))
    }

    #[inline(never)]
    pub fn call_p_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_i64_ret_i32(idx, p0))
    }

    #[inline(never)]
    pub fn call_p_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, p0, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn tail_step_p_i64_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize, p0: i64) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_i64_ret_i64(idx, p0))
    }

    #[inline(never)]
    pub fn call_p_unit_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_unit_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_unit_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_unit_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_unit_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_unit_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, host)
    }

    #[inline(always)]
    pub fn tail_step_p_unit_ret_i32(&'static self, c_map: &'static [usize], local_slot: usize) -> std::result::Result<TailStep_i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i32::Call_p_unit_ret_i32(idx))
    }

    #[inline(never)]
    pub fn call_p_unit_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_unit_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_unit_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_unit_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_unit_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_unit_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, host)
    }

    #[inline(always)]
    pub fn tail_step_p_unit_ret_i64(&'static self, c_map: &'static [usize], local_slot: usize) -> std::result::Result<TailStep_i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_i64::Call_p_unit_ret_i64(idx))
    }

    #[inline(never)]
    pub fn call_p_unit_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_unit_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_direct_p_unit_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_unit_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        vm.enter_call()?;
        let res = (bound.func)(vm, self, bound.globals, bound.callees, host);
        vm.exit_call();
        res
    }

    #[inline(never)]
    pub fn call_unentered_direct_p_unit_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_unit_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, host)
    }

    #[inline(always)]
    pub fn tail_step_p_unit_ret_void(&'static self, c_map: &'static [usize], local_slot: usize) -> std::result::Result<TailStep_void, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        Ok(TailStep_void::Call_p_unit_ret_void(idx))
    }

}
