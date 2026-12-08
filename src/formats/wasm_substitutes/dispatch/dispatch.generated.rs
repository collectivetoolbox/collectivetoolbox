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

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, i32, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_i64_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_i64_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_i64_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_i64_i64_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_i64_ret_void {
    pub func: Callee_p_i32_i32_i32_i64_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_i32_i64_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i32_i64_i64_i64_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i32_i64_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_i64_ret_void {
    pub func: Callee_p_i32_i32_i64_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_ret_i64 {
    pub func: Callee_p_i32_i32_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i32_ret_void {
    pub func: Callee_p_i32_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i32_i32_i32_i32_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i32_i32_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i32_i64_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i32_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i32_ret_void {
    pub func: Callee_p_i32_i64_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i32_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i32_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i32_i32_i64_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i32_ret_i64 {
    pub func: Callee_p_i32_i64_i64_i32_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i32, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i64_i32_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_i64_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_i64_i32_ret_i32 {
    pub func: Callee_p_i32_i64_i64_i64_i64_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_i64_ret_i64 {
    pub func: Callee_p_i32_i64_i64_i64_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_ret_i32 {
    pub func: Callee_p_i32_i64_i64_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_ret_i64 {
    pub func: Callee_p_i32_i64_i64_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_i64_ret_void {
    pub func: Callee_p_i32_i64_i64_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_ret_i32 {
    pub func: Callee_p_i32_i64_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_ret_i64 {
    pub func: Callee_p_i32_i64_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_i64_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_i64_ret_void {
    pub func: Callee_p_i32_i64_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_ret_i32 {
    pub func: Callee_p_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_ret_i64 {
    pub func: Callee_p_i32_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i32_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i32, &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i32_ret_void {
    pub func: Callee_p_i32_ret_void,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i32_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i32_ret_i64 {
    pub func: Callee_p_i64_i32_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i64_i32_i32_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, i32, i32, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i64_i32_i32_ret_i32 {
    pub func: Callee_p_i64_i64_i32_i32_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i64_ret_i32 {
    pub func: Callee_p_i64_i64_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_i64_ret_i64 {
    pub func: Callee_p_i64_i64_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_ret_i32 {
    pub func: Callee_p_i64_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_i64_ret_i64 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], i64, &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_i64_ret_i64 {
    pub func: Callee_p_i64_ret_i64,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_unit_ret_i32 = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_unit_ret_i32 {
    pub func: Callee_p_unit_ret_i32,
    pub globals: &'static [usize],
    pub callees: &'static [usize],
}

pub type Callee_p_unit_ret_void = fn(&mut SubstituteVm, &'static ModuleDispatch, &'static [usize], &'static [usize], &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap>;

#[derive(Clone, Copy)]
pub struct Bound_p_unit_ret_void {
    pub func: Callee_p_unit_ret_void,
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
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_i64_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_i64_ret_void],
    pub sig_p_i32_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i32_i64_ret_i32: &'static [Bound_p_i32_i32_i32_i32_i64_ret_i32],
    pub sig_p_i32_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i32_i64_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i64_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i64_i32_ret_i32],
    pub sig_p_i32_i32_i32_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i32_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i32_i64_ret_void: &'static [Bound_p_i32_i32_i32_i64_ret_void],
    pub sig_p_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i32_ret_i32],
    pub sig_p_i32_i32_i32_ret_void: &'static [Bound_p_i32_i32_i32_ret_void],
    pub sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_i32_ret_i32],
    pub sig_p_i32_i32_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i32_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i32_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i32_i64_i64_i64_i32_ret_i32],
    pub sig_p_i32_i32_i64_ret_i32: &'static [Bound_p_i32_i32_i64_ret_i32],
    pub sig_p_i32_i32_i64_ret_void: &'static [Bound_p_i32_i32_i64_ret_void],
    pub sig_p_i32_i32_ret_i32: &'static [Bound_p_i32_i32_ret_i32],
    pub sig_p_i32_i32_ret_i64: &'static [Bound_p_i32_i32_ret_i64],
    pub sig_p_i32_i32_ret_void: &'static [Bound_p_i32_i32_ret_void],
    pub sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64: &'static [Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64],
    pub sig_p_i32_i64_i32_i32_i32_i32_ret_i64: &'static [Bound_p_i32_i64_i32_i32_i32_i32_ret_i64],
    pub sig_p_i32_i64_i32_i32_ret_i32: &'static [Bound_p_i32_i64_i32_i32_ret_i32],
    pub sig_p_i32_i64_i32_i32_ret_i64: &'static [Bound_p_i32_i64_i32_i32_ret_i64],
    pub sig_p_i32_i64_i32_i64_ret_i32: &'static [Bound_p_i32_i64_i32_i64_ret_i32],
    pub sig_p_i32_i64_i32_ret_i32: &'static [Bound_p_i32_i64_i32_ret_i32],
    pub sig_p_i32_i64_i32_ret_i64: &'static [Bound_p_i32_i64_i32_ret_i64],
    pub sig_p_i32_i64_i32_ret_void: &'static [Bound_p_i32_i64_i32_ret_void],
    pub sig_p_i32_i64_i64_i32_i32_i64_ret_i32: &'static [Bound_p_i32_i64_i64_i32_i32_i64_ret_i32],
    pub sig_p_i32_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i64_i64_i32_ret_i32],
    pub sig_p_i32_i64_i64_i32_ret_i64: &'static [Bound_p_i32_i64_i64_i32_ret_i64],
    pub sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32: &'static [Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32],
    pub sig_p_i32_i64_i64_i64_i64_i32_ret_i32: &'static [Bound_p_i32_i64_i64_i64_i64_i32_ret_i32],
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
    pub sig_p_i64_i32_ret_i64: &'static [Bound_p_i64_i32_ret_i64],
    pub sig_p_i64_i64_i32_i32_ret_i32: &'static [Bound_p_i64_i64_i32_i32_ret_i32],
    pub sig_p_i64_i64_ret_i32: &'static [Bound_p_i64_i64_ret_i32],
    pub sig_p_i64_i64_ret_i64: &'static [Bound_p_i64_i64_ret_i64],
    pub sig_p_i64_ret_i32: &'static [Bound_p_i64_ret_i32],
    pub sig_p_i64_ret_i64: &'static [Bound_p_i64_ret_i64],
    pub sig_p_unit_ret_i32: &'static [Bound_p_unit_ret_i32],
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
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_i64_ret_void: &[],
        sig_p_i32_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i32_i64_ret_i32: &[],
        sig_p_i32_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i32_i64_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i32_i64_ret_void: &[],
        sig_p_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i32_ret_void: &[],
        sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i32_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i32_i64_ret_i32: &[],
        sig_p_i32_i32_i64_ret_void: &[],
        sig_p_i32_i32_ret_i32: &[],
        sig_p_i32_i32_ret_i64: &[],
        sig_p_i32_i32_ret_void: &[],
        sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64: &[],
        sig_p_i32_i64_i32_i32_i32_i32_ret_i64: &[],
        sig_p_i32_i64_i32_i32_ret_i32: &[],
        sig_p_i32_i64_i32_i32_ret_i64: &[],
        sig_p_i32_i64_i32_i64_ret_i32: &[],
        sig_p_i32_i64_i32_ret_i32: &[],
        sig_p_i32_i64_i32_ret_i64: &[],
        sig_p_i32_i64_i32_ret_void: &[],
        sig_p_i32_i64_i64_i32_i32_i64_ret_i32: &[],
        sig_p_i32_i64_i64_i32_ret_i32: &[],
        sig_p_i32_i64_i64_i32_ret_i64: &[],
        sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32: &[],
        sig_p_i32_i64_i64_i64_i64_i32_ret_i32: &[],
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
        sig_p_i64_i32_ret_i64: &[],
        sig_p_i64_i64_i32_i32_ret_i32: &[],
        sig_p_i64_i64_ret_i32: &[],
        sig_p_i64_i64_ret_i64: &[],
        sig_p_i64_ret_i32: &[],
        sig_p_i64_ret_i64: &[],
        sig_p_unit_ret_i32: &[],
        sig_p_unit_ret_void: &[],
    };

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_i64_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_i64_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, p7, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i32_i32_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i32_i32_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i32_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i64_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i32_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i64_i32_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i64_i64_i32_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, p6, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_i64_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i64_i64_i64_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_i64_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, p4, p5, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_i64_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_i64_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_p_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_i64_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_i64_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_i64_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_p_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn call_p_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn call_p_i32_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i32_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i32_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_i32_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn call_p_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i32_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i64_i32_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_i32_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_p_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i64_i32_i32_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i64_i64_i32_i32_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_i32_i32_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, p2, p3, host)
    }

    #[inline(always)]
    pub fn call_p_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i64_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_p_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i64_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, p1, host)
    }

    #[inline(always)]
    pub fn call_p_i64_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i64_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_i64_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn call_p_i64_ret_i64(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_i64_ret_i64.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn call_direct_p_i64_ret_i64(&'static self, vm: &mut SubstituteVm, bound_idx: usize, p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let bound = self.sig_p_i64_ret_i64.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, p0, host)
    }

    #[inline(always)]
    pub fn call_p_unit_ret_i32(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_unit_ret_i32.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, host)
    }

    #[inline(always)]
    pub fn call_direct_p_unit_ret_i32(&'static self, vm: &mut SubstituteVm, bound_idx: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let bound = self.sig_p_unit_ret_i32.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, host)
    }

    #[inline(always)]
    pub fn call_p_unit_ret_void(&'static self, vm: &mut SubstituteVm, c_map: &'static [usize], local_slot: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let idx = *c_map.get(local_slot).ok_or(WasmTrap::Unreachable)?;
        let bound = self.sig_p_unit_ret_void.get(idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, host)
    }

    #[inline(always)]
    pub fn call_direct_p_unit_ret_void(&'static self, vm: &mut SubstituteVm, bound_idx: usize, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let bound = self.sig_p_unit_ret_void.get(bound_idx).ok_or(WasmTrap::Unreachable)?;
        (bound.func)(vm, self, bound.globals, bound.callees, host)
    }

}
