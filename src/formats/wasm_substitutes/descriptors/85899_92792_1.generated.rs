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

//! Generated native Rust WebAssembly substitute descriptors `85899_92792_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize];
const FN_0_CALLEES: &[usize] = &[140usize];
const FN_1_CALLEES: &[usize] = &[0usize, 140usize];
const FN_2_CALLEES: &[usize] = &[0usize, 140usize];
const FN_3_CALLEES: &[usize] = &[0usize, 4usize, 140usize];
const FN_4_CALLEES: &[usize] = &[0usize, 5usize, 140usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 4usize, 140usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 8usize, 140usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 9usize, 140usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 0usize, 140usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 140usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 140usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 139usize, 6usize, 140usize];
const FN_12_CALLEES: &[usize] = &[0usize, 140usize];
const FN_13_CALLEES: &[usize] = &[0usize, 140usize];
const FN_14_CALLEES: &[usize] = &[0usize, 7usize, 8usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize, 141usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize, 141usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize, 8usize, 140usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize, 8usize, 140usize];
const FN_20_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 3usize, 4usize, 1usize, 5usize, 140usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 6usize, 0usize, 140usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 7usize, 1usize, 5usize, 0usize, 9usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 140usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 140usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 140usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 140usize];
const FN_29_CALLEES: &[usize] = &[0usize, 2usize, 140usize];
const FN_30_CALLEES: &[usize] = &[0usize, 5usize, 140usize];
const FN_31_CALLEES: &[usize] = &[0usize, 7usize, 140usize];
const FN_32_CALLEES: &[usize] = &[0usize, 2usize, 140usize];
const FN_33_CALLEES: &[usize] = &[0usize, 141usize, 142usize, 1usize, 143usize, 0usize, 5usize, 140usize];
const FN_34_CALLEES: &[usize] = &[0usize, 141usize, 142usize, 0usize, 143usize, 1usize, 5usize, 140usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 144usize, 140usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 144usize, 140usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 145usize, 141usize, 19usize, 143usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 145usize, 141usize, 20usize, 143usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 7usize, 11usize, 146usize];
const FN_40_CALLEES: &[usize] = &[0usize, 7usize, 12usize, 146usize];
const FN_41_CALLEES: &[usize] = &[0usize, 13usize, 146usize];
const FN_42_CALLEES: &[usize] = &[0usize, 142usize, 0usize, 2usize, 143usize];
const FN_43_CALLEES: &[usize] = &[0usize, 142usize, 1usize, 5usize, 140usize, 143usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 140usize, 140usize, 2usize, 4usize, 8usize, 9usize, 139usize, 142usize, 2usize, 7usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 147usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 140usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 140usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize, 141usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize, 141usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize, 141usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize, 141usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize, 141usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize, 141usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize, 141usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize, 141usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize, 141usize];
const FN_56_CALLEES: &[usize] = &[0usize, 140usize];
const FN_57_CALLEES: &[usize] = &[0usize, 140usize];
const FN_58_CALLEES: &[usize] = &[0usize, 0usize];
const FN_59_CALLEES: &[usize] = &[0usize, 3usize, 10usize];
const FN_60_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 140usize];
const FN_61_CALLEES: &[usize] = &[0usize, 7usize, 2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 140usize];
const FN_63_CALLEES: &[usize] = &[0usize, 4usize, 140usize];
const FN_64_CALLEES: &[usize] = &[0usize, 5usize, 140usize];
const FN_65_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_65_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 12usize, 140usize];
const FN_66_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 14usize, 140usize, 13usize];
const FN_67_GLOBALS: &[usize] = &[1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 3usize, 10usize, 4usize, 140usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 20usize, 141usize, 140usize, 6usize, 11usize, 14usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 4usize, 140usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 8usize, 140usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 9usize, 140usize];
const FN_72_CALLEES: &[usize] = &[0usize, 148usize];
const FN_73_CALLEES: &[usize] = &[0usize, 148usize];
const FN_74_CALLEES: &[usize] = &[0usize, 3usize, 12usize, 10usize, 8usize];
const FN_75_CALLEES: &[usize] = &[0usize, 40usize, 141usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize, 141usize];
const FN_78_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_81_GLOBALS: &[usize] = &[15usize];
const FN_81_CALLEES: &[usize] = &[0usize, 45usize];
const FN_82_GLOBALS: &[usize] = &[8usize];
const FN_82_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_83_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_83_CALLEES: &[usize] = &[0usize, 148usize, 140usize, 25usize];
const FN_84_CALLEES: &[usize] = &[0usize, 44usize, 3usize, 10usize, 11usize, 6usize];
const FN_85_CALLEES: &[usize] = &[0usize, 45usize, 3usize, 10usize, 11usize, 6usize];
const FN_86_GLOBALS: &[usize] = &[15usize];
const FN_86_CALLEES: &[usize] = &[0usize, 148usize, 26usize, 11usize, 141usize, 8usize, 14usize, 149usize, 0usize, 3usize];
const FN_87_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_87_CALLEES: &[usize] = &[0usize, 148usize, 141usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_88_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 140usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 140usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 140usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 148usize, 140usize, 26usize, 26usize, 12usize, 14usize, 149usize, 25usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_92_CALLEES: &[usize] = &[0usize, 148usize, 140usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_CALLEES: &[usize] = &[0usize, 55usize, 141usize, 14usize, 140usize, 44usize, 45usize];
const FN_94_CALLEES: &[usize] = &[0usize, 2usize, 140usize];
const FN_95_CALLEES: &[usize] = &[0usize, 5usize, 140usize];
const FN_96_CALLEES: &[usize] = &[0usize, 7usize, 140usize];
const FN_97_CALLEES: &[usize] = &[0usize, 2usize, 140usize];
const FN_98_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_98_CALLEES: &[usize] = &[0usize, 144usize, 140usize, 13usize, 19usize, 12usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 144usize, 140usize, 141usize, 3usize, 142usize, 0usize, 143usize, 1usize, 5usize, 2usize, 4usize];
const FN_100_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_103_GLOBALS: &[usize] = &[18usize];
const FN_103_CALLEES: &[usize] = &[0usize, 148usize];
const FN_104_CALLEES: &[usize] = &[0usize, 27usize, 141usize];
const FN_105_CALLEES: &[usize] = &[0usize, 51usize, 141usize];
const FN_106_CALLEES: &[usize] = &[0usize, 52usize, 141usize];
const FN_107_CALLEES: &[usize] = &[0usize, 53usize, 141usize];
const FN_108_CALLEES: &[usize] = &[0usize, 54usize, 141usize];
const FN_109_CALLEES: &[usize] = &[0usize, 50usize, 141usize, 55usize];
const FN_110_CALLEES: &[usize] = &[0usize, 55usize, 141usize];
const FN_111_CALLEES: &[usize] = &[0usize, 56usize, 141usize];
const FN_112_CALLEES: &[usize] = &[0usize, 60usize, 141usize];
const FN_113_CALLEES: &[usize] = &[0usize, 61usize, 141usize];
const FN_114_CALLEES: &[usize] = &[0usize, 8usize, 13usize, 12usize, 19usize, 141usize, 4usize, 6usize];
const FN_115_GLOBALS: &[usize] = &[20usize];
const FN_115_CALLEES: &[usize] = &[0usize, 34usize, 8usize, 4usize, 140usize];
const FN_116_CALLEES: &[usize] = &[0usize, 8usize, 4usize];
const FN_117_GLOBALS: &[usize] = &[20usize];
const FN_117_CALLEES: &[usize] = &[0usize, 4usize, 2usize, 8usize, 0usize, 141usize, 140usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 141usize, 140usize];
const FN_119_CALLEES: &[usize] = &[0usize, 143usize, 36usize];
const FN_120_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 0usize, 140usize, 71usize];
const FN_121_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 10usize, 4usize, 1usize, 4usize, 71usize, 1usize];
const FN_123_CALLEES: &[usize] = &[0usize, 7usize, 5usize];
const FN_124_GLOBALS: &[usize] = &[8usize];
const FN_124_CALLEES: &[usize] = &[0usize, 8usize, 13usize, 140usize, 19usize, 4usize, 1usize, 5usize, 0usize];
const FN_125_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 140usize, 41usize];
const FN_126_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_126_CALLEES: &[usize] = &[0usize, 41usize, 141usize, 140usize, 0usize, 140usize, 18usize, 27usize];
const FN_127_GLOBALS: &[usize] = &[1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 42usize, 141usize, 140usize, 2usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 141usize, 140usize, 3usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 141usize, 140usize, 4usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 43usize, 141usize, 140usize, 20usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 141usize, 140usize, 21usize];
const FN_132_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 4usize, 15usize, 5usize, 9usize, 8usize, 20usize, 4usize, 1usize, 2usize, 8usize, 0usize, 0usize, 7usize, 1usize, 144usize, 71usize];
const FN_133_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 13usize, 12usize, 19usize, 142usize, 150usize];
const FN_134_CALLEES: &[usize] = &[0usize, 149usize, 73usize, 145usize];
const FN_135_CALLEES: &[usize] = &[0usize, 151usize];
const FN_136_CALLEES: &[usize] = &[0usize, 151usize];
const FN_137_CALLEES: &[usize] = &[0usize, 74usize, 154usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize, 155usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize, 156usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize, 139usize];
const FN_141_GLOBALS: &[usize] = &[20usize];
const FN_141_CALLEES: &[usize] = &[0usize, 35usize, 141usize, 140usize];
const FN_142_CALLEES: &[usize] = &[0usize, 140usize];
const FN_143_CALLEES: &[usize] = &[0usize, 8usize, 13usize, 4usize, 15usize, 8usize, 19usize, 4usize, 2usize, 8usize, 1usize, 0usize, 7usize, 144usize];
const FN_144_CALLEES: &[usize] = &[0usize, 8usize, 15usize, 8usize, 19usize, 4usize, 4usize, 9usize, 12usize, 8usize, 1usize, 144usize, 34usize];
const FN_145_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 140usize, 4usize, 21usize, 8usize, 19usize, 4usize, 20usize, 3usize, 2usize, 8usize, 0usize, 0usize, 144usize, 34usize];
const FN_146_GLOBALS: &[usize] = &[20usize];
const FN_146_CALLEES: &[usize] = &[0usize, 152usize, 81usize, 71usize, 73usize, 157usize, 156usize, 82usize];
const FN_147_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_148_CALLEES: &[usize] = &[0usize, 149usize, 83usize, 71usize];
const FN_149_CALLEES: &[usize] = &[0usize, 8usize, 20usize, 158usize, 13usize, 12usize, 19usize, 150usize, 142usize];
const FN_150_CALLEES: &[usize] = &[0usize, 73usize, 154usize, 140usize, 157usize, 8usize, 4usize, 19usize, 4usize, 21usize, 13usize, 12usize, 1usize, 5usize, 8usize, 8usize, 0usize, 9usize, 144usize, 34usize, 4usize, 146usize, 143usize, 3usize, 0usize, 2usize, 159usize, 145usize, 5usize, 20usize, 160usize, 161usize, 87usize, 8usize, 9usize];
const FN_151_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_151_CALLEES: &[usize] = &[0usize, 35usize, 140usize, 88usize, 149usize, 71usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 140usize, 88usize, 71usize];
const FN_153_CALLEES: &[usize] = &[0usize, 90usize, 141usize, 50usize, 84usize, 140usize];
const FN_154_CALLEES: &[usize] = &[0usize, 8usize, 13usize, 88usize, 71usize];
const FN_155_CALLEES: &[usize] = &[0usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize, 35usize, 141usize];
const FN_160_CALLEES: &[usize] = &[0usize, 89usize, 141usize];
const FN_161_CALLEES: &[usize] = &[0usize, 90usize, 141usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize, 141usize];
const FN_163_CALLEES: &[usize] = &[0usize, 91usize, 141usize];
const FN_164_CALLEES: &[usize] = &[0usize, 140usize];
const FN_165_CALLEES: &[usize] = &[0usize, 140usize];
const FN_166_CALLEES: &[usize] = &[0usize, 0usize];
const FN_167_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 140usize];
const FN_168_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 140usize];
const FN_169_CALLEES: &[usize] = &[0usize, 4usize, 140usize];
const FN_170_CALLEES: &[usize] = &[0usize, 54usize];
const FN_171_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_172_GLOBALS: &[usize] = &[23usize];
const FN_172_CALLEES: &[usize] = &[0usize, 58usize, 12usize, 8usize];
const FN_173_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_174_GLOBALS: &[usize] = &[23usize];
const FN_174_CALLEES: &[usize] = &[0usize, 60usize, 12usize, 8usize];
const FN_175_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 53usize, 9usize, 143usize, 162usize, 146usize, 163usize, 4usize, 4usize];
const FN_176_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 9usize, 2usize, 164usize, 0usize, 165usize, 142usize, 143usize, 2usize, 146usize, 53usize, 9usize, 162usize, 163usize, 20usize, 147usize, 166usize];
const FN_177_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 0usize, 144usize];
const FN_178_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 7usize, 0usize, 144usize];
const FN_179_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 3usize, 140usize, 22usize, 167usize, 5usize, 4usize, 168usize, 169usize, 170usize, 171usize, 143usize, 4usize, 13usize, 0usize, 8usize, 19usize, 17usize, 141usize, 164usize, 146usize, 2usize, 52usize, 1usize, 5usize];
const FN_180_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 16usize, 8usize, 0usize, 141usize, 140usize, 3usize, 144usize];
const FN_181_CALLEES: &[usize] = &[0usize, 59usize, 141usize, 54usize, 140usize];
const FN_182_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 140usize];
const FN_183_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 16usize, 54usize, 3usize, 8usize, 22usize, 143usize, 56usize, 59usize, 141usize, 4usize, 60usize, 144usize];
const FN_184_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 16usize, 54usize, 3usize, 59usize, 141usize, 144usize];
const FN_185_GLOBALS: &[usize] = &[8usize];
const FN_185_CALLEES: &[usize] = &[0usize, 140usize, 54usize, 55usize, 140usize, 16usize, 3usize, 15usize, 2usize, 8usize, 146usize, 1usize, 20usize, 9usize, 13usize, 12usize, 20usize, 144usize];
const FN_186_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 8usize, 3usize, 16usize, 54usize, 3usize, 6usize, 4usize, 5usize, 22usize, 171usize, 143usize, 146usize, 169usize, 166usize, 165usize, 12usize, 4usize, 144usize];
const FN_189_CALLEES: &[usize] = &[0usize, 59usize, 141usize];
const FN_190_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 23usize, 59usize, 141usize, 4usize, 8usize];
const FN_191_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 23usize, 68usize, 0usize];
const FN_192_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 3usize, 140usize, 23usize, 59usize, 141usize, 4usize];
const FN_193_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 23usize, 59usize, 158usize, 140usize, 7usize, 4usize, 8usize, 141usize, 144usize, 7usize, 13usize, 9usize, 2usize];
const FN_194_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 13usize, 3usize, 140usize, 23usize, 59usize, 158usize, 16usize, 8usize, 141usize, 144usize, 9usize, 3usize];
const FN_195_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 13usize, 140usize, 23usize, 59usize, 158usize, 60usize, 141usize, 61usize, 141usize, 7usize, 8usize, 9usize, 4usize, 144usize, 142usize, 150usize, 143usize, 147usize, 2usize];
const FN_196_GLOBALS: &[usize] = &[8usize];
const FN_196_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 141usize, 140usize, 19usize, 5usize, 0usize, 17usize];
const FN_197_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 23usize, 59usize, 158usize, 140usize, 4usize, 5usize, 141usize, 69usize, 7usize, 7usize, 8usize, 141usize, 9usize, 4usize, 144usize, 13usize, 142usize, 150usize, 143usize, 147usize, 166usize, 171usize, 165usize, 2usize, 169usize];
const FN_198_CALLEES: &[usize] = &[0usize, 53usize];
const FN_199_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 23usize, 140usize, 3usize];
const FN_200_CALLEES: &[usize] = &[0usize, 5usize, 8usize, 7usize, 140usize];
const FN_201_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 140usize, 16usize, 8usize, 23usize, 3usize, 4usize, 144usize, 5usize, 12usize, 7usize, 141usize, 172usize];
const FN_202_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 140usize, 12usize, 3usize, 4usize, 16usize, 8usize, 13usize, 4usize, 23usize, 144usize];
const FN_203_CALLEES: &[usize] = &[0usize, 52usize];
const FN_204_CALLEES: &[usize] = &[0usize, 59usize, 141usize, 144usize, 162usize];
const FN_205_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 8usize, 23usize, 59usize, 158usize, 4usize, 72usize, 12usize, 13usize, 141usize, 0usize, 3usize, 0usize, 140usize];
const FN_206_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 23usize, 59usize, 141usize, 4usize, 0usize, 8usize];
const FN_207_GLOBALS: &[usize] = &[5usize];
const FN_207_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 8usize, 23usize, 59usize, 141usize, 4usize, 9usize, 140usize, 3usize, 144usize];
const FN_208_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 59usize, 141usize, 54usize, 3usize, 144usize];
const FN_209_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 8usize, 23usize, 59usize, 141usize, 4usize, 7usize, 3usize, 8usize, 140usize, 144usize];
const FN_210_CALLEES: &[usize] = &[0usize, 8usize, 23usize, 8usize, 4usize, 16usize, 4usize, 144usize];
const FN_211_CALLEES: &[usize] = &[0usize, 75usize, 8usize, 4usize, 16usize, 5usize, 12usize, 8usize, 1usize, 3usize, 144usize, 141usize, 4usize, 7usize, 174usize, 140usize];
const FN_212_CALLEES: &[usize] = &[0usize, 104usize];
const FN_213_CALLEES: &[usize] = &[0usize, 73usize, 141usize];
const FN_214_GLOBALS: &[usize] = &[5usize];
const FN_214_CALLEES: &[usize] = &[0usize, 63usize, 148usize, 64usize, 140usize];
const FN_215_CALLEES: &[usize] = &[0usize, 70usize, 140usize, 3usize, 3usize, 14usize];
const FN_216_CALLEES: &[usize] = &[0usize, 70usize, 140usize, 3usize];
const FN_217_CALLEES: &[usize] = &[0usize, 78usize, 141usize, 140usize];
const FN_218_CALLEES: &[usize] = &[0usize, 78usize, 141usize, 140usize];
const FN_219_CALLEES: &[usize] = &[0usize, 78usize, 141usize, 140usize];
const FN_220_CALLEES: &[usize] = &[0usize, 78usize, 141usize, 140usize];
const FN_221_CALLEES: &[usize] = &[0usize, 42usize, 71usize, 140usize];
const FN_222_CALLEES: &[usize] = &[0usize, 150usize, 140usize, 0usize, 71usize];
const FN_223_CALLEES: &[usize] = &[0usize, 150usize, 140usize, 0usize, 13usize, 141usize, 71usize];
const FN_224_CALLEES: &[usize] = &[0usize, 140usize, 0usize, 13usize, 71usize];
const FN_225_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 140usize, 8usize, 7usize, 141usize, 70usize, 2usize, 4usize, 0usize, 14usize, 15usize, 13usize];
const FN_226_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 140usize, 8usize, 7usize, 141usize, 70usize, 5usize, 3usize, 0usize, 14usize, 3usize, 4usize, 3usize, 5usize, 8usize, 175usize, 144usize];
const FN_227_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 13usize, 9usize, 1usize, 140usize, 8usize, 23usize, 71usize, 3usize, 144usize];
const FN_228_CALLEES: &[usize] = &[0usize, 140usize, 140usize, 71usize, 16usize, 4usize, 28usize, 13usize, 3usize, 27usize, 144usize, 88usize];
const FN_229_CALLEES: &[usize] = &[0usize, 141usize, 140usize, 71usize, 16usize, 150usize, 145usize, 142usize, 175usize, 144usize, 0usize, 3usize, 163usize, 144usize, 88usize];
const FN_230_CALLEES: &[usize] = &[0usize, 7usize, 141usize, 140usize, 70usize, 140usize, 9usize, 141usize, 4usize, 3usize];
const FN_231_CALLEES: &[usize] = &[0usize, 73usize, 141usize, 140usize, 91usize];
const FN_232_CALLEES: &[usize] = &[0usize, 140usize, 0usize, 89usize, 176usize, 74usize];
const FN_233_CALLEES: &[usize] = &[0usize, 7usize, 141usize, 140usize, 70usize, 140usize, 9usize, 141usize, 4usize, 13usize, 71usize, 10usize, 150usize, 0usize];
const FN_234_CALLEES: &[usize] = &[0usize, 73usize, 141usize, 140usize, 94usize];
const FN_235_CALLEES: &[usize] = &[0usize, 78usize, 141usize, 140usize, 90usize, 176usize, 0usize, 89usize, 74usize];
const FN_236_CALLEES: &[usize] = &[0usize, 140usize];
const FN_237_CALLEES: &[usize] = &[0usize];
const FN_238_CALLEES: &[usize] = &[0usize];
const FN_239_CALLEES: &[usize] = &[0usize, 63usize];
const FN_240_CALLEES: &[usize] = &[0usize, 64usize, 140usize];
const FN_241_CALLEES: &[usize] = &[0usize, 144usize, 162usize, 141usize];
const FN_242_CALLEES: &[usize] = &[0usize, 144usize, 162usize, 141usize];
const FN_243_CALLEES: &[usize] = &[0usize, 141usize, 144usize, 162usize];
const FN_244_CALLEES: &[usize] = &[0usize, 141usize];
const FN_245_CALLEES: &[usize] = &[0usize, 177usize, 178usize, 179usize, 168usize];
const FN_246_CALLEES: &[usize] = &[0usize, 144usize, 162usize, 141usize];
const FN_247_CALLEES: &[usize] = &[0usize, 141usize, 141usize];
const FN_248_CALLEES: &[usize] = &[0usize, 99usize, 132usize, 141usize, 98usize];
const FN_249_GLOBALS: &[usize] = &[26usize];
const FN_249_CALLEES: &[usize] = &[0usize, 140usize, 16usize, 8usize, 3usize, 0usize, 144usize];
const FN_250_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 23usize, 140usize];
const FN_251_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 22usize, 140usize];
const FN_252_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 143usize, 85usize, 3usize, 144usize];
const FN_253_CALLEES: &[usize] = &[0usize, 107usize, 8usize, 0usize, 16usize, 140usize, 3usize, 173usize, 144usize];
const FN_254_CALLEES: &[usize] = &[0usize, 140usize, 108usize];
const FN_255_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 140usize, 0usize, 173usize];
const FN_256_CALLEES: &[usize] = &[0usize, 8usize, 7usize, 8usize, 140usize, 0usize, 173usize, 0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 8usize, 7usize, 8usize, 1usize, 170usize, 0usize];
const FN_258_CALLEES: &[usize] = &[0usize, 140usize];
const FN_259_CALLEES: &[usize] = &[0usize, 112usize, 8usize, 0usize, 16usize, 4usize, 3usize, 144usize];
const FN_260_CALLEES: &[usize] = &[0usize, 111usize];
const FN_261_GLOBALS: &[usize] = &[27usize, 28usize];
const FN_261_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_262_GLOBALS: &[usize] = &[25usize];
const FN_262_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 141usize, 0usize, 13usize, 141usize];
const FN_263_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 5usize, 7usize, 140usize];
const FN_264_CALLEES: &[usize] = &[0usize, 8usize, 7usize, 70usize, 140usize, 4usize, 4usize, 2usize, 144usize, 8usize, 1usize, 168usize, 0usize, 13usize, 1usize, 5usize, 8usize, 9usize, 111usize, 4usize, 7usize, 107usize, 141usize];
const FN_265_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 140usize, 108usize, 0usize, 173usize, 0usize, 8usize, 4usize, 141usize, 16usize, 3usize, 144usize];
const FN_266_GLOBALS: &[usize] = &[25usize];
const FN_266_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 158usize, 141usize, 0usize, 13usize, 4usize];
const FN_267_GLOBALS: &[usize] = &[24usize, 30usize];
const FN_267_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 59usize, 158usize, 61usize, 70usize, 5usize];
const FN_268_GLOBALS: &[usize] = &[25usize];
const FN_268_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 158usize, 141usize, 0usize, 4usize];
const FN_269_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 140usize, 0usize, 173usize, 0usize, 108usize, 70usize, 111usize, 141usize];
const FN_270_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 16usize, 4usize, 140usize, 173usize, 3usize, 144usize];
const FN_271_CALLEES: &[usize] = &[0usize, 140usize, 0usize, 173usize, 0usize, 8usize, 9usize];
const FN_272_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 8usize, 23usize, 140usize, 4usize, 110usize];
const FN_273_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 8usize, 23usize, 140usize, 0usize, 16usize, 4usize, 3usize, 144usize, 9usize, 1usize];
const FN_274_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 140usize, 98usize, 77usize, 141usize, 108usize, 99usize, 110usize, 0usize];
const FN_275_CALLEES: &[usize] = &[0usize, 98usize, 77usize, 141usize, 140usize, 108usize, 99usize, 110usize];
const FN_276_CALLEES: &[usize] = &[0usize, 140usize, 115usize, 141usize, 8usize, 4usize, 0usize, 173usize, 7usize, 108usize, 70usize];
const FN_277_CALLEES: &[usize] = &[0usize, 16usize, 140usize, 3usize, 71usize, 173usize, 144usize, 115usize, 141usize, 8usize, 4usize, 0usize, 4usize, 7usize, 108usize];
const FN_278_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_278_CALLEES: &[usize] = &[0usize, 137usize, 141usize, 140usize, 8usize, 9usize, 0usize, 16usize, 8usize, 0usize, 59usize, 141usize, 3usize, 136usize, 70usize, 112usize, 117usize, 168usize, 115usize, 4usize, 158usize, 105usize, 114usize, 144usize];
const FN_279_CALLEES: &[usize] = &[0usize, 117usize, 170usize, 140usize, 2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 140usize, 0usize, 16usize, 3usize, 4usize, 144usize, 115usize, 141usize, 8usize, 0usize, 173usize, 1usize, 108usize, 70usize];
const FN_281_CALLEES: &[usize] = &[0usize, 16usize, 140usize, 3usize, 1usize, 4usize, 144usize, 115usize, 141usize, 8usize, 8usize, 0usize, 173usize, 1usize, 108usize, 0usize, 9usize, 70usize, 13usize];
const FN_282_CALLEES: &[usize] = &[0usize, 140usize, 71usize, 0usize, 141usize, 8usize, 13usize];
const FN_283_CALLEES: &[usize] = &[0usize, 0usize, 141usize, 140usize, 8usize, 13usize];
const FN_284_CALLEES: &[usize] = &[0usize, 140usize, 0usize, 141usize, 8usize, 16usize, 71usize, 3usize, 144usize];
const FN_285_CALLEES: &[usize] = &[0usize, 111usize, 117usize, 168usize, 140usize, 8usize, 4usize, 0usize, 173usize, 71usize, 0usize, 0usize, 141usize, 13usize];
const FN_286_CALLEES: &[usize] = &[0usize, 173usize, 140usize, 70usize, 16usize, 3usize, 9usize, 8usize, 24usize, 0usize, 71usize, 0usize, 141usize, 140usize, 3usize, 120usize, 111usize, 118usize, 168usize, 8usize, 4usize, 0usize, 119usize];
const FN_287_CALLEES: &[usize] = &[0usize, 16usize, 70usize, 3usize, 9usize, 8usize, 24usize, 140usize, 0usize, 71usize, 0usize, 141usize, 140usize, 3usize, 120usize, 111usize, 118usize, 168usize, 8usize, 4usize, 0usize, 119usize, 173usize, 144usize];
const FN_288_GLOBALS: &[usize] = &[25usize];
const FN_288_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 0usize, 59usize, 141usize, 116usize];
const FN_289_GLOBALS: &[usize] = &[25usize];
const FN_289_CALLEES: &[usize] = &[0usize, 112usize, 8usize, 4usize, 0usize, 59usize, 141usize];
const FN_290_GLOBALS: &[usize] = &[24usize];
const FN_290_CALLEES: &[usize] = &[0usize, 59usize, 158usize, 144usize, 162usize];
const FN_291_CALLEES: &[usize] = &[0usize, 140usize, 3usize, 141usize, 120usize, 70usize, 111usize, 117usize, 168usize, 138usize, 2usize, 119usize];
const FN_292_CALLEES: &[usize] = &[0usize, 70usize, 112usize, 140usize, 113usize, 3usize, 141usize, 120usize, 111usize, 117usize, 168usize, 134usize, 2usize, 119usize, 118usize, 120usize, 8usize, 4usize, 0usize, 173usize];
const FN_293_CALLEES: &[usize] = &[0usize, 140usize, 6usize];
const FN_294_GLOBALS: &[usize] = &[25usize];
const FN_294_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 8usize, 0usize, 59usize, 141usize, 1usize, 5usize, 7usize, 140usize];
const FN_295_GLOBALS: &[usize] = &[25usize, 24usize, 31usize, 27usize];
const FN_295_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 8usize, 0usize, 59usize, 141usize, 3usize, 0usize, 158usize, 103usize, 141usize, 70usize, 112usize, 140usize, 108usize, 122usize, 168usize, 113usize, 14usize, 4usize, 13usize, 1usize, 61usize, 104usize, 111usize, 117usize, 170usize, 4usize, 2usize, 5usize, 2usize, 144usize];
const FN_296_CALLEES: &[usize] = &[0usize, 133usize, 141usize, 140usize, 0usize];
const FN_297_CALLEES: &[usize] = &[0usize, 70usize, 140usize, 2usize, 4usize, 0usize, 141usize, 111usize, 118usize, 168usize, 113usize, 3usize, 8usize, 13usize, 0usize, 173usize, 11usize, 141usize];
const FN_298_CALLEES: &[usize] = &[0usize, 140usize, 0usize, 141usize, 3usize, 126usize];
const FN_299_CALLEES: &[usize] = &[0usize, 140usize, 71usize, 0usize];
const FN_300_CALLEES: &[usize] = &[0usize, 8usize, 5usize, 16usize, 4usize, 8usize, 9usize, 24usize, 140usize, 13usize, 1usize, 141usize, 152usize, 2usize, 1usize, 0usize, 144usize];
const FN_301_CALLEES: &[usize] = &[0usize, 140usize, 0usize, 141usize, 16usize, 70usize, 9usize, 8usize, 24usize, 140usize, 0usize, 3usize, 71usize, 8usize, 4usize, 23usize, 111usize, 117usize, 168usize, 170usize, 7usize, 0usize, 173usize, 144usize];
const FN_302_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 140usize, 121usize, 141usize, 16usize, 17usize, 3usize, 0usize, 9usize, 8usize, 24usize, 140usize, 0usize, 70usize, 13usize, 144usize, 1usize, 124usize, 125usize, 121usize, 132usize, 168usize, 112usize, 4usize, 1usize, 23usize];
const FN_303_CALLEES: &[usize] = &[0usize, 7usize, 8usize, 8usize, 13usize, 2usize, 23usize, 140usize, 5usize, 0usize, 144usize];
const FN_304_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 8usize, 1usize, 168usize, 0usize, 13usize, 5usize, 8usize, 140usize, 3usize, 144usize];
const FN_305_CALLEES: &[usize] = &[0usize, 8usize, 2usize, 0usize, 9usize, 140usize, 0usize, 173usize, 8usize, 16usize, 141usize, 4usize, 7usize, 70usize, 4usize, 2usize, 144usize, 3usize, 4usize];
const FN_306_CALLEES: &[usize] = &[0usize, 16usize, 140usize, 3usize, 167usize, 168usize, 8usize, 8usize, 13usize, 23usize, 4usize, 71usize, 107usize, 102usize, 4usize, 0usize, 144usize];
const FN_307_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 107usize, 140usize, 102usize, 119usize, 141usize, 13usize, 8usize, 23usize, 3usize, 144usize, 3usize, 9usize, 24usize, 140usize, 0usize];
const FN_308_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 140usize, 0usize, 173usize, 0usize, 70usize];
const FN_309_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 140usize, 0usize, 173usize, 0usize, 16usize];
const FN_310_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_310_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 59usize, 158usize, 8usize, 13usize, 0usize, 141usize, 1usize, 173usize];
const FN_311_GLOBALS: &[usize] = &[25usize];
const FN_311_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 13usize, 0usize, 59usize, 141usize, 0usize, 140usize, 0usize, 1usize, 3usize, 16usize];
const FN_312_GLOBALS: &[usize] = &[25usize];
const FN_312_CALLEES: &[usize] = &[0usize, 16usize, 8usize, 0usize, 59usize, 141usize, 0usize, 13usize, 2usize, 140usize, 0usize, 158usize, 16usize, 3usize, 3usize, 4usize, 144usize];
const FN_313_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 9usize, 140usize, 0usize, 173usize, 0usize, 8usize, 17usize, 141usize, 3usize, 3usize];
const FN_314_GLOBALS: &[usize] = &[25usize];
const FN_314_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 0usize, 59usize, 141usize, 0usize, 13usize, 140usize, 0usize, 17usize, 3usize, 5usize, 3usize, 9usize, 158usize];
const FN_315_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_315_CALLEES: &[usize] = &[0usize, 16usize, 8usize, 0usize, 59usize, 141usize, 0usize, 13usize, 2usize, 140usize, 0usize, 158usize, 108usize, 16usize, 3usize, 61usize, 109usize, 144usize];
const FN_316_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 140usize, 0usize, 173usize, 17usize, 3usize, 9usize, 3usize, 8usize, 2usize, 0usize, 0usize, 16usize, 5usize, 7usize, 4usize, 144usize];
const FN_317_CALLEES: &[usize] = &[0usize, 8usize, 2usize, 9usize, 140usize, 0usize, 173usize, 0usize, 5usize, 7usize, 0usize, 8usize, 15usize, 141usize, 123usize, 16usize, 3usize, 3usize, 16usize, 1usize, 4usize, 2usize, 3usize, 144usize];
const FN_318_CALLEES: &[usize] = &[0usize, 16usize, 8usize, 8usize, 2usize, 9usize, 1usize, 141usize, 140usize, 3usize, 144usize, 4usize];
const FN_319_CALLEES: &[usize] = &[0usize, 112usize, 8usize, 4usize, 140usize, 0usize, 173usize, 1usize, 141usize, 149usize, 2usize, 8usize, 0usize, 15usize, 9usize, 0usize, 5usize, 7usize, 1usize, 125usize, 18usize, 4usize, 112usize, 113usize, 3usize, 2usize];
const FN_320_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 140usize, 0usize, 173usize, 16usize, 3usize, 5usize, 7usize, 4usize, 144usize, 13usize];
const FN_321_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 16usize, 140usize, 3usize, 3usize, 4usize, 144usize];
const FN_322_CALLEES: &[usize] = &[0usize, 8usize, 5usize, 16usize, 4usize, 8usize, 9usize, 24usize, 140usize, 13usize, 1usize, 167usize, 168usize, 2usize, 141usize, 1usize, 0usize, 144usize];
const FN_323_CALLEES: &[usize] = &[0usize, 16usize, 8usize, 13usize, 8usize, 2usize, 9usize, 140usize, 0usize, 173usize, 0usize, 5usize, 7usize, 15usize, 123usize, 111usize, 141usize, 9usize, 24usize, 110usize, 0usize, 3usize, 4usize, 144usize];
const FN_324_CALLEES: &[usize] = &[0usize, 123usize, 127usize, 141usize, 140usize, 8usize, 4usize, 16usize, 1usize, 71usize, 0usize, 70usize, 111usize, 117usize, 168usize, 170usize, 7usize, 0usize, 173usize, 5usize, 0usize, 133usize, 134usize, 3usize, 144usize, 128usize, 13usize, 135usize, 4usize, 128usize];
const FN_325_CALLEES: &[usize] = &[0usize, 140usize, 3usize, 141usize, 71usize, 0usize, 70usize, 111usize, 118usize, 168usize, 15usize, 8usize, 4usize];
const FN_326_CALLEES: &[usize] = &[0usize, 140usize, 140usize, 7usize, 4usize, 28usize, 4usize, 179usize, 2usize, 27usize, 144usize, 8usize, 13usize, 1usize, 1usize];
const FN_327_CALLEES: &[usize] = &[0usize, 70usize, 140usize, 5usize, 7usize, 2usize, 129usize, 5usize, 144usize, 7usize];
const FN_328_CALLEES: &[usize] = &[0usize, 112usize];
const FN_329_CALLEES: &[usize] = &[0usize, 126usize, 141usize, 140usize, 16usize, 1usize, 134usize, 114usize, 135usize, 3usize, 133usize, 9usize, 8usize, 24usize, 0usize, 124usize, 7usize, 71usize, 129usize, 123usize, 5usize, 168usize, 170usize, 0usize, 7usize, 5usize, 130usize, 144usize, 8usize, 4usize, 135usize, 25usize, 17usize, 23usize, 130usize, 26usize, 2usize, 0usize, 4usize, 14usize, 0usize, 7usize, 152usize, 137usize, 27usize, 13usize, 112usize, 128usize, 138usize, 1usize, 111usize, 136usize, 4usize];
const FN_330_GLOBALS: &[usize] = &[24usize];
const FN_330_CALLEES: &[usize] = &[0usize, 16usize, 140usize, 3usize, 59usize, 158usize, 102usize, 9usize, 8usize, 24usize, 141usize, 0usize, 141usize, 144usize, 8usize, 3usize, 70usize, 111usize, 71usize, 0usize, 4usize, 118usize, 168usize, 170usize, 118usize, 120usize, 0usize, 173usize, 4usize, 117usize, 110usize];
const FN_331_CALLEES: &[usize] = &[0usize, 16usize, 140usize, 3usize, 107usize, 4usize, 173usize, 144usize];
const FN_332_CALLEES: &[usize] = &[0usize, 134usize, 141usize, 123usize, 140usize, 102usize, 8usize, 0usize, 16usize, 3usize, 4usize, 144usize, 116usize, 4usize, 173usize, 7usize, 108usize];
const FN_333_GLOBALS: &[usize] = &[32usize, 25usize];
const FN_333_CALLEES: &[usize] = &[0usize, 0usize, 2usize, 8usize, 9usize, 140usize, 109usize, 0usize, 4usize, 141usize, 0usize, 173usize, 11usize, 141usize, 7usize, 112usize, 4usize, 70usize, 2usize, 16usize, 3usize, 5usize, 7usize, 4usize, 144usize, 12usize, 117usize, 8usize, 23usize, 4usize, 116usize, 123usize, 122usize, 168usize, 121usize, 112usize, 10usize, 122usize, 2usize, 59usize, 8usize, 131usize, 9usize, 131usize, 1usize];
const FN_334_GLOBALS: &[usize] = &[25usize, 24usize, 31usize, 27usize];
const FN_334_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 141usize, 0usize, 158usize, 103usize, 141usize, 61usize, 104usize, 70usize, 111usize, 5usize, 2usize];
const FN_335_CALLEES: &[usize] = &[0usize, 140usize, 122usize, 168usize, 5usize];
const FN_336_GLOBALS: &[usize] = &[24usize, 29usize, 26usize];
const FN_336_CALLEES: &[usize] = &[0usize, 8usize, 7usize, 6usize, 59usize, 158usize, 4usize, 61usize, 0usize, 70usize, 3usize, 2usize, 16usize, 22usize, 7usize];
const FN_337_GLOBALS: &[usize] = &[33usize];
const FN_337_CALLEES: &[usize] = &[0usize, 16usize, 2usize];
const FN_338_CALLEES: &[usize] = &[0usize, 140usize, 16usize, 8usize, 3usize, 0usize, 144usize];
const FN_339_CALLEES: &[usize] = &[0usize, 3usize, 8usize, 8usize, 23usize, 140usize, 112usize];
const FN_340_CALLEES: &[usize] = &[0usize, 3usize, 8usize, 8usize, 23usize, 140usize, 112usize, 0usize, 16usize, 4usize, 3usize, 144usize, 9usize, 1usize];
const FN_341_CALLEES: &[usize] = &[0usize, 114usize, 8usize, 0usize, 16usize, 4usize, 3usize, 144usize];
const FN_342_GLOBALS: &[usize] = &[25usize];
const FN_342_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 141usize, 1usize];
const FN_343_CALLEES: &[usize] = &[0usize, 141usize, 111usize];
const FN_344_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 1usize, 134usize, 3usize, 144usize, 8usize, 23usize, 140usize, 17usize, 7usize, 141usize, 111usize, 114usize, 136usize, 133usize, 0usize, 0usize];
const FN_345_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 4usize, 1usize, 134usize, 135usize, 133usize, 141usize, 3usize, 144usize, 140usize];
const FN_346_CALLEES: &[usize] = &[0usize, 128usize, 16usize, 141usize, 133usize, 127usize, 4usize, 144usize];
const FN_347_GLOBALS: &[usize] = &[24usize];
const FN_347_CALLEES: &[usize] = &[0usize, 59usize, 158usize, 61usize, 70usize, 111usize];
const FN_348_CALLEES: &[usize] = &[0usize, 136usize];
const FN_349_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_349_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 141usize, 0usize, 13usize, 2usize, 140usize, 0usize, 158usize, 108usize, 61usize, 109usize];
const FN_350_GLOBALS: &[usize] = &[25usize];
const FN_350_CALLEES: &[usize] = &[0usize, 121usize, 141usize, 140usize, 1usize, 16usize, 71usize, 119usize, 133usize, 134usize, 0usize, 70usize, 111usize, 117usize, 168usize, 170usize, 8usize, 7usize, 0usize, 59usize, 158usize, 1usize, 124usize, 3usize, 144usize, 4usize, 13usize, 125usize, 121usize, 132usize];
const FN_351_GLOBALS: &[usize] = &[25usize];
const FN_351_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 59usize, 141usize, 0usize, 13usize, 2usize, 140usize, 0usize];
const FN_352_CALLEES: &[usize] = &[0usize, 101usize, 106usize, 100usize, 140usize];
const FN_353_CALLEES: &[usize] = &[140usize];
const FN_367_CALLEES: &[usize] = &[4usize];
const FN_402_CALLEES: &[usize] = &[4usize];
const FN_412_CALLEES: &[usize] = &[140usize];
const FN_414_CALLEES: &[usize] = &[140usize];
const FN_418_CALLEES: &[usize] = &[140usize];
const FN_422_CALLEES: &[usize] = &[152usize, 153usize];
const FN_428_CALLEES: &[usize] = &[140usize];
const FN_437_CALLEES: &[usize] = &[140usize];
const FN_448_CALLEES: &[usize] = &[140usize];
const FN_449_CALLEES: &[usize] = &[140usize];
const FN_450_CALLEES: &[usize] = &[140usize];
const FN_452_CALLEES: &[usize] = &[140usize];
const FN_453_CALLEES: &[usize] = &[173usize];
const FN_454_CALLEES: &[usize] = &[4usize];
const FN_455_CALLEES: &[usize] = &[172usize];
const FN_456_CALLEES: &[usize] = &[140usize];
const FN_459_CALLEES: &[usize] = &[140usize];
const FN_463_CALLEES: &[usize] = &[140usize];
const FN_466_CALLEES: &[usize] = &[140usize];
const FN_467_CALLEES: &[usize] = &[140usize];
const FN_469_CALLEES: &[usize] = &[140usize];
const FN_470_CALLEES: &[usize] = &[140usize];
const FN_473_CALLEES: &[usize] = &[140usize];
const FN_476_CALLEES: &[usize] = &[0usize, 140usize, 139usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_f77171cd28fa, step: None, globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_c49c989592dc, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_bab0d1b080b7, step: None, globals: &[], callees: FN_321_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_519b89ba973a, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_053e14b3b6fa, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_053e14b3b6fa_step), globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_6dd01a028cc5, step: None, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_2da2564ba1a8, step: None, globals: &[], callees: FN_306_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2575dab4464c, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_a12139947488, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_dc9a19c7cc73, step: None, globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_2f179b64fece, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_b1a84a497a57, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_fca7f1d75c45, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_587ed64da2bf, step: None, globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_f23c7d543055, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_3cd7b19815c3, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_c4f55b580a0f, step: None, globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_f9a7a98b2720, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_82a7970240a6, step: None, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cc1f4320ad2b, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f3436189a48, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d525914873d9, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69dfafaa3e98, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cd530265b1d6, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cd530265b1d6_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_12e6e450bd4f, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_537c9be479f8, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4e7c496cb694, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c51edd93354f, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9663f9a026bd, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0da42f8f8995, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0da42f8f8995, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9782f055a527, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73941fddd647, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6be2424636c6, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cc94ea0b07a, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65771b00fae0, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c06aa065d7fb, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e20e58a9b56e, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff_step), globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_376a2c9a1981, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5c247a65eb22, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2157b05d0cf5, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a88477485f0e, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d3479f39fe98, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_35f6dd36a552, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_e633140ffeba, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_acba832c74f2, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a_step), globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_364b1dbaee10, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_544a7d6baff6, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_017a9975513b, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f_step), globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697_step), globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869_step), globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8b65e7f8efcf, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_05d695297584, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e43f43288c7a, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0cc895eb398f, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cc9f3ba29873, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445_step), globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_154f40bc80cb, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_aed1277777ab, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_d6cc1d5589e7, step: None, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_4c2feb8f489f, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_807cbdd2f62d, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4_step), globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_f23dab7ea901, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_3052073549fa, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_9942c61e080d, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_9db9df36c032, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_01870c64f7e3, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_b1c29b7d44f2, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_8f27a7869e10, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_b1c29b7d44f2, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_8c6bc93e86b0, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_2fea6092904f, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_193489602924, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_5309a1140d38, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_5309a1140d38_step), globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_c7bb436d635d, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_96ce7c9017ae, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_a455a0035872, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_1a3cbbd586f8, step: Some(ctb_wasm_sub_85899_92792_1::ChunkFns::f_1a3cbbd586f8_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_fd2b1eb2952d, step: Some(ctb_wasm_sub_85899_92792_2::ChunkFns::f_fd2b1eb2952d_step), globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_99f15ca185a0, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_0fccedf63951, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_1fa8bd227afc, step: Some(ctb_wasm_sub_85899_92792_1::ChunkFns::f_1fa8bd227afc_step), globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_6c8f594b6d41, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_8dad89e13d65, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_13719e3ad324, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_6c1b9b2a1dda, step: Some(ctb_wasm_sub_85899_92792_4::ChunkFns::f_6c1b9b2a1dda_step), globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_0ed108367617, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_061df348dbfd, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_5f50824c497e, step: Some(ctb_wasm_sub_85899_92792_5::ChunkFns::f_5f50824c497e_step), globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_d6139ee2f358, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_8f27a7869e10, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_4913c8afd386, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_b160aa8a98ad, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_40382894501b, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2cdce2d07fd3, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3b12fc430d05, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e14bccc43fda, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2bb9498651a4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_09fe1e6a6bcf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0f1d4d9c6614, step: None, globals: &[], callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_01e089db3564, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4ee73c7c3de5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a0ddc7cfae8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cbd30f314254, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0260e27561b7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_50a8aa929a4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7c60ad4fd591, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_415dac53efde, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_453_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_454_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_455_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_1384c6a496fd, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_459_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_099770479295, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_875f59036c9b, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_d496764a35f5, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_450_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_469_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_4f1af1c7d63c, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_0580b73fd058, step: None, globals: &[], callees: FN_317_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_11b966fab84f, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3981f37ee472, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_c107dfac37a8, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_01c3a0f72954, step: None, globals: &[], callees: FN_272_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_9035b3351932, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_02e645d39828, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_77d6dc581cfb, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_858d8dde2c96, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_203089cbfcbf, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_efece056ac16, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_452_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_463_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a78a7a894ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2dfdce0dec87, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_08da0b621310, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4fb2f5731acb, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2df7788a6161, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_874dd732753d, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_5da02dfc3ba7, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_7f33aae77021, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_27b0516750d4, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ca6b739815a3, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_54e5332ccf08, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_36102cdeae01, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_1fead0a107bc, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_fd68c93cfe8b, step: None, globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_a0a65ba26e1c, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_a424eae9d55a, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_8f424faf24d9, step: Some(ctb_wasm_sub_85899_92792_1::ChunkFns::f_8f424faf24d9_step), globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_fec7ea1d0a85, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_470_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5d068ec32d21, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b2cc7dbce0a7, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_9a4b7f8a2fbe, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_378ecb64168d, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_467_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf7fca72e536, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0de72da6e707, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7d5da43ea591, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6f42153fd4a7, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_648567787d83, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8342713476ac, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_dd8cba544858, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e818defb9d7c, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_99ed01acf87b, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b00d8845b39a, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43be9eb84c8c, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23_step), globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_670a7cc0317f, step: None, globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f7ade99a13ff, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_1aa85230c927, step: None, globals: &[], callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3ac861ef9474, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf84e007e359, step: None, globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6a2528be13, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f_step), globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f0c4f145627, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1fa6376f396a, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c_step), globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cbcfba845ae5, step: None, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f3b2432207b6, step: None, globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_628a91205acb, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368_step), globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65d9fe9a59f8, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6b4a44e24877, step: None, globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69644f3d49cb, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6ba7aca443fe, step: None, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0beae9795c32, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ccbf178e4e30, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d511783b9e7e, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_04249f4a045a, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_eebab286deb8, step: None, globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb00f38725f0, step: None, globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_320175889d27, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3a1d7e4c52ec, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_d7bd38c49ec7, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_339514fd3c2e, step: None, globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_393cddf89b3f, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_caa684e787f4, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_1aa85230c927, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_a59e866643ca, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_00f1879de3d7, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_a0d6b01f4f06, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_a0d6b01f4f06_step), globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_c46a87745081, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_e82c6d172df2, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_510621578cea, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_0d8563d47944, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_56a81e017210, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_cc5f1d53d3dc, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ac4c27735bed, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_5d16fa869676, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_5d16fa869676_step), globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_291dc3288e9d, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ed6d85324bea, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_ed6d85324bea_step), globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_9d3f2cae5cb5, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_9d3f2cae5cb5_step), globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_72b0c1874e82, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_9827a0b6c5bf, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_9827a0b6c5bf_step), globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_e6d343ba6883, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_e6d343ba6883_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_b4ca9bb8026e, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_25f8f6eaa5d1, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_25f8f6eaa5d1_step), globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_c429004dce19, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_c429004dce19_step), globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_155d3f0a98ca, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_701eadfc44a2, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_a294f40fa218, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_1076fdfe8126, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_3b654f6587b4, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_1f99962fced9, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_1f99962fced9_step), globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ddf2a5359b8b, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_44d5d22c68f0, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_0bc81c381122, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_cb94665654c3, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_ce4b526f4aaf, step: None, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_092da10f2023, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_b4d2a60f1c09, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_8c4cf2bc60ef, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_48e9221a4807, step: None, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_af5f41773c17, step: None, globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_bd0775b29a98, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_f3525a38dd5d, step: Some(ctb_wasm_sub_85899_92792_5::ChunkFns::f_f3525a38dd5d_step), globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_36f533d95525, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_8dee1d807b10, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_3a36235728f4, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_202f13ac26e5, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_e7feccd8f898, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_6ca08229b082, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_5d3a95a1b538, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_c66d8dd0ca43, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_6a5fed7bb7fc, step: None, globals: &[], callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_00c36a2e7769, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f2f8239a0335, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_23f95d7e0f1b, step: Some(ctb_wasm_sub_85899_92792_2::ChunkFns::f_23f95d7e0f1b_step), globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_0facd4e309da, step: None, globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_5cca95432b04, step: Some(ctb_wasm_sub_85899_92792_6::ChunkFns::f_5cca95432b04_step), globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_4bba168edf79, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_302f30b0d1b2, step: None, globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_665387c7da41, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_aa45b5c014ac, step: Some(ctb_wasm_sub_85899_92792_6::ChunkFns::f_aa45b5c014ac_step), globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c28e0e7d022d, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_757b7335fd39, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_71db92f83d00, step: Some(ctb_wasm_sub_85899_92792_2::ChunkFns::f_71db92f83d00_step), globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b0d149022f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1bd693fbca57, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2e094e29f669, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_456_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f89cc13f486e, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_2ceabe230da9, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_43096567d7c2, step: None, globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_ff54f9c636bf, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b5f67b4d34f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_650d2dcfa171, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0109d1e70e2e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ea0e2f37f9be, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_db654497aa66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3273f57b5dbb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_39d533c81bb8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_30250a46708a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_16cfe89e68ec, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_911072cb2118, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_73858123711b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_88306156d19e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_473_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_82d4622b7870, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fef8878682fd, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_409dbcdd7d21, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f94216847da2, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f704b5f5a7d7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ae6554e80190, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7f921a2e0bae, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c7facfd4f1b, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f79c1b16319d, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471_step), globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a2cbc6a6adf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7b290094a1d0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a63145a4e81, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_448_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_466_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6ded545170db, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_9791247ca108, step: None, globals: FN_249_GLOBALS, callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_028d3acd4c7f, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_476_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_86556901c677, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (1116720u128, [0x9e, 0x9c, 0xa9, 0x5f, 0xa3, 0x41, 0x71, 0x8b, 0x31, 0x34, 0x25, 0xec, 0xe1, 0x04, 0x63, 0x95, 0xcc, 0x5e, 0x75, 0xad, 0x53, 0xb1, 0xe6, 0xbc, 0xf7, 0x39, 0x8e, 0x23, 0x78, 0x92, 0xec, 0xbd]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_92792/2608@l8589993757",
    accounting_version: 2u32,
    wasm_sha256: [0xc1, 0x1d, 0x63, 0xa4, 0x78, 0x29, 0x4d, 0x17, 0xc2, 0x58, 0xd8, 0xfc, 0x8a, 0x50, 0xf0, 0xdd, 0x98, 0x55, 0x36, 0xfb, 0x9d, 0x26, 0xbf, 0xa4, 0x5e, 0x38, 0xb0, 0x5b, 0xf3, 0x01, 0x83, 0x1e],
    entry_func_name: "step",
    has_start_func: false,
    initial_memory_pages: 1usize,
    initial_table_elements: 0usize,
    static_data_end: 0usize,
    num_memories: 1usize,
    num_tables: 0usize,
    graph_targets: GRAPH_TARGETS,
};


fn instantiate_substitute() -> Box<dyn WasmSubstituteInstance> {
    let g0: i32 = 0i32;
    let g1: i32 = 0i32;
    let g2: i32 = 0i32;
    let g3: i32 = 0i32;
    let g4: i32 = 0i32;
    let g5: i32 = 0i32;
    let g6: i32 = 0i32;
    let g7: i32 = 0i32;
    let g8: i32 = 0i32;
    let g9: i32 = 0i32;
    let g10: i32 = 0i32;
    let g11: i32 = 0i32;
    let g12: i32 = 0i32;
    let g13: i32 = 0i32;
    let g14: i32 = 0i32;
    let g15: i32 = 0i32;
    let g16: i32 = 0i32;
    let g17: i32 = 0i32;
    let g18: i32 = 0i32;
    let g19: i32 = 0i32;
    let g20: i32 = 0i32;
    let g21: i32 = 0i32;
    let g22: i32 = 0i32;
    let g23: i32 = 0i32;
    let g24: i32 = 0i32;
    let g25: i32 = 0i32;
    let g26: i32 = 0i32;
    let g27: i32 = 0i32;
    let g28: i32 = 0i32;
    let g29: i32 = 0i32;
    let g30: i32 = 0i32;
    let g31: i32 = 0i32;
    let g32: i32 = 0i32;
    let g33: i32 = 0i32;
    let g34: i32 = 256i32;
    let memories = vec![
        WasmLinearMemory::new(1u32, None),
    ];
    let tables = vec![
    ];
    let passive_data: Vec<Option<&'static [u8]>> = vec![
    ];
    let passive_elems: Vec<Option<&'static [Option<u32>]>> = vec![
    ];
    let mut vm = SubstituteVm::new(memories, tables, passive_data, passive_elems);
    vm.heap_ptr = g34;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33];
    Box::new(SubstituteInstance { vm })
}

impl WasmSubstituteInstance for SubstituteInstance {
    fn meta(&self) -> SubstituteModuleMeta {
        MODULE_META
    }

    fn vm(&self) -> &SubstituteVm {
        &self.vm
    }

    fn vm_mut(&mut self) -> &mut SubstituteVm {
        &mut self.vm
    }

    fn exported_memory_index(&self) -> Option<usize> {
        Some(0usize)
    }

    fn exported_global_i32(&self, name: &str) -> Option<i32> {
        match name {
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__c_23" => self.vm.globals_i32.get(24usize).copied(),
            "__c_24" => self.vm.globals_i32.get(25usize).copied(),
            "__c_25" => self.vm.globals_i32.get(26usize).copied(),
            "__c_26" => self.vm.globals_i32.get(27usize).copied(),
            "__c_27" => self.vm.globals_i32.get(28usize).copied(),
            "__c_28" => self.vm.globals_i32.get(29usize).copied(),
            "__c_29" => self.vm.globals_i32.get(30usize).copied(),
            "__c_30" => self.vm.globals_i32.get(31usize).copied(),
            "__c_31" => self.vm.globals_i32.get(32usize).copied(),
            "__c_32" => self.vm.globals_i32.get(33usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            _ => None,
        }
    }

    fn set_heap_ptr(&mut self, val: i32) -> bool {
        self.vm.heap_ptr = val;
        true
    }

    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let _ = (in_ptr, in_len);
        let vm = &mut self.vm;
        vm.enter_call()?;
        vm.begin_fast_epoch();
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 2usize, host);
        vm.end_fast_epoch();
        vm.exit_call();
        res
    }
}

#[must_use]
pub fn descriptor() -> WasmSubstituteDescriptor {
    WasmSubstituteDescriptor {
        meta: MODULE_META,
        instantiate: instantiate_substitute,
    }
}
}

pub mod desc_1 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize];
const FN_0_CALLEES: &[usize] = &[144usize];
const FN_1_CALLEES: &[usize] = &[0usize, 144usize];
const FN_2_CALLEES: &[usize] = &[0usize, 144usize];
const FN_3_CALLEES: &[usize] = &[0usize, 4usize, 144usize];
const FN_4_CALLEES: &[usize] = &[0usize, 5usize, 144usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 4usize, 144usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 8usize, 144usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 9usize, 144usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 0usize, 144usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 144usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 144usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 140usize, 6usize, 144usize];
const FN_12_CALLEES: &[usize] = &[0usize, 141usize];
const FN_13_CALLEES: &[usize] = &[0usize, 141usize];
const FN_14_CALLEES: &[usize] = &[0usize, 7usize, 8usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize, 145usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize, 145usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize, 8usize, 144usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize, 8usize, 144usize];
const FN_20_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 3usize, 4usize, 1usize, 5usize, 144usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 6usize, 0usize, 144usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 7usize, 1usize, 5usize, 0usize, 9usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 141usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 144usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 144usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 144usize];
const FN_29_CALLEES: &[usize] = &[0usize, 2usize, 144usize];
const FN_30_CALLEES: &[usize] = &[0usize, 5usize, 144usize];
const FN_31_CALLEES: &[usize] = &[0usize, 7usize, 144usize];
const FN_32_CALLEES: &[usize] = &[0usize, 2usize, 144usize];
const FN_33_CALLEES: &[usize] = &[0usize, 142usize, 143usize, 1usize, 144usize, 0usize, 5usize, 144usize];
const FN_34_CALLEES: &[usize] = &[0usize, 142usize, 143usize, 0usize, 144usize, 1usize, 5usize, 144usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 145usize, 144usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 145usize, 144usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 146usize, 142usize, 19usize, 144usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 146usize, 142usize, 20usize, 144usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 7usize, 11usize, 147usize];
const FN_40_CALLEES: &[usize] = &[0usize, 7usize, 12usize, 147usize];
const FN_41_CALLEES: &[usize] = &[0usize, 13usize, 147usize];
const FN_42_CALLEES: &[usize] = &[0usize, 143usize, 0usize, 2usize, 144usize];
const FN_43_CALLEES: &[usize] = &[0usize, 143usize, 1usize, 5usize, 144usize, 144usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 141usize, 144usize, 2usize, 4usize, 8usize, 9usize, 140usize, 146usize, 2usize, 7usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 148usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 144usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 144usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize, 145usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize, 145usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize, 145usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize, 145usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize, 145usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize, 145usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize, 145usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize, 145usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize, 145usize];
const FN_56_CALLEES: &[usize] = &[0usize, 144usize];
const FN_57_CALLEES: &[usize] = &[0usize, 144usize];
const FN_58_CALLEES: &[usize] = &[0usize, 0usize];
const FN_59_CALLEES: &[usize] = &[0usize, 3usize, 10usize];
const FN_60_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 144usize];
const FN_61_CALLEES: &[usize] = &[0usize, 7usize, 2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 144usize];
const FN_63_CALLEES: &[usize] = &[0usize, 4usize, 144usize];
const FN_64_CALLEES: &[usize] = &[0usize, 5usize, 144usize];
const FN_65_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_65_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 12usize, 144usize];
const FN_66_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 14usize, 144usize, 13usize];
const FN_67_GLOBALS: &[usize] = &[1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 3usize, 10usize, 4usize, 144usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 20usize, 145usize, 144usize, 6usize, 11usize, 14usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 4usize, 144usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 8usize, 144usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 9usize, 144usize];
const FN_72_CALLEES: &[usize] = &[0usize, 149usize];
const FN_73_CALLEES: &[usize] = &[0usize, 149usize];
const FN_74_CALLEES: &[usize] = &[0usize, 3usize, 12usize, 10usize, 8usize];
const FN_75_CALLEES: &[usize] = &[0usize, 40usize, 145usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize, 145usize];
const FN_78_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_81_GLOBALS: &[usize] = &[15usize];
const FN_81_CALLEES: &[usize] = &[0usize, 45usize];
const FN_82_GLOBALS: &[usize] = &[8usize];
const FN_82_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_83_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_83_CALLEES: &[usize] = &[0usize, 149usize, 144usize, 25usize];
const FN_84_CALLEES: &[usize] = &[0usize, 44usize, 3usize, 10usize, 11usize, 6usize];
const FN_85_CALLEES: &[usize] = &[0usize, 45usize, 3usize, 10usize, 11usize, 6usize];
const FN_86_GLOBALS: &[usize] = &[15usize];
const FN_86_CALLEES: &[usize] = &[0usize, 149usize, 26usize, 11usize, 145usize, 8usize, 14usize, 150usize, 0usize, 3usize];
const FN_87_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_87_CALLEES: &[usize] = &[0usize, 149usize, 145usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_88_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 144usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 144usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 144usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 149usize, 144usize, 26usize, 26usize, 12usize, 14usize, 150usize, 25usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_92_CALLEES: &[usize] = &[0usize, 149usize, 144usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_CALLEES: &[usize] = &[0usize, 55usize, 145usize, 14usize, 144usize, 44usize, 45usize];
const FN_94_CALLEES: &[usize] = &[0usize, 2usize, 144usize];
const FN_95_CALLEES: &[usize] = &[0usize, 5usize, 144usize];
const FN_96_CALLEES: &[usize] = &[0usize, 7usize, 144usize];
const FN_97_CALLEES: &[usize] = &[0usize, 2usize, 144usize];
const FN_98_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_98_CALLEES: &[usize] = &[0usize, 145usize, 144usize, 13usize, 19usize, 12usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 145usize, 144usize, 142usize, 3usize, 143usize, 0usize, 144usize, 1usize, 5usize, 2usize, 4usize];
const FN_100_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_103_GLOBALS: &[usize] = &[18usize];
const FN_103_CALLEES: &[usize] = &[0usize, 149usize];
const FN_104_CALLEES: &[usize] = &[0usize, 27usize, 145usize];
const FN_105_CALLEES: &[usize] = &[0usize, 51usize, 145usize];
const FN_106_CALLEES: &[usize] = &[0usize, 52usize, 145usize];
const FN_107_CALLEES: &[usize] = &[0usize, 53usize, 145usize];
const FN_108_CALLEES: &[usize] = &[0usize, 54usize, 145usize];
const FN_109_CALLEES: &[usize] = &[0usize, 50usize, 145usize, 55usize];
const FN_110_CALLEES: &[usize] = &[0usize, 55usize, 145usize];
const FN_111_CALLEES: &[usize] = &[0usize, 56usize, 145usize];
const FN_112_CALLEES: &[usize] = &[0usize, 60usize, 145usize];
const FN_113_CALLEES: &[usize] = &[0usize, 61usize, 145usize];
const FN_114_CALLEES: &[usize] = &[0usize, 8usize, 13usize, 12usize, 19usize, 142usize, 4usize, 6usize];
const FN_115_GLOBALS: &[usize] = &[20usize];
const FN_115_CALLEES: &[usize] = &[0usize, 34usize, 8usize, 4usize, 144usize];
const FN_116_CALLEES: &[usize] = &[0usize, 8usize, 4usize];
const FN_117_GLOBALS: &[usize] = &[20usize];
const FN_117_CALLEES: &[usize] = &[0usize, 4usize, 2usize, 8usize, 0usize, 142usize, 144usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 142usize, 144usize];
const FN_119_CALLEES: &[usize] = &[0usize, 147usize, 36usize];
const FN_120_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 0usize, 144usize, 71usize];
const FN_121_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 10usize, 4usize, 1usize, 4usize, 71usize, 1usize];
const FN_123_CALLEES: &[usize] = &[0usize, 7usize, 5usize];
const FN_124_GLOBALS: &[usize] = &[8usize];
const FN_124_CALLEES: &[usize] = &[0usize, 8usize, 13usize, 144usize, 19usize, 4usize, 1usize, 5usize, 0usize];
const FN_125_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 144usize, 41usize];
const FN_126_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_126_CALLEES: &[usize] = &[0usize, 41usize, 145usize, 144usize, 0usize, 141usize, 18usize, 27usize];
const FN_127_GLOBALS: &[usize] = &[1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 144usize, 2usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 144usize, 3usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 144usize, 4usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 43usize, 145usize, 144usize, 20usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 145usize, 144usize, 21usize];
const FN_132_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 4usize, 15usize, 5usize, 9usize, 8usize, 20usize, 4usize, 1usize, 2usize, 8usize, 0usize, 0usize, 7usize, 1usize, 148usize, 71usize];
const FN_133_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 13usize, 12usize, 19usize, 143usize, 151usize];
const FN_134_CALLEES: &[usize] = &[0usize, 150usize, 73usize, 149usize];
const FN_135_CALLEES: &[usize] = &[0usize, 152usize];
const FN_136_CALLEES: &[usize] = &[0usize, 152usize];
const FN_137_CALLEES: &[usize] = &[0usize, 74usize, 155usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize, 156usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize, 157usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize, 140usize];
const FN_141_GLOBALS: &[usize] = &[20usize];
const FN_141_CALLEES: &[usize] = &[0usize, 35usize, 145usize, 144usize];
const FN_142_CALLEES: &[usize] = &[0usize, 144usize];
const FN_143_CALLEES: &[usize] = &[0usize, 8usize, 13usize, 4usize, 15usize, 8usize, 19usize, 4usize, 2usize, 8usize, 1usize, 0usize, 7usize, 148usize];
const FN_144_CALLEES: &[usize] = &[0usize, 8usize, 15usize, 8usize, 19usize, 4usize, 4usize, 9usize, 12usize, 8usize, 1usize, 148usize, 34usize];
const FN_145_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 144usize, 4usize, 21usize, 8usize, 19usize, 4usize, 20usize, 3usize, 2usize, 8usize, 0usize, 0usize, 148usize, 34usize];
const FN_146_GLOBALS: &[usize] = &[20usize];
const FN_146_CALLEES: &[usize] = &[0usize, 153usize, 81usize, 71usize, 73usize, 158usize, 157usize, 82usize];
const FN_147_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_148_CALLEES: &[usize] = &[0usize, 150usize, 83usize, 71usize];
const FN_149_CALLEES: &[usize] = &[0usize, 8usize, 20usize, 159usize, 13usize, 12usize, 19usize, 151usize, 143usize];
const FN_150_CALLEES: &[usize] = &[0usize, 73usize, 155usize, 144usize, 158usize, 8usize, 4usize, 19usize, 4usize, 21usize, 13usize, 12usize, 1usize, 5usize, 8usize, 8usize, 0usize, 9usize, 148usize, 34usize, 4usize, 150usize, 144usize, 3usize, 0usize, 2usize, 160usize, 146usize, 5usize, 20usize, 161usize, 162usize, 87usize, 8usize, 9usize];
const FN_151_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_151_CALLEES: &[usize] = &[0usize, 35usize, 144usize, 88usize, 150usize, 71usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 144usize, 88usize, 71usize];
const FN_153_CALLEES: &[usize] = &[0usize, 90usize, 145usize, 50usize, 84usize, 144usize];
const FN_154_CALLEES: &[usize] = &[0usize, 8usize, 13usize, 88usize, 71usize];
const FN_155_CALLEES: &[usize] = &[0usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize, 35usize, 145usize];
const FN_160_CALLEES: &[usize] = &[0usize, 89usize, 145usize];
const FN_161_CALLEES: &[usize] = &[0usize, 90usize, 145usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize, 145usize];
const FN_163_CALLEES: &[usize] = &[0usize, 91usize, 145usize];
const FN_164_CALLEES: &[usize] = &[0usize, 144usize];
const FN_165_CALLEES: &[usize] = &[0usize, 144usize];
const FN_166_CALLEES: &[usize] = &[0usize, 0usize];
const FN_167_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 144usize];
const FN_168_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 144usize];
const FN_169_CALLEES: &[usize] = &[0usize, 4usize, 144usize];
const FN_170_CALLEES: &[usize] = &[0usize, 54usize];
const FN_171_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_172_GLOBALS: &[usize] = &[23usize];
const FN_172_CALLEES: &[usize] = &[0usize, 58usize, 12usize, 8usize];
const FN_173_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_174_GLOBALS: &[usize] = &[23usize];
const FN_174_CALLEES: &[usize] = &[0usize, 60usize, 12usize, 8usize];
const FN_175_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 53usize, 9usize, 144usize, 163usize, 147usize, 164usize, 4usize, 4usize];
const FN_176_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 9usize, 2usize, 165usize, 0usize, 166usize, 143usize, 144usize, 2usize, 147usize, 53usize, 9usize, 163usize, 164usize, 20usize, 151usize, 167usize];
const FN_177_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 0usize, 148usize];
const FN_178_CALLEES: &[usize] = &[0usize, 8usize, 6usize, 0usize, 7usize, 4usize, 5usize, 9usize, 2usize, 9usize, 0usize, 166usize, 2usize, 0usize, 148usize];
const FN_179_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 3usize, 144usize, 22usize, 168usize, 5usize, 4usize, 169usize, 170usize, 171usize, 172usize, 147usize, 4usize, 13usize, 0usize, 8usize, 19usize, 17usize, 142usize, 165usize, 147usize, 2usize, 52usize, 1usize, 5usize];
const FN_180_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 16usize, 8usize, 22usize, 168usize, 5usize, 144usize, 3usize, 0usize, 173usize, 174usize, 13usize, 170usize, 171usize, 1usize, 5usize, 0usize, 145usize, 148usize];
const FN_181_CALLEES: &[usize] = &[0usize, 59usize, 142usize, 54usize, 144usize];
const FN_182_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 144usize];
const FN_183_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 16usize, 54usize, 3usize, 8usize, 22usize, 147usize, 56usize, 59usize, 142usize, 4usize, 60usize, 148usize];
const FN_184_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 16usize, 54usize, 3usize, 59usize, 142usize, 148usize];
const FN_185_GLOBALS: &[usize] = &[8usize];
const FN_185_CALLEES: &[usize] = &[0usize, 141usize, 54usize, 55usize, 144usize, 16usize, 3usize, 15usize, 2usize, 8usize, 147usize, 1usize, 20usize, 9usize, 13usize, 12usize, 20usize, 148usize];
const FN_186_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 8usize, 3usize, 16usize, 54usize, 3usize, 6usize, 4usize, 5usize, 22usize, 172usize, 147usize, 147usize, 170usize, 167usize, 166usize, 12usize, 4usize, 148usize];
const FN_189_CALLEES: &[usize] = &[0usize, 59usize, 142usize];
const FN_190_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 23usize, 59usize, 142usize, 4usize, 8usize];
const FN_191_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 23usize, 68usize, 0usize];
const FN_192_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 3usize, 144usize, 23usize, 59usize, 142usize, 4usize];
const FN_193_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 23usize, 59usize, 159usize, 144usize, 7usize, 4usize, 8usize, 142usize, 148usize, 7usize, 13usize, 9usize, 2usize];
const FN_194_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 13usize, 3usize, 144usize, 23usize, 59usize, 159usize, 0usize, 1usize, 16usize, 8usize, 142usize, 148usize, 9usize, 3usize];
const FN_195_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 13usize, 144usize, 23usize, 59usize, 159usize, 60usize, 145usize, 61usize, 142usize, 7usize, 8usize, 9usize, 4usize, 148usize, 143usize, 151usize, 144usize, 151usize, 2usize];
const FN_196_GLOBALS: &[usize] = &[8usize];
const FN_196_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 145usize, 144usize, 19usize, 5usize, 0usize, 17usize];
const FN_197_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 23usize, 59usize, 159usize, 144usize, 4usize, 5usize, 145usize, 69usize, 7usize, 7usize, 8usize, 142usize, 9usize, 4usize, 148usize, 13usize, 143usize, 151usize, 144usize, 151usize, 167usize, 172usize, 166usize, 2usize, 170usize];
const FN_198_CALLEES: &[usize] = &[0usize, 22usize, 168usize, 169usize, 0usize, 9usize, 170usize, 171usize, 172usize, 5usize];
const FN_199_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 144usize, 1usize, 7usize, 175usize, 7usize, 22usize, 169usize, 0usize, 13usize, 176usize, 174usize, 5usize, 9usize, 0usize, 4usize, 173usize, 177usize, 168usize, 145usize, 148usize];
const FN_200_CALLEES: &[usize] = &[0usize, 53usize];
const FN_201_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 23usize, 144usize, 3usize];
const FN_202_CALLEES: &[usize] = &[0usize, 5usize, 8usize, 8usize, 144usize];
const FN_203_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 144usize, 16usize, 8usize, 23usize, 3usize, 4usize, 148usize, 5usize, 12usize, 8usize, 145usize, 178usize];
const FN_204_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 144usize, 12usize, 3usize, 4usize, 16usize, 8usize, 13usize, 4usize, 23usize, 148usize];
const FN_205_CALLEES: &[usize] = &[0usize, 52usize];
const FN_206_CALLEES: &[usize] = &[0usize, 145usize, 163usize, 142usize];
const FN_207_CALLEES: &[usize] = &[0usize, 145usize, 163usize, 142usize];
const FN_208_CALLEES: &[usize] = &[0usize, 142usize, 145usize, 163usize];
const FN_209_CALLEES: &[usize] = &[0usize, 59usize, 142usize, 145usize, 163usize];
const FN_210_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 8usize, 23usize, 59usize, 159usize, 4usize, 76usize, 12usize, 13usize, 142usize, 0usize, 3usize, 0usize, 144usize];
const FN_211_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 23usize, 59usize, 142usize, 4usize, 0usize, 8usize];
const FN_212_GLOBALS: &[usize] = &[5usize];
const FN_212_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 8usize, 23usize, 59usize, 142usize, 4usize, 9usize, 144usize, 3usize, 148usize];
const FN_213_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 59usize, 142usize, 54usize, 3usize, 148usize];
const FN_214_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 8usize, 23usize, 59usize, 142usize, 4usize, 8usize, 3usize, 8usize, 144usize, 148usize];
const FN_215_CALLEES: &[usize] = &[0usize, 8usize, 23usize, 8usize, 4usize, 16usize, 4usize, 148usize];
const FN_216_CALLEES: &[usize] = &[0usize, 79usize, 8usize, 4usize, 16usize, 5usize, 12usize, 8usize, 1usize, 3usize, 148usize, 145usize, 4usize, 8usize, 180usize, 144usize];
const FN_217_CALLEES: &[usize] = &[0usize, 104usize];
const FN_218_CALLEES: &[usize] = &[0usize, 77usize, 145usize];
const FN_219_GLOBALS: &[usize] = &[5usize];
const FN_219_CALLEES: &[usize] = &[0usize, 63usize, 152usize, 64usize, 144usize];
const FN_220_CALLEES: &[usize] = &[0usize, 152usize];
const FN_221_CALLEES: &[usize] = &[0usize, 71usize, 144usize, 3usize, 3usize, 14usize];
const FN_222_CALLEES: &[usize] = &[0usize, 71usize, 144usize, 3usize];
const FN_223_CALLEES: &[usize] = &[0usize, 83usize, 142usize, 144usize];
const FN_224_CALLEES: &[usize] = &[0usize, 83usize, 142usize, 144usize];
const FN_225_CALLEES: &[usize] = &[0usize, 83usize, 142usize, 144usize];
const FN_226_CALLEES: &[usize] = &[0usize, 83usize, 142usize, 144usize];
const FN_227_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 144usize];
const FN_228_CALLEES: &[usize] = &[0usize, 151usize, 144usize, 0usize, 72usize];
const FN_229_CALLEES: &[usize] = &[0usize, 151usize, 144usize, 0usize, 13usize, 145usize, 72usize];
const FN_230_CALLEES: &[usize] = &[0usize, 144usize, 0usize, 13usize, 72usize];
const FN_231_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 144usize, 8usize, 7usize, 145usize, 71usize, 2usize, 4usize, 0usize, 14usize, 15usize, 13usize];
const FN_232_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 144usize, 8usize, 7usize, 145usize, 71usize, 5usize, 3usize, 0usize, 14usize, 3usize, 4usize, 3usize, 5usize, 8usize, 181usize, 145usize];
const FN_233_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 13usize, 9usize, 1usize, 144usize, 8usize, 23usize, 72usize, 3usize, 148usize];
const FN_234_CALLEES: &[usize] = &[0usize, 144usize, 141usize, 72usize, 16usize, 4usize, 28usize, 13usize, 3usize, 27usize, 148usize, 93usize];
const FN_235_CALLEES: &[usize] = &[0usize, 142usize, 144usize, 72usize, 16usize, 151usize, 146usize, 143usize, 181usize, 145usize, 0usize, 3usize, 164usize, 148usize, 93usize];
const FN_236_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 144usize, 71usize, 141usize, 9usize, 142usize, 4usize, 3usize];
const FN_237_CALLEES: &[usize] = &[0usize, 77usize, 145usize, 144usize, 96usize];
const FN_238_CALLEES: &[usize] = &[0usize, 144usize, 0usize, 94usize, 182usize, 78usize];
const FN_239_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 144usize, 71usize, 141usize, 9usize, 142usize, 4usize, 13usize, 72usize, 10usize, 151usize, 0usize];
const FN_240_CALLEES: &[usize] = &[0usize, 77usize, 145usize, 144usize, 99usize];
const FN_241_CALLEES: &[usize] = &[0usize, 83usize, 142usize, 144usize, 95usize, 182usize, 0usize, 94usize, 78usize];
const FN_242_CALLEES: &[usize] = &[0usize, 144usize];
const FN_243_CALLEES: &[usize] = &[0usize];
const FN_244_CALLEES: &[usize] = &[0usize];
const FN_245_CALLEES: &[usize] = &[0usize, 63usize];
const FN_246_CALLEES: &[usize] = &[0usize, 64usize, 144usize];
const FN_247_CALLEES: &[usize] = &[0usize, 142usize];
const FN_248_CALLEES: &[usize] = &[0usize, 173usize, 174usize, 183usize, 169usize];
const FN_249_CALLEES: &[usize] = &[0usize, 145usize, 163usize, 142usize];
const FN_250_CALLEES: &[usize] = &[0usize, 142usize, 145usize];
const FN_251_CALLEES: &[usize] = &[0usize, 104usize, 134usize, 142usize, 103usize];
const FN_252_GLOBALS: &[usize] = &[26usize];
const FN_252_CALLEES: &[usize] = &[0usize, 144usize, 16usize, 8usize, 3usize, 0usize, 148usize];
const FN_253_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 23usize, 144usize];
const FN_254_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 22usize, 144usize];
const FN_255_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 147usize, 90usize, 3usize, 148usize];
const FN_256_CALLEES: &[usize] = &[0usize, 109usize, 8usize, 0usize, 16usize, 144usize, 3usize, 179usize, 148usize];
const FN_257_CALLEES: &[usize] = &[0usize, 144usize, 110usize];
const FN_258_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 144usize, 0usize, 179usize];
const FN_259_CALLEES: &[usize] = &[0usize, 8usize, 7usize, 8usize, 144usize, 0usize, 179usize, 0usize];
const FN_260_CALLEES: &[usize] = &[0usize, 8usize, 7usize, 8usize, 1usize, 171usize, 0usize];
const FN_261_CALLEES: &[usize] = &[0usize, 141usize];
const FN_262_CALLEES: &[usize] = &[0usize, 112usize, 8usize, 0usize, 16usize, 4usize, 3usize, 148usize];
const FN_263_CALLEES: &[usize] = &[0usize, 111usize];
const FN_264_GLOBALS: &[usize] = &[27usize, 28usize];
const FN_264_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_265_GLOBALS: &[usize] = &[25usize];
const FN_265_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 142usize, 0usize, 13usize, 145usize];
const FN_266_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 5usize, 8usize, 144usize];
const FN_267_CALLEES: &[usize] = &[0usize, 8usize, 7usize, 71usize, 144usize, 4usize, 4usize, 2usize, 148usize, 8usize, 1usize, 169usize, 0usize, 13usize, 1usize, 5usize, 7usize, 9usize, 111usize, 4usize, 7usize, 107usize, 145usize];
const FN_268_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 144usize, 110usize, 0usize, 179usize, 0usize, 8usize, 4usize, 145usize, 16usize, 3usize, 148usize];
const FN_269_GLOBALS: &[usize] = &[25usize];
const FN_269_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 159usize, 142usize, 0usize, 13usize, 4usize];
const FN_270_GLOBALS: &[usize] = &[24usize, 30usize];
const FN_270_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 59usize, 159usize, 61usize, 71usize, 5usize];
const FN_271_GLOBALS: &[usize] = &[25usize];
const FN_271_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 159usize, 142usize, 0usize, 13usize, 4usize];
const FN_272_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 144usize, 0usize, 179usize, 0usize, 110usize, 71usize, 113usize, 145usize];
const FN_273_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 16usize, 4usize, 144usize, 179usize, 3usize, 148usize];
const FN_274_CALLEES: &[usize] = &[0usize, 144usize, 0usize, 179usize, 0usize, 8usize, 9usize];
const FN_275_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 8usize, 23usize, 144usize, 4usize, 110usize];
const FN_276_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 8usize, 23usize, 144usize, 0usize, 16usize, 4usize, 3usize, 148usize, 9usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 144usize, 103usize, 81usize, 145usize, 110usize, 104usize, 112usize, 0usize];
const FN_278_CALLEES: &[usize] = &[0usize, 144usize, 115usize, 145usize, 8usize, 4usize, 0usize, 179usize, 7usize, 110usize, 71usize];
const FN_279_CALLEES: &[usize] = &[0usize, 16usize, 144usize, 3usize, 72usize, 179usize, 148usize, 115usize, 145usize, 8usize, 4usize, 0usize, 4usize, 7usize, 110usize];
const FN_280_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_280_CALLEES: &[usize] = &[0usize, 139usize, 145usize, 144usize, 8usize, 9usize, 0usize, 16usize, 8usize, 0usize, 59usize, 142usize, 3usize, 138usize, 71usize, 112usize, 116usize, 169usize, 117usize, 4usize, 159usize, 107usize, 116usize, 148usize];
const FN_281_CALLEES: &[usize] = &[0usize, 116usize, 171usize, 144usize, 2usize];
const FN_282_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 144usize, 0usize, 16usize, 3usize, 4usize, 148usize, 115usize, 145usize, 8usize, 0usize, 179usize, 1usize, 110usize, 71usize];
const FN_283_CALLEES: &[usize] = &[0usize, 16usize, 144usize, 3usize, 1usize, 4usize, 148usize, 115usize, 145usize, 8usize, 8usize, 0usize, 179usize, 1usize, 110usize, 0usize, 9usize, 71usize, 13usize];
const FN_284_CALLEES: &[usize] = &[0usize, 144usize, 72usize, 0usize, 145usize, 8usize, 13usize];
const FN_285_CALLEES: &[usize] = &[0usize, 0usize, 145usize, 144usize, 8usize, 13usize];
const FN_286_CALLEES: &[usize] = &[0usize, 144usize, 0usize, 145usize, 8usize, 16usize, 72usize, 3usize, 148usize];
const FN_287_CALLEES: &[usize] = &[0usize, 113usize, 116usize, 169usize, 144usize, 8usize, 4usize, 0usize, 179usize, 72usize, 0usize, 0usize, 145usize, 13usize];
const FN_288_CALLEES: &[usize] = &[0usize, 179usize, 144usize, 71usize, 16usize, 3usize, 9usize, 8usize, 24usize, 0usize, 72usize, 0usize, 145usize, 141usize, 3usize, 119usize, 113usize, 117usize, 169usize, 8usize, 4usize, 0usize, 118usize];
const FN_289_CALLEES: &[usize] = &[0usize, 16usize, 71usize, 3usize, 9usize, 8usize, 24usize, 144usize, 0usize, 72usize, 0usize, 145usize, 141usize, 3usize, 119usize, 113usize, 117usize, 169usize, 8usize, 4usize, 0usize, 118usize, 179usize, 148usize];
const FN_290_GLOBALS: &[usize] = &[25usize];
const FN_290_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 0usize, 59usize, 142usize, 118usize];
const FN_291_GLOBALS: &[usize] = &[25usize];
const FN_291_CALLEES: &[usize] = &[0usize, 114usize, 8usize, 4usize, 0usize, 59usize, 142usize];
const FN_292_GLOBALS: &[usize] = &[24usize];
const FN_292_CALLEES: &[usize] = &[0usize, 59usize, 159usize, 145usize, 163usize];
const FN_293_CALLEES: &[usize] = &[0usize, 144usize, 3usize, 145usize, 119usize, 71usize, 113usize, 116usize, 169usize, 140usize, 2usize, 121usize];
const FN_294_CALLEES: &[usize] = &[0usize, 71usize, 112usize, 144usize, 113usize, 3usize, 145usize, 119usize, 113usize, 138usize, 169usize, 141usize, 64usize, 110usize, 136usize, 2usize, 121usize, 120usize, 122usize, 8usize, 4usize, 0usize, 179usize];
const FN_295_CALLEES: &[usize] = &[0usize, 144usize, 6usize];
const FN_296_GLOBALS: &[usize] = &[25usize];
const FN_296_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 8usize, 0usize, 59usize, 142usize, 1usize, 5usize, 8usize, 144usize];
const FN_297_GLOBALS: &[usize] = &[25usize, 24usize, 31usize, 27usize];
const FN_297_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 8usize, 0usize, 59usize, 142usize, 3usize, 0usize, 159usize, 74usize, 145usize, 71usize, 112usize, 144usize, 110usize, 121usize, 142usize, 169usize, 113usize, 14usize, 4usize, 13usize, 1usize, 61usize, 75usize, 113usize, 116usize, 171usize, 4usize, 2usize, 5usize, 2usize, 148usize];
const FN_298_CALLEES: &[usize] = &[0usize, 135usize, 145usize, 144usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 71usize, 144usize, 2usize, 4usize, 0usize, 145usize, 113usize, 117usize, 169usize, 115usize, 3usize, 8usize, 13usize, 0usize, 179usize, 11usize, 142usize];
const FN_300_CALLEES: &[usize] = &[0usize, 144usize, 0usize, 145usize, 3usize, 125usize];
const FN_301_CALLEES: &[usize] = &[0usize, 144usize, 72usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 8usize, 5usize, 16usize, 4usize, 8usize, 9usize, 24usize, 144usize, 13usize, 1usize, 145usize, 153usize, 2usize, 1usize, 0usize, 148usize];
const FN_303_CALLEES: &[usize] = &[0usize, 144usize, 0usize, 145usize, 16usize, 71usize, 9usize, 8usize, 24usize, 141usize, 0usize, 3usize, 72usize, 8usize, 4usize, 23usize, 113usize, 116usize, 169usize, 171usize, 7usize, 0usize, 179usize, 148usize];
const FN_304_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 144usize, 120usize, 145usize, 16usize, 17usize, 3usize, 0usize, 9usize, 8usize, 24usize, 141usize, 0usize, 71usize, 13usize, 148usize, 1usize, 123usize, 124usize, 123usize, 131usize, 169usize, 112usize, 4usize, 1usize, 23usize];
const FN_305_CALLEES: &[usize] = &[0usize, 7usize, 8usize, 8usize, 13usize, 2usize, 23usize, 144usize, 5usize, 0usize, 148usize];
const FN_306_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 8usize, 1usize, 169usize, 0usize, 13usize, 5usize, 7usize, 144usize, 3usize, 148usize];
const FN_307_CALLEES: &[usize] = &[0usize, 8usize, 2usize, 0usize, 9usize, 144usize, 0usize, 179usize, 8usize, 16usize, 145usize, 4usize, 7usize, 71usize, 4usize, 2usize, 148usize, 3usize, 4usize];
const FN_308_CALLEES: &[usize] = &[0usize, 16usize, 144usize, 3usize, 168usize, 169usize, 8usize, 8usize, 13usize, 23usize, 4usize, 72usize, 109usize, 102usize, 4usize, 0usize, 148usize];
const FN_309_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 109usize, 144usize, 102usize, 118usize, 145usize, 13usize, 8usize, 23usize, 3usize, 148usize, 3usize, 9usize, 24usize, 141usize, 0usize];
const FN_310_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 144usize, 0usize, 179usize, 0usize, 71usize];
const FN_311_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 144usize, 0usize, 179usize, 0usize, 16usize];
const FN_312_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_312_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 59usize, 159usize, 8usize, 13usize, 0usize, 142usize, 1usize, 179usize];
const FN_313_GLOBALS: &[usize] = &[25usize];
const FN_313_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 13usize, 0usize, 59usize, 142usize, 0usize, 144usize, 0usize, 1usize, 3usize, 16usize];
const FN_314_GLOBALS: &[usize] = &[25usize];
const FN_314_CALLEES: &[usize] = &[0usize, 16usize, 8usize, 0usize, 59usize, 142usize, 0usize, 13usize, 2usize, 144usize, 0usize, 159usize, 16usize, 3usize, 3usize, 4usize, 148usize];
const FN_315_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 9usize, 144usize, 0usize, 179usize, 0usize, 8usize, 17usize, 145usize, 3usize, 3usize];
const FN_316_GLOBALS: &[usize] = &[25usize];
const FN_316_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 0usize, 59usize, 142usize, 0usize, 13usize, 144usize, 0usize, 17usize, 3usize, 5usize, 3usize, 9usize, 159usize];
const FN_317_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_317_CALLEES: &[usize] = &[0usize, 16usize, 8usize, 0usize, 59usize, 142usize, 0usize, 13usize, 2usize, 144usize, 0usize, 159usize, 108usize, 16usize, 3usize, 61usize, 109usize, 148usize];
const FN_318_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 144usize, 0usize, 179usize, 17usize, 3usize, 9usize, 3usize, 8usize, 2usize, 0usize, 0usize, 16usize, 5usize, 8usize, 4usize, 148usize];
const FN_319_CALLEES: &[usize] = &[0usize, 8usize, 2usize, 9usize, 144usize, 0usize, 179usize, 0usize, 5usize, 8usize, 0usize, 8usize, 15usize, 145usize, 125usize, 16usize, 3usize, 3usize, 16usize, 1usize, 4usize, 2usize, 3usize, 148usize];
const FN_320_CALLEES: &[usize] = &[0usize, 16usize, 8usize, 8usize, 2usize, 9usize, 1usize, 145usize, 144usize, 3usize, 148usize, 4usize];
const FN_321_CALLEES: &[usize] = &[0usize, 114usize, 8usize, 4usize, 144usize, 0usize, 179usize, 1usize, 145usize, 150usize, 2usize, 8usize, 0usize, 15usize, 9usize, 0usize, 5usize, 8usize, 1usize, 127usize, 18usize, 4usize, 112usize, 113usize, 3usize, 2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 8usize, 4usize, 144usize, 0usize, 179usize, 16usize, 3usize, 5usize, 8usize, 4usize, 148usize, 13usize];
const FN_323_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 16usize, 144usize, 3usize, 3usize, 4usize, 148usize];
const FN_324_CALLEES: &[usize] = &[0usize, 8usize, 5usize, 16usize, 4usize, 8usize, 9usize, 24usize, 144usize, 13usize, 1usize, 168usize, 169usize, 2usize, 145usize, 1usize, 0usize, 148usize];
const FN_325_CALLEES: &[usize] = &[0usize, 16usize, 8usize, 13usize, 8usize, 2usize, 9usize, 144usize, 0usize, 179usize, 0usize, 5usize, 8usize, 15usize, 125usize, 111usize, 145usize, 9usize, 24usize, 110usize, 0usize, 3usize, 4usize, 148usize];
const FN_326_CALLEES: &[usize] = &[0usize, 125usize, 126usize, 145usize, 144usize, 8usize, 4usize, 16usize, 1usize, 72usize, 0usize, 71usize, 113usize, 116usize, 169usize, 171usize, 7usize, 0usize, 179usize, 5usize, 0usize, 132usize, 133usize, 3usize, 148usize, 130usize, 13usize, 134usize, 4usize, 127usize];
const FN_327_CALLEES: &[usize] = &[0usize, 144usize, 3usize, 145usize, 72usize, 0usize, 71usize, 113usize, 117usize, 169usize, 15usize, 8usize, 4usize];
const FN_328_CALLEES: &[usize] = &[0usize, 144usize, 141usize, 7usize, 4usize, 28usize, 4usize, 183usize, 2usize, 27usize, 148usize, 8usize, 13usize, 1usize, 1usize];
const FN_329_CALLEES: &[usize] = &[0usize, 71usize, 144usize, 5usize, 7usize, 2usize, 131usize, 5usize, 148usize, 7usize];
const FN_330_CALLEES: &[usize] = &[0usize, 112usize];
const FN_331_CALLEES: &[usize] = &[0usize, 128usize, 145usize, 144usize, 16usize, 1usize, 133usize, 114usize, 134usize, 3usize, 132usize, 9usize, 8usize, 24usize, 0usize, 126usize, 7usize, 72usize, 128usize, 125usize, 5usize, 169usize, 171usize, 0usize, 7usize, 5usize, 132usize, 148usize, 8usize, 4usize, 137usize, 25usize, 17usize, 23usize, 129usize, 26usize, 2usize, 0usize, 4usize, 14usize, 0usize, 7usize, 153usize, 136usize, 27usize, 13usize, 112usize, 127usize, 137usize, 1usize, 111usize, 135usize, 4usize];
const FN_332_GLOBALS: &[usize] = &[24usize];
const FN_332_CALLEES: &[usize] = &[0usize, 16usize, 144usize, 3usize, 59usize, 159usize, 73usize, 9usize, 8usize, 24usize, 142usize, 0usize, 145usize, 148usize, 8usize, 3usize, 71usize, 113usize, 72usize, 0usize, 4usize, 117usize, 169usize, 171usize, 120usize, 122usize, 0usize, 179usize, 4usize, 116usize, 110usize];
const FN_333_CALLEES: &[usize] = &[0usize, 16usize, 144usize, 3usize, 109usize, 4usize, 179usize, 148usize];
const FN_334_CALLEES: &[usize] = &[0usize, 136usize, 145usize, 122usize, 63usize, 11usize];
const FN_335_GLOBALS: &[usize] = &[32usize, 25usize];
const FN_335_CALLEES: &[usize] = &[0usize, 0usize, 2usize, 8usize, 9usize, 144usize, 111usize, 0usize, 4usize, 145usize, 0usize, 179usize, 11usize, 142usize, 7usize, 114usize, 4usize, 71usize, 2usize, 16usize, 3usize, 5usize, 8usize, 4usize, 148usize, 12usize, 119usize, 8usize, 23usize, 4usize, 118usize, 122usize, 121usize, 142usize, 169usize, 120usize, 112usize, 10usize, 124usize, 2usize, 59usize, 8usize, 130usize, 11usize, 9usize, 133usize, 1usize];
const FN_336_GLOBALS: &[usize] = &[25usize, 24usize, 31usize, 27usize];
const FN_336_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 142usize, 0usize, 159usize, 74usize, 145usize, 61usize, 75usize, 71usize, 113usize, 5usize, 2usize];
const FN_337_CALLEES: &[usize] = &[0usize, 144usize, 121usize, 169usize, 5usize];
const FN_338_GLOBALS: &[usize] = &[24usize, 29usize, 26usize];
const FN_338_CALLEES: &[usize] = &[0usize, 8usize, 7usize, 6usize, 59usize, 159usize, 4usize, 61usize, 0usize, 71usize, 3usize, 2usize, 16usize, 22usize, 7usize];
const FN_339_CALLEES: &[usize] = &[0usize, 144usize, 16usize, 2usize];
const FN_340_CALLEES: &[usize] = &[0usize, 144usize, 16usize, 8usize, 3usize, 0usize, 148usize];
const FN_341_CALLEES: &[usize] = &[0usize, 3usize, 8usize, 8usize, 23usize, 144usize, 112usize];
const FN_342_CALLEES: &[usize] = &[0usize, 3usize, 8usize, 8usize, 23usize, 144usize, 112usize, 0usize, 16usize, 4usize, 3usize, 148usize, 9usize, 1usize];
const FN_343_CALLEES: &[usize] = &[0usize, 114usize, 8usize, 0usize, 16usize, 4usize, 3usize, 148usize];
const FN_344_GLOBALS: &[usize] = &[25usize];
const FN_344_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 142usize, 1usize];
const FN_345_CALLEES: &[usize] = &[0usize, 145usize, 111usize];
const FN_346_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 1usize, 133usize, 3usize, 148usize, 8usize, 23usize, 144usize, 17usize, 7usize, 145usize, 111usize, 114usize, 135usize, 132usize, 0usize, 0usize];
const FN_347_CALLEES: &[usize] = &[0usize, 8usize, 16usize, 4usize, 1usize, 133usize, 134usize, 132usize, 145usize, 3usize, 148usize, 144usize];
const FN_348_CALLEES: &[usize] = &[0usize, 130usize, 16usize, 145usize, 132usize, 129usize, 4usize, 148usize];
const FN_349_GLOBALS: &[usize] = &[24usize];
const FN_349_CALLEES: &[usize] = &[0usize, 59usize, 159usize, 61usize, 71usize, 113usize];
const FN_350_GLOBALS: &[usize] = &[27usize, 28usize];
const FN_350_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_351_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_351_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 0usize, 59usize, 142usize, 0usize, 13usize, 2usize, 144usize, 0usize, 159usize, 108usize, 61usize, 109usize];
const FN_352_GLOBALS: &[usize] = &[25usize];
const FN_352_CALLEES: &[usize] = &[0usize, 120usize, 145usize, 144usize, 1usize, 16usize, 72usize, 118usize, 132usize, 133usize, 0usize, 71usize, 113usize, 116usize, 169usize, 171usize, 8usize, 7usize, 0usize, 59usize, 159usize, 1usize, 123usize, 3usize, 148usize, 4usize, 13usize, 124usize, 123usize, 131usize];
const FN_353_GLOBALS: &[usize] = &[25usize];
const FN_353_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 59usize, 142usize, 0usize, 13usize, 2usize, 144usize, 0usize];
const FN_354_CALLEES: &[usize] = &[0usize, 8usize, 8usize, 5usize, 7usize, 144usize, 184usize, 145usize, 1usize];
const FN_355_CALLEES: &[usize] = &[0usize, 16usize, 144usize, 3usize, 72usize, 179usize, 148usize, 63usize, 82usize, 184usize, 110usize, 8usize, 9usize, 5usize, 7usize, 64usize, 70usize, 145usize];
const FN_356_CALLEES: &[usize] = &[0usize, 171usize, 144usize, 145usize, 64usize, 110usize];
const FN_357_CALLEES: &[usize] = &[0usize, 82usize, 144usize, 184usize, 110usize, 8usize, 9usize, 5usize, 7usize, 64usize, 70usize, 145usize];
const FN_358_CALLEES: &[usize] = &[0usize, 144usize, 102usize, 63usize, 8usize, 0usize, 7usize, 5usize, 148usize, 139usize];
const FN_359_CALLEES: &[usize] = &[0usize, 106usize, 108usize, 105usize, 144usize];
const FN_360_CALLEES: &[usize] = &[144usize];
const FN_374_CALLEES: &[usize] = &[4usize];
const FN_409_CALLEES: &[usize] = &[4usize];
const FN_419_CALLEES: &[usize] = &[144usize];
const FN_421_CALLEES: &[usize] = &[144usize];
const FN_425_CALLEES: &[usize] = &[144usize];
const FN_429_CALLEES: &[usize] = &[153usize, 154usize];
const FN_435_CALLEES: &[usize] = &[144usize];
const FN_444_CALLEES: &[usize] = &[144usize];
const FN_455_CALLEES: &[usize] = &[144usize];
const FN_456_CALLEES: &[usize] = &[144usize];
const FN_459_CALLEES: &[usize] = &[144usize];
const FN_461_CALLEES: &[usize] = &[144usize];
const FN_464_CALLEES: &[usize] = &[144usize];
const FN_466_CALLEES: &[usize] = &[144usize];
const FN_467_CALLEES: &[usize] = &[179usize];
const FN_468_CALLEES: &[usize] = &[4usize];
const FN_469_CALLEES: &[usize] = &[178usize];
const FN_470_CALLEES: &[usize] = &[144usize];
const FN_473_CALLEES: &[usize] = &[144usize];
const FN_477_CALLEES: &[usize] = &[144usize];
const FN_478_CALLEES: &[usize] = &[144usize];
const FN_480_CALLEES: &[usize] = &[144usize];
const FN_483_CALLEES: &[usize] = &[144usize];
const FN_487_CALLEES: &[usize] = &[0usize, 144usize, 143usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_f77171cd28fa, step: None, globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_c49c989592dc, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_bab0d1b080b7, step: None, globals: &[], callees: FN_323_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_519b89ba973a, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_053e14b3b6fa, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_053e14b3b6fa_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_55a5ea01de85, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_2da2564ba1a8, step: None, globals: &[], callees: FN_308_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2575dab4464c, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_a12139947488, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_dc9a19c7cc73, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_2f179b64fece, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_b1a84a497a57, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_fca7f1d75c45, step: None, globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_f68940b61c82, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_f23c7d543055, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_3cd7b19815c3, step: None, globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_9bd4b842f08b, step: Some(ctb_wasm_sub_85899_92792_6::ChunkFns::f_9bd4b842f08b_step), globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_62ae803dfa47, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_6960cfdca8f4, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_6960cfdca8f4_step), globals: &[], callees: FN_358_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_9c76a2592ad1, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cc1f4320ad2b, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f3436189a48, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d525914873d9, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69dfafaa3e98, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cd530265b1d6, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cd530265b1d6_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_12e6e450bd4f, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_537c9be479f8, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4e7c496cb694, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c51edd93354f, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9663f9a026bd, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0da42f8f8995, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0da42f8f8995, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9782f055a527, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73941fddd647, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6be2424636c6, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cc94ea0b07a, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65771b00fae0, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c06aa065d7fb, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e20e58a9b56e, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff_step), globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_376a2c9a1981, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5c247a65eb22, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2157b05d0cf5, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a88477485f0e, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d3479f39fe98, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_35f6dd36a552, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_e633140ffeba, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_acba832c74f2, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a_step), globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_364b1dbaee10, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_544a7d6baff6, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_017a9975513b, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f_step), globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697_step), globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869_step), globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8b65e7f8efcf, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_05d695297584, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e43f43288c7a, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0cc895eb398f, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cc9f3ba29873, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445_step), globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_154f40bc80cb, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_aed1277777ab, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_d6cc1d5589e7, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_4c2feb8f489f, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_807cbdd2f62d, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4_step), globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_f23dab7ea901, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_3052073549fa, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_9942c61e080d, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_9db9df36c032, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_01870c64f7e3, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_b1c29b7d44f2, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_8f27a7869e10, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_b1c29b7d44f2, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_8c6bc93e86b0, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_193489602924, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_5309a1140d38, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_5309a1140d38_step), globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_c7bb436d635d, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_96ce7c9017ae, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_a455a0035872, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_1a3cbbd586f8, step: Some(ctb_wasm_sub_85899_92792_1::ChunkFns::f_1a3cbbd586f8_step), globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_fd2b1eb2952d, step: Some(ctb_wasm_sub_85899_92792_2::ChunkFns::f_fd2b1eb2952d_step), globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_99f15ca185a0, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_0fccedf63951, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_1fa8bd227afc, step: Some(ctb_wasm_sub_85899_92792_1::ChunkFns::f_1fa8bd227afc_step), globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_6c8f594b6d41, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_8dad89e13d65, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_13719e3ad324, step: None, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_6c1b9b2a1dda, step: Some(ctb_wasm_sub_85899_92792_4::ChunkFns::f_6c1b9b2a1dda_step), globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_0ed108367617, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fb0eff161a9b, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_5f50824c497e, step: Some(ctb_wasm_sub_85899_92792_5::ChunkFns::f_5f50824c497e_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_bd8d46fa653f, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_8f27a7869e10, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_4913c8afd386, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_b160aa8a98ad, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_40382894501b, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7018130b957d, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e7fd681cc06, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2cdce2d07fd3, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3b12fc430d05, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e14bccc43fda, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2bb9498651a4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_09fe1e6a6bcf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0f1d4d9c6614, step: None, globals: &[], callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_01e089db3564, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4ee73c7c3de5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a0ddc7cfae8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cbd30f314254, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0260e27561b7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_50a8aa929a4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7c60ad4fd591, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_415dac53efde, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_84f8257a4c66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_469_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_1384c6a496fd, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_473_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_099770479295, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_875f59036c9b, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_d496764a35f5, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_456_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_459_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_464_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_ed54f7825cd0, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_4::ChunkFns::f_0580b73fd058, step: None, globals: &[], callees: FN_319_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_11b966fab84f, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3981f37ee472, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_c107dfac37a8, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_d8783e405e70, step: None, globals: &[], callees: FN_275_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_9035b3351932, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_02e645d39828, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_a2441953b607, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_858d8dde2c96, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_203089cbfcbf, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_efece056ac16, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_461_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_466_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_09e9e891e326, step: None, globals: &[], callees: FN_198_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a78a7a894ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2dfdce0dec87, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_08da0b621310, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf44407c8113, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2df7788a6161, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_874dd732753d, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_5da02dfc3ba7, step: None, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_7f33aae77021, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_27b0516750d4, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ca6b739815a3, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_54e5332ccf08, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_36102cdeae01, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_1fead0a107bc, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_fd68c93cfe8b, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_a0a65ba26e1c, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_a424eae9d55a, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_8f424faf24d9, step: Some(ctb_wasm_sub_85899_92792_1::ChunkFns::f_8f424faf24d9_step), globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_fec7ea1d0a85, step: None, globals: &[], callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_480_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5d068ec32d21, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b2cc7dbce0a7, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_9a4b7f8a2fbe, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_378ecb64168d, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_478_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf7fca72e536, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0de72da6e707, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7d5da43ea591, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6f42153fd4a7, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_648567787d83, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8342713476ac, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_dd8cba544858, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e818defb9d7c, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_99ed01acf87b, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b00d8845b39a, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43be9eb84c8c, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23_step), globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_670a7cc0317f, step: None, globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f7ade99a13ff, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_1aa85230c927, step: None, globals: &[], callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3ac861ef9474, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf84e007e359, step: None, globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6a2528be13, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f_step), globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f0c4f145627, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1fa6376f396a, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c_step), globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cbcfba845ae5, step: None, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f3b2432207b6, step: None, globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_628a91205acb, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368_step), globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65d9fe9a59f8, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6b4a44e24877, step: None, globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69644f3d49cb, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6ba7aca443fe, step: None, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0beae9795c32, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_830ab139f5ce, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_67bf45b4cf26, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_04249f4a045a, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_eebab286deb8, step: None, globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb00f38725f0, step: None, globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_320175889d27, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3a1d7e4c52ec, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3d5aa464eb, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_701eadfc44a2, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_a294f40fa218, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_1076fdfe8126, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_d7bd38c49ec7, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_339514fd3c2e, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_393cddf89b3f, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_caa684e787f4, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_1aa85230c927, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_a59e866643ca, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_00f1879de3d7, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_a0d6b01f4f06, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_a0d6b01f4f06_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_c46a87745081, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_e82c6d172df2, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_510621578cea, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_0d8563d47944, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_56a81e017210, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_cc5f1d53d3dc, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ac4c27735bed, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_5d16fa869676, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_5d16fa869676_step), globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_291dc3288e9d, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ed6d85324bea, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_ed6d85324bea_step), globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_9d3f2cae5cb5, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_9d3f2cae5cb5_step), globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_72b0c1874e82, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_9827a0b6c5bf, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_9827a0b6c5bf_step), globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_e6d343ba6883, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_e6d343ba6883_step), globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_b4ca9bb8026e, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_25f8f6eaa5d1, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_25f8f6eaa5d1_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_c429004dce19, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_c429004dce19_step), globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_155d3f0a98ca, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_3b654f6587b4, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_1f99962fced9, step: Some(ctb_wasm_sub_85899_92792::ChunkFns::f_1f99962fced9_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ddf2a5359b8b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_44d5d22c68f0, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_0bc81c381122, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_cb94665654c3, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_ce4b526f4aaf, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_092da10f2023, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_b4d2a60f1c09, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_8c4cf2bc60ef, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_48e9221a4807, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_128e7a110311, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_bd0775b29a98, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_f3525a38dd5d, step: Some(ctb_wasm_sub_85899_92792_5::ChunkFns::f_f3525a38dd5d_step), globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_36f533d95525, step: None, globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_8dee1d807b10, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_fd3cdc8a2687, step: None, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_643beb7260b2, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_e7feccd8f898, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_6ca08229b082, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_5d3a95a1b538, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_c66d8dd0ca43, step: None, globals: &[], callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_6a5fed7bb7fc, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_00c36a2e7769, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f2f8239a0335, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_23f95d7e0f1b, step: Some(ctb_wasm_sub_85899_92792_2::ChunkFns::f_23f95d7e0f1b_step), globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_0facd4e309da, step: None, globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e5aa08de2e1, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e5aa08de2e1_step), globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_4bba168edf79, step: None, globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_302f30b0d1b2, step: None, globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_665387c7da41, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_aa45b5c014ac, step: Some(ctb_wasm_sub_85899_92792_6::ChunkFns::f_aa45b5c014ac_step), globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e208ae20a6ad, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_757b7335fd39, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59becd7aa267, step: None, globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_6fdfe6a8ac3e, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_71db92f83d00, step: Some(ctb_wasm_sub_85899_92792_2::ChunkFns::f_71db92f83d00_step), globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b0d149022f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1bd693fbca57, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2e094e29f669, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_470_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f89cc13f486e, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_2ceabe230da9, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_43096567d7c2, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_06000aab5bb4, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b5f67b4d34f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_650d2dcfa171, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0109d1e70e2e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ea0e2f37f9be, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_db654497aa66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3273f57b5dbb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_39d533c81bb8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_30250a46708a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_16cfe89e68ec, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_911072cb2118, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_73858123711b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_88306156d19e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_483_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_82d4622b7870, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fef8878682fd, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_409dbcdd7d21, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f94216847da2, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f704b5f5a7d7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ae6554e80190, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7f921a2e0bae, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c7facfd4f1b, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f79c1b16319d, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471_step), globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a2cbc6a6adf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7b290094a1d0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a63145a4e81, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_455_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_477_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6ded545170db, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_3c736a285f03, step: None, globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_5::ChunkFns::f_1c32407458aa, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_487_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_37f0cebc4b71, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (1116720u128, [0x8c, 0x3d, 0x07, 0x62, 0xe9, 0x8b, 0x83, 0x94, 0xeb, 0x21, 0x78, 0xf1, 0x05, 0x40, 0xe6, 0xd8, 0xce, 0x07, 0x12, 0xff, 0x2b, 0x83, 0xc2, 0x7b, 0xe1, 0x27, 0x73, 0xe2, 0x69, 0xea, 0xc0, 0xea]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_92792/2608@l8589993914",
    accounting_version: 2u32,
    wasm_sha256: [0xb1, 0x05, 0xd5, 0x41, 0x5b, 0xd8, 0x72, 0xc3, 0x34, 0x9d, 0x79, 0x3d, 0x1e, 0x45, 0x0b, 0x6d, 0x45, 0x52, 0xc2, 0x99, 0xe8, 0x29, 0x3e, 0x60, 0x66, 0x43, 0x67, 0xb1, 0x45, 0x3d, 0x72, 0xa7],
    entry_func_name: "step",
    has_start_func: false,
    initial_memory_pages: 1usize,
    initial_table_elements: 0usize,
    static_data_end: 0usize,
    num_memories: 1usize,
    num_tables: 0usize,
    graph_targets: GRAPH_TARGETS,
};


fn instantiate_substitute() -> Box<dyn WasmSubstituteInstance> {
    let g0: i32 = 0i32;
    let g1: i32 = 0i32;
    let g2: i32 = 0i32;
    let g3: i32 = 0i32;
    let g4: i32 = 0i32;
    let g5: i32 = 0i32;
    let g6: i32 = 0i32;
    let g7: i32 = 0i32;
    let g8: i32 = 0i32;
    let g9: i32 = 0i32;
    let g10: i32 = 0i32;
    let g11: i32 = 0i32;
    let g12: i32 = 0i32;
    let g13: i32 = 0i32;
    let g14: i32 = 0i32;
    let g15: i32 = 0i32;
    let g16: i32 = 0i32;
    let g17: i32 = 0i32;
    let g18: i32 = 0i32;
    let g19: i32 = 0i32;
    let g20: i32 = 0i32;
    let g21: i32 = 0i32;
    let g22: i32 = 0i32;
    let g23: i32 = 0i32;
    let g24: i32 = 0i32;
    let g25: i32 = 0i32;
    let g26: i32 = 0i32;
    let g27: i32 = 0i32;
    let g28: i32 = 0i32;
    let g29: i32 = 0i32;
    let g30: i32 = 0i32;
    let g31: i32 = 0i32;
    let g32: i32 = 0i32;
    let g33: i32 = 256i32;
    let memories = vec![
        WasmLinearMemory::new(1u32, None),
    ];
    let tables = vec![
    ];
    let passive_data: Vec<Option<&'static [u8]>> = vec![
    ];
    let passive_elems: Vec<Option<&'static [Option<u32>]>> = vec![
    ];
    let mut vm = SubstituteVm::new(memories, tables, passive_data, passive_elems);
    vm.heap_ptr = g33;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32];
    Box::new(SubstituteInstance { vm })
}

impl WasmSubstituteInstance for SubstituteInstance {
    fn meta(&self) -> SubstituteModuleMeta {
        MODULE_META
    }

    fn vm(&self) -> &SubstituteVm {
        &self.vm
    }

    fn vm_mut(&mut self) -> &mut SubstituteVm {
        &mut self.vm
    }

    fn exported_memory_index(&self) -> Option<usize> {
        Some(0usize)
    }

    fn exported_global_i32(&self, name: &str) -> Option<i32> {
        match name {
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__c_23" => self.vm.globals_i32.get(24usize).copied(),
            "__c_24" => self.vm.globals_i32.get(25usize).copied(),
            "__c_25" => self.vm.globals_i32.get(26usize).copied(),
            "__c_26" => self.vm.globals_i32.get(27usize).copied(),
            "__c_27" => self.vm.globals_i32.get(28usize).copied(),
            "__c_28" => self.vm.globals_i32.get(29usize).copied(),
            "__c_29" => self.vm.globals_i32.get(30usize).copied(),
            "__c_30" => self.vm.globals_i32.get(31usize).copied(),
            "__c_31" => self.vm.globals_i32.get(32usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            _ => None,
        }
    }

    fn set_heap_ptr(&mut self, val: i32) -> bool {
        self.vm.heap_ptr = val;
        true
    }

    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let _ = (in_ptr, in_len);
        let vm = &mut self.vm;
        vm.enter_call()?;
        vm.begin_fast_epoch();
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 2usize, host);
        vm.end_fast_epoch();
        vm.exit_call();
        res
    }
}

#[must_use]
pub fn descriptor() -> WasmSubstituteDescriptor {
    WasmSubstituteDescriptor {
        meta: MODULE_META,
        instantiate: instantiate_substitute,
    }
}
}

pub mod desc_2 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize];
const FN_0_CALLEES: &[usize] = &[145usize];
const FN_1_CALLEES: &[usize] = &[0usize, 145usize];
const FN_2_CALLEES: &[usize] = &[0usize, 145usize];
const FN_3_CALLEES: &[usize] = &[0usize, 145usize];
const FN_4_CALLEES: &[usize] = &[0usize, 145usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 145usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 145usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 145usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 145usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 145usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 4usize, 145usize];
const FN_12_CALLEES: &[usize] = &[0usize, 140usize];
const FN_13_CALLEES: &[usize] = &[0usize, 140usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 145usize];
const FN_19_CALLEES: &[usize] = &[0usize, 145usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 145usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 140usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 145usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 145usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 145usize];
const FN_29_CALLEES: &[usize] = &[0usize, 145usize];
const FN_30_CALLEES: &[usize] = &[0usize, 145usize];
const FN_31_CALLEES: &[usize] = &[0usize, 145usize];
const FN_32_CALLEES: &[usize] = &[0usize, 145usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 141usize, 0usize, 145usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 141usize, 1usize, 145usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 145usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 145usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 141usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 141usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 142usize];
const FN_40_CALLEES: &[usize] = &[0usize, 142usize];
const FN_41_CALLEES: &[usize] = &[0usize, 142usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 141usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 145usize, 141usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 140usize, 145usize, 2usize, 146usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 143usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 145usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 145usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize];
const FN_56_CALLEES: &[usize] = &[0usize, 145usize];
const FN_57_CALLEES: &[usize] = &[0usize, 145usize];
const FN_58_CALLEES: &[usize] = &[0usize, 0usize];
const FN_59_CALLEES: &[usize] = &[0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 145usize];
const FN_61_CALLEES: &[usize] = &[0usize, 2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 145usize];
const FN_63_CALLEES: &[usize] = &[0usize, 145usize];
const FN_64_CALLEES: &[usize] = &[0usize, 145usize];
const FN_65_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_65_CALLEES: &[usize] = &[0usize, 12usize, 145usize];
const FN_66_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 14usize, 145usize, 13usize];
const FN_67_GLOBALS: &[usize] = &[1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 145usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 20usize, 145usize, 11usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 145usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 8usize, 145usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 145usize];
const FN_72_CALLEES: &[usize] = &[0usize, 144usize];
const FN_73_CALLEES: &[usize] = &[0usize, 144usize];
const FN_74_CALLEES: &[usize] = &[0usize];
const FN_75_CALLEES: &[usize] = &[0usize, 40usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_81_GLOBALS: &[usize] = &[15usize];
const FN_81_CALLEES: &[usize] = &[0usize, 45usize];
const FN_82_GLOBALS: &[usize] = &[8usize];
const FN_82_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_83_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_83_CALLEES: &[usize] = &[0usize, 144usize, 145usize, 25usize];
const FN_84_CALLEES: &[usize] = &[0usize, 44usize];
const FN_85_CALLEES: &[usize] = &[0usize, 45usize];
const FN_86_GLOBALS: &[usize] = &[15usize];
const FN_86_CALLEES: &[usize] = &[0usize, 144usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_87_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_87_CALLEES: &[usize] = &[0usize, 144usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_88_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 145usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 145usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 145usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 144usize, 145usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_92_CALLEES: &[usize] = &[0usize, 144usize, 145usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 145usize, 44usize, 45usize];
const FN_94_CALLEES: &[usize] = &[0usize, 145usize];
const FN_95_CALLEES: &[usize] = &[0usize, 145usize];
const FN_96_CALLEES: &[usize] = &[0usize, 145usize];
const FN_97_CALLEES: &[usize] = &[0usize, 145usize];
const FN_98_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_98_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 19usize, 12usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 141usize, 1usize, 2usize];
const FN_100_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_103_GLOBALS: &[usize] = &[18usize];
const FN_103_CALLEES: &[usize] = &[0usize, 144usize];
const FN_104_CALLEES: &[usize] = &[0usize, 27usize];
const FN_105_CALLEES: &[usize] = &[0usize, 51usize];
const FN_106_CALLEES: &[usize] = &[0usize, 52usize];
const FN_107_CALLEES: &[usize] = &[0usize, 53usize];
const FN_108_CALLEES: &[usize] = &[0usize, 54usize];
const FN_109_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_110_CALLEES: &[usize] = &[0usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 56usize];
const FN_112_CALLEES: &[usize] = &[0usize, 60usize];
const FN_113_CALLEES: &[usize] = &[0usize, 61usize];
const FN_114_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 6usize];
const FN_115_GLOBALS: &[usize] = &[20usize];
const FN_115_CALLEES: &[usize] = &[0usize, 34usize, 145usize];
const FN_116_CALLEES: &[usize] = &[0usize];
const FN_117_GLOBALS: &[usize] = &[20usize];
const FN_117_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 145usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 145usize];
const FN_119_CALLEES: &[usize] = &[0usize, 36usize];
const FN_120_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 145usize, 71usize];
const FN_121_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_123_CALLEES: &[usize] = &[0usize, 5usize];
const FN_124_GLOBALS: &[usize] = &[8usize];
const FN_124_CALLEES: &[usize] = &[0usize, 145usize, 19usize, 1usize, 0usize];
const FN_125_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 145usize, 41usize];
const FN_126_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_126_CALLEES: &[usize] = &[0usize, 41usize, 145usize, 0usize, 140usize, 18usize, 27usize];
const FN_127_GLOBALS: &[usize] = &[1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 2usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 3usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 4usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 43usize, 145usize, 20usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 145usize, 21usize];
const FN_132_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 20usize, 1usize, 8usize, 0usize, 0usize, 1usize, 147usize, 71usize];
const FN_133_CALLEES: &[usize] = &[0usize, 2usize, 19usize];
const FN_134_CALLEES: &[usize] = &[0usize, 73usize, 148usize];
const FN_135_CALLEES: &[usize] = &[0usize, 145usize];
const FN_136_CALLEES: &[usize] = &[0usize, 145usize];
const FN_137_CALLEES: &[usize] = &[0usize, 74usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_GLOBALS: &[usize] = &[20usize];
const FN_141_CALLEES: &[usize] = &[0usize, 35usize, 145usize];
const FN_142_CALLEES: &[usize] = &[0usize, 145usize];
const FN_143_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 19usize, 8usize, 1usize, 0usize, 147usize];
const FN_144_CALLEES: &[usize] = &[0usize, 12usize, 19usize, 1usize, 2usize, 8usize, 1usize, 147usize, 34usize];
const FN_145_CALLEES: &[usize] = &[0usize, 145usize, 1usize, 21usize, 19usize, 20usize, 0usize, 8usize, 0usize, 0usize, 147usize, 34usize];
const FN_146_GLOBALS: &[usize] = &[20usize];
const FN_146_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_147_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_148_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_149_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 19usize];
const FN_150_CALLEES: &[usize] = &[0usize, 73usize, 145usize, 19usize, 21usize, 2usize, 1usize, 8usize, 0usize, 147usize, 34usize, 1usize, 141usize, 0usize, 0usize, 147usize, 20usize, 148usize, 87usize];
const FN_151_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_151_CALLEES: &[usize] = &[0usize, 35usize, 145usize, 88usize, 71usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 145usize, 88usize, 71usize];
const FN_153_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 145usize];
const FN_154_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_155_CALLEES: &[usize] = &[0usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize, 35usize];
const FN_160_CALLEES: &[usize] = &[0usize, 89usize];
const FN_161_CALLEES: &[usize] = &[0usize, 90usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 91usize];
const FN_164_CALLEES: &[usize] = &[0usize, 145usize];
const FN_165_CALLEES: &[usize] = &[0usize, 145usize];
const FN_166_CALLEES: &[usize] = &[0usize, 0usize];
const FN_167_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_169_CALLEES: &[usize] = &[0usize, 145usize];
const FN_170_CALLEES: &[usize] = &[0usize, 54usize];
const FN_171_CALLEES: &[usize] = &[0usize];
const FN_172_GLOBALS: &[usize] = &[23usize];
const FN_172_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_173_CALLEES: &[usize] = &[0usize];
const FN_174_GLOBALS: &[usize] = &[23usize];
const FN_174_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_175_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 141usize, 142usize, 1usize];
const FN_176_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 149usize, 0usize, 141usize, 142usize, 53usize, 9usize, 20usize, 149usize, 150usize];
const FN_177_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 0usize, 147usize];
const FN_178_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 147usize];
const FN_179_CALLEES: &[usize] = &[0usize, 3usize, 145usize, 22usize, 151usize, 1usize, 152usize, 153usize, 154usize, 0usize, 19usize, 17usize, 149usize, 142usize, 2usize, 52usize, 1usize];
const FN_180_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 22usize, 151usize, 145usize, 3usize, 155usize, 156usize, 153usize, 1usize, 0usize, 147usize];
const FN_181_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 145usize];
const FN_182_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 145usize];
const FN_183_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 22usize, 56usize, 59usize, 60usize, 147usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 147usize];
const FN_185_GLOBALS: &[usize] = &[8usize];
const FN_185_CALLEES: &[usize] = &[0usize, 140usize, 54usize, 55usize, 145usize, 13usize, 3usize, 12usize, 8usize, 142usize, 1usize, 20usize, 2usize, 20usize, 147usize];
const FN_186_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 22usize, 154usize, 142usize, 150usize, 2usize, 147usize];
const FN_189_CALLEES: &[usize] = &[0usize, 59usize];
const FN_190_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 1usize];
const FN_191_CALLEES: &[usize] = &[0usize, 23usize, 68usize, 0usize];
const FN_192_CALLEES: &[usize] = &[0usize, 3usize, 145usize, 23usize, 59usize, 1usize];
const FN_193_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 145usize, 7usize, 1usize, 147usize, 9usize, 2usize];
const FN_194_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 145usize, 23usize, 59usize, 13usize, 147usize, 3usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 145usize, 23usize, 59usize, 60usize, 61usize, 7usize, 147usize, 141usize, 149usize, 2usize];
const FN_196_GLOBALS: &[usize] = &[8usize];
const FN_196_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 145usize, 19usize, 0usize, 17usize];
const FN_197_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 145usize, 1usize, 5usize, 69usize, 7usize, 147usize, 141usize, 149usize, 150usize, 154usize, 2usize];
const FN_198_CALLEES: &[usize] = &[0usize, 22usize, 151usize, 152usize, 153usize, 154usize];
const FN_199_CALLEES: &[usize] = &[0usize, 145usize, 7usize, 157usize, 7usize, 22usize, 5usize, 0usize, 147usize];
const FN_200_CALLEES: &[usize] = &[0usize, 53usize];
const FN_201_CALLEES: &[usize] = &[0usize, 23usize, 145usize, 3usize];
const FN_202_CALLEES: &[usize] = &[0usize, 8usize, 145usize];
const FN_203_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 23usize, 3usize, 1usize, 147usize, 2usize, 8usize, 158usize];
const FN_204_CALLEES: &[usize] = &[0usize, 145usize, 2usize, 0usize, 1usize, 13usize, 4usize, 23usize, 147usize];
const FN_205_CALLEES: &[usize] = &[0usize, 52usize];
const FN_206_CALLEES: &[usize] = &[0usize];
const FN_207_CALLEES: &[usize] = &[0usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_CALLEES: &[usize] = &[0usize, 59usize];
const FN_210_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 59usize, 76usize, 2usize, 0usize, 0usize, 0usize, 145usize];
const FN_211_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 1usize, 0usize, 8usize];
const FN_212_GLOBALS: &[usize] = &[5usize];
const FN_212_CALLEES: &[usize] = &[0usize, 13usize, 23usize, 59usize, 1usize, 145usize, 3usize, 147usize];
const FN_213_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 54usize, 3usize, 147usize];
const FN_214_CALLEES: &[usize] = &[0usize, 13usize, 23usize, 59usize, 1usize, 8usize, 3usize, 8usize, 145usize, 147usize];
const FN_215_CALLEES: &[usize] = &[0usize, 23usize, 1usize, 13usize, 4usize, 147usize];
const FN_216_CALLEES: &[usize] = &[0usize, 79usize, 13usize, 2usize, 1usize, 3usize, 147usize, 1usize, 8usize, 160usize, 145usize];
const FN_217_CALLEES: &[usize] = &[0usize, 104usize];
const FN_218_CALLEES: &[usize] = &[0usize, 77usize];
const FN_219_GLOBALS: &[usize] = &[5usize];
const FN_219_CALLEES: &[usize] = &[0usize, 63usize, 150usize, 64usize, 145usize];
const FN_220_CALLEES: &[usize] = &[0usize, 150usize];
const FN_221_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 3usize, 3usize, 14usize];
const FN_222_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 3usize];
const FN_223_CALLEES: &[usize] = &[0usize, 83usize, 145usize];
const FN_224_CALLEES: &[usize] = &[0usize, 83usize, 145usize];
const FN_225_CALLEES: &[usize] = &[0usize, 83usize, 145usize];
const FN_226_CALLEES: &[usize] = &[0usize, 83usize, 145usize];
const FN_227_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 145usize];
const FN_228_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 72usize];
const FN_229_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 72usize];
const FN_230_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 72usize];
const FN_231_CALLEES: &[usize] = &[0usize, 145usize, 7usize, 71usize, 2usize, 4usize, 14usize, 15usize, 13usize];
const FN_232_CALLEES: &[usize] = &[0usize, 145usize, 7usize, 71usize, 5usize, 3usize, 14usize, 3usize, 0usize, 8usize];
const FN_233_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 23usize, 72usize, 3usize, 147usize];
const FN_234_CALLEES: &[usize] = &[0usize, 145usize, 140usize, 72usize, 13usize, 4usize, 28usize, 13usize, 3usize, 27usize, 147usize, 93usize];
const FN_235_CALLEES: &[usize] = &[0usize, 145usize, 72usize, 13usize, 0usize, 3usize, 147usize, 93usize];
const FN_236_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 71usize, 140usize, 9usize, 4usize, 3usize];
const FN_237_CALLEES: &[usize] = &[0usize, 77usize, 145usize, 96usize];
const FN_238_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 94usize, 161usize, 78usize];
const FN_239_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 71usize, 140usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_240_CALLEES: &[usize] = &[0usize, 77usize, 145usize, 99usize];
const FN_241_CALLEES: &[usize] = &[0usize, 83usize, 145usize, 95usize, 161usize, 0usize, 94usize, 78usize];
const FN_242_CALLEES: &[usize] = &[0usize, 145usize];
const FN_243_CALLEES: &[usize] = &[0usize];
const FN_244_CALLEES: &[usize] = &[0usize];
const FN_245_CALLEES: &[usize] = &[0usize, 63usize];
const FN_246_CALLEES: &[usize] = &[0usize, 64usize, 145usize];
const FN_247_CALLEES: &[usize] = &[0usize];
const FN_248_CALLEES: &[usize] = &[0usize, 155usize, 156usize, 152usize];
const FN_249_CALLEES: &[usize] = &[0usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_CALLEES: &[usize] = &[0usize, 104usize, 134usize, 103usize];
const FN_252_GLOBALS: &[usize] = &[26usize];
const FN_252_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 3usize, 147usize];
const FN_253_CALLEES: &[usize] = &[0usize, 23usize, 145usize];
const FN_254_CALLEES: &[usize] = &[0usize, 22usize, 145usize];
const FN_255_CALLEES: &[usize] = &[0usize, 13usize, 90usize, 3usize, 147usize];
const FN_256_CALLEES: &[usize] = &[0usize, 109usize, 13usize, 145usize, 3usize, 159usize, 147usize];
const FN_257_CALLEES: &[usize] = &[0usize, 145usize, 110usize];
const FN_258_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize];
const FN_259_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize];
const FN_260_CALLEES: &[usize] = &[0usize, 1usize, 153usize];
const FN_261_CALLEES: &[usize] = &[0usize, 140usize];
const FN_262_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 147usize];
const FN_263_CALLEES: &[usize] = &[0usize, 111usize];
const FN_264_GLOBALS: &[usize] = &[27usize, 28usize];
const FN_264_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_265_GLOBALS: &[usize] = &[25usize];
const FN_265_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_266_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 145usize];
const FN_267_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 145usize, 4usize, 4usize, 2usize, 147usize, 1usize, 152usize, 7usize, 111usize, 107usize];
const FN_268_CALLEES: &[usize] = &[0usize, 145usize, 110usize, 0usize, 159usize, 4usize, 13usize, 3usize, 147usize];
const FN_269_GLOBALS: &[usize] = &[25usize];
const FN_269_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_270_GLOBALS: &[usize] = &[24usize, 30usize];
const FN_270_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_271_GLOBALS: &[usize] = &[25usize];
const FN_271_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_272_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 110usize, 71usize, 113usize];
const FN_273_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 145usize, 159usize, 3usize, 147usize];
const FN_274_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize];
const FN_275_CALLEES: &[usize] = &[0usize, 23usize, 145usize, 110usize];
const FN_276_CALLEES: &[usize] = &[0usize, 23usize, 145usize, 13usize, 4usize, 3usize, 147usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 145usize, 103usize, 81usize, 110usize, 104usize, 112usize, 0usize];
const FN_278_CALLEES: &[usize] = &[0usize, 145usize, 115usize, 0usize, 159usize, 110usize, 71usize];
const FN_279_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 72usize, 159usize, 147usize, 115usize, 0usize, 4usize, 110usize];
const FN_280_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_280_CALLEES: &[usize] = &[0usize, 139usize, 145usize, 13usize, 0usize, 59usize, 3usize, 138usize, 71usize, 112usize, 116usize, 152usize, 117usize, 4usize, 107usize, 116usize, 147usize];
const FN_281_CALLEES: &[usize] = &[0usize, 116usize, 153usize, 145usize, 2usize];
const FN_282_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 3usize, 4usize, 147usize, 115usize, 0usize, 159usize, 110usize, 71usize];
const FN_283_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 1usize, 4usize, 147usize, 115usize, 0usize, 159usize, 110usize, 71usize, 13usize];
const FN_284_CALLEES: &[usize] = &[0usize, 145usize, 72usize, 0usize];
const FN_285_CALLEES: &[usize] = &[0usize, 0usize, 145usize];
const FN_286_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 72usize, 3usize, 147usize];
const FN_287_CALLEES: &[usize] = &[0usize, 113usize, 116usize, 152usize, 145usize, 0usize, 159usize, 72usize, 0usize, 0usize];
const FN_288_CALLEES: &[usize] = &[0usize, 159usize, 145usize, 71usize, 13usize, 3usize, 24usize, 72usize, 0usize, 140usize, 3usize, 119usize, 113usize, 117usize, 152usize, 0usize, 118usize];
const FN_289_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 24usize, 145usize, 72usize, 0usize, 140usize, 3usize, 119usize, 113usize, 117usize, 152usize, 0usize, 118usize, 159usize, 147usize];
const FN_290_GLOBALS: &[usize] = &[25usize];
const FN_290_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 118usize];
const FN_291_GLOBALS: &[usize] = &[25usize];
const FN_291_CALLEES: &[usize] = &[0usize, 114usize, 0usize, 59usize];
const FN_292_GLOBALS: &[usize] = &[24usize];
const FN_292_CALLEES: &[usize] = &[0usize, 59usize];
const FN_293_CALLEES: &[usize] = &[0usize, 145usize, 3usize, 119usize, 71usize, 113usize, 116usize, 152usize, 140usize, 2usize, 121usize];
const FN_294_CALLEES: &[usize] = &[0usize, 71usize, 112usize, 145usize, 113usize, 3usize, 119usize, 113usize, 138usize, 152usize, 141usize, 64usize, 110usize, 136usize, 2usize, 121usize, 120usize, 122usize, 0usize, 159usize];
const FN_295_CALLEES: &[usize] = &[0usize, 145usize, 6usize];
const FN_296_GLOBALS: &[usize] = &[25usize];
const FN_296_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 8usize, 145usize];
const FN_297_GLOBALS: &[usize] = &[25usize, 24usize, 31usize, 27usize];
const FN_297_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 3usize, 74usize, 71usize, 112usize, 145usize, 110usize, 121usize, 142usize, 152usize, 113usize, 14usize, 4usize, 61usize, 75usize, 113usize, 116usize, 153usize, 2usize, 5usize, 2usize, 147usize];
const FN_298_CALLEES: &[usize] = &[0usize, 135usize, 145usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 2usize, 4usize, 0usize, 113usize, 117usize, 152usize, 115usize, 3usize, 0usize, 159usize, 11usize];
const FN_300_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 3usize, 125usize];
const FN_301_CALLEES: &[usize] = &[0usize, 145usize, 72usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 24usize, 145usize, 2usize, 1usize, 147usize];
const FN_303_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 71usize, 24usize, 140usize, 3usize, 72usize, 23usize, 113usize, 116usize, 152usize, 153usize, 0usize, 159usize, 147usize];
const FN_304_CALLEES: &[usize] = &[0usize, 145usize, 120usize, 13usize, 14usize, 3usize, 0usize, 24usize, 140usize, 71usize, 147usize, 1usize, 123usize, 124usize, 123usize, 131usize, 152usize, 112usize, 4usize, 23usize];
const FN_305_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 23usize, 145usize, 5usize, 147usize];
const FN_306_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 152usize, 7usize, 145usize, 3usize, 147usize];
const FN_307_CALLEES: &[usize] = &[0usize, 2usize, 145usize, 0usize, 159usize, 13usize, 4usize, 7usize, 71usize, 4usize, 2usize, 147usize, 3usize];
const FN_308_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 151usize, 152usize, 23usize, 4usize, 72usize, 109usize, 102usize, 4usize, 147usize];
const FN_309_CALLEES: &[usize] = &[0usize, 13usize, 109usize, 145usize, 102usize, 118usize, 23usize, 3usize, 147usize, 3usize, 24usize, 140usize];
const FN_310_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 71usize];
const FN_311_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 16usize];
const FN_312_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_312_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 159usize];
const FN_313_GLOBALS: &[usize] = &[25usize];
const FN_313_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 145usize, 0usize, 3usize, 16usize];
const FN_314_GLOBALS: &[usize] = &[25usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 145usize, 0usize, 16usize, 3usize, 3usize, 4usize, 147usize];
const FN_315_CALLEES: &[usize] = &[0usize, 2usize, 145usize, 0usize, 159usize, 17usize, 3usize, 3usize];
const FN_316_GLOBALS: &[usize] = &[25usize];
const FN_316_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 145usize, 0usize, 17usize, 3usize, 5usize, 3usize];
const FN_317_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_317_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 145usize, 0usize, 108usize, 16usize, 3usize, 61usize, 109usize, 147usize];
const FN_318_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 17usize, 3usize, 3usize, 2usize, 0usize, 13usize, 8usize, 4usize, 147usize];
const FN_319_CALLEES: &[usize] = &[0usize, 2usize, 145usize, 0usize, 159usize, 0usize, 8usize, 15usize, 125usize, 13usize, 3usize, 3usize, 16usize, 4usize, 2usize, 3usize, 147usize];
const FN_320_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 145usize, 3usize, 147usize];
const FN_321_CALLEES: &[usize] = &[0usize, 114usize, 145usize, 0usize, 159usize, 1usize, 2usize, 15usize, 0usize, 8usize, 127usize, 18usize, 4usize, 112usize, 113usize, 3usize, 2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 13usize, 3usize, 8usize, 4usize, 147usize];
const FN_323_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 3usize, 4usize, 147usize];
const FN_324_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 24usize, 145usize, 151usize, 152usize, 2usize, 1usize, 147usize];
const FN_325_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 145usize, 0usize, 159usize, 0usize, 8usize, 15usize, 125usize, 111usize, 24usize, 110usize, 3usize, 4usize, 147usize];
const FN_326_CALLEES: &[usize] = &[0usize, 125usize, 126usize, 145usize, 13usize, 1usize, 72usize, 0usize, 71usize, 113usize, 116usize, 152usize, 153usize, 0usize, 159usize, 5usize, 0usize, 132usize, 133usize, 3usize, 147usize, 130usize, 134usize, 4usize, 127usize];
const FN_327_CALLEES: &[usize] = &[0usize, 145usize, 3usize, 72usize, 0usize, 71usize, 113usize, 117usize, 152usize, 15usize];
const FN_328_CALLEES: &[usize] = &[0usize, 145usize, 140usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 147usize, 1usize];
const FN_329_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 5usize, 7usize, 2usize, 131usize, 5usize, 147usize, 7usize];
const FN_330_CALLEES: &[usize] = &[0usize, 112usize];
const FN_331_CALLEES: &[usize] = &[0usize, 128usize, 145usize, 13usize, 1usize, 133usize, 114usize, 134usize, 3usize, 132usize, 24usize, 126usize, 7usize, 72usize, 128usize, 125usize, 5usize, 152usize, 153usize, 0usize, 7usize, 5usize, 132usize, 147usize, 137usize, 25usize, 14usize, 23usize, 129usize, 26usize, 2usize, 0usize, 4usize, 4usize, 0usize, 136usize, 27usize, 112usize, 127usize, 137usize, 1usize, 111usize, 135usize, 4usize];
const FN_332_GLOBALS: &[usize] = &[24usize];
const FN_332_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 59usize, 73usize, 24usize, 147usize, 3usize, 71usize, 113usize, 72usize, 0usize, 117usize, 152usize, 153usize, 120usize, 122usize, 0usize, 159usize, 4usize, 116usize, 110usize];
const FN_333_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 109usize, 4usize, 159usize, 147usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 143usize];
const FN_335_GLOBALS: &[usize] = &[32usize, 25usize];
const FN_335_CALLEES: &[usize] = &[0usize, 0usize, 2usize, 145usize, 111usize, 0usize, 4usize, 159usize, 11usize, 114usize, 71usize, 2usize, 13usize, 3usize, 8usize, 4usize, 147usize, 12usize, 119usize, 23usize, 4usize, 118usize, 122usize, 121usize, 142usize, 152usize, 120usize, 112usize, 10usize, 124usize, 2usize, 59usize, 8usize, 130usize, 11usize, 9usize, 133usize, 12usize, 13usize];
const FN_336_GLOBALS: &[usize] = &[25usize, 24usize, 31usize, 27usize];
const FN_336_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 74usize, 61usize, 75usize, 71usize, 113usize, 5usize, 2usize];
const FN_337_CALLEES: &[usize] = &[0usize, 145usize, 121usize, 152usize, 5usize];
const FN_338_GLOBALS: &[usize] = &[24usize, 29usize, 26usize];
const FN_338_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 3usize, 2usize, 16usize, 22usize];
const FN_339_CALLEES: &[usize] = &[0usize, 145usize, 16usize, 2usize];
const FN_340_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 3usize, 147usize];
const FN_341_CALLEES: &[usize] = &[0usize, 3usize, 23usize, 145usize, 112usize];
const FN_342_CALLEES: &[usize] = &[0usize, 3usize, 23usize, 145usize, 112usize, 13usize, 4usize, 3usize, 147usize, 1usize];
const FN_343_CALLEES: &[usize] = &[0usize, 114usize, 13usize, 4usize, 3usize, 147usize];
const FN_344_GLOBALS: &[usize] = &[25usize];
const FN_344_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_345_CALLEES: &[usize] = &[0usize, 111usize];
const FN_346_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 133usize, 3usize, 147usize, 23usize, 145usize, 14usize, 111usize, 114usize, 135usize, 132usize, 0usize];
const FN_347_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 133usize, 134usize, 132usize, 3usize, 147usize, 145usize];
const FN_348_CALLEES: &[usize] = &[0usize, 130usize, 13usize, 132usize, 129usize, 4usize, 147usize];
const FN_349_GLOBALS: &[usize] = &[24usize];
const FN_349_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 113usize];
const FN_350_GLOBALS: &[usize] = &[27usize, 28usize];
const FN_350_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_351_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_351_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 145usize, 0usize, 108usize, 61usize, 109usize];
const FN_352_GLOBALS: &[usize] = &[25usize];
const FN_352_CALLEES: &[usize] = &[0usize, 120usize, 145usize, 1usize, 13usize, 72usize, 118usize, 132usize, 133usize, 0usize, 71usize, 113usize, 116usize, 152usize, 153usize, 0usize, 59usize, 1usize, 123usize, 3usize, 147usize, 124usize, 123usize, 131usize];
const FN_353_GLOBALS: &[usize] = &[25usize];
const FN_353_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 145usize, 0usize];
const FN_354_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 162usize];
const FN_355_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 72usize, 159usize, 147usize, 63usize, 82usize, 162usize, 110usize, 7usize, 64usize, 70usize];
const FN_356_CALLEES: &[usize] = &[0usize, 153usize, 145usize, 64usize, 110usize];
const FN_357_CALLEES: &[usize] = &[0usize, 12usize, 143usize];
const FN_358_CALLEES: &[usize] = &[0usize, 82usize, 145usize, 162usize, 110usize, 7usize, 64usize, 70usize];
const FN_359_CALLEES: &[usize] = &[0usize, 145usize, 64usize, 110usize];
const FN_360_CALLEES: &[usize] = &[0usize, 145usize, 102usize, 63usize, 7usize, 5usize, 147usize, 139usize];
const FN_361_CALLEES: &[usize] = &[0usize, 136usize, 122usize, 145usize, 63usize, 12usize];
const FN_362_CALLEES: &[usize] = &[0usize, 106usize, 108usize, 105usize, 145usize];
const FN_363_CALLEES: &[usize] = &[145usize];
const FN_385_CALLEES: &[usize] = &[145usize];
const FN_386_CALLEES: &[usize] = &[145usize];
const FN_389_CALLEES: &[usize] = &[145usize];
const FN_392_CALLEES: &[usize] = &[146usize];
const FN_394_CALLEES: &[usize] = &[145usize];
const FN_397_CALLEES: &[usize] = &[145usize];
const FN_406_CALLEES: &[usize] = &[145usize];
const FN_407_CALLEES: &[usize] = &[145usize];
const FN_410_CALLEES: &[usize] = &[145usize];
const FN_412_CALLEES: &[usize] = &[145usize];
const FN_414_CALLEES: &[usize] = &[145usize];
const FN_415_CALLEES: &[usize] = &[145usize];
const FN_416_CALLEES: &[usize] = &[159usize];
const FN_418_CALLEES: &[usize] = &[158usize];
const FN_419_CALLEES: &[usize] = &[145usize];
const FN_421_CALLEES: &[usize] = &[145usize];
const FN_424_CALLEES: &[usize] = &[145usize];
const FN_425_CALLEES: &[usize] = &[145usize];
const FN_427_CALLEES: &[usize] = &[145usize];
const FN_430_CALLEES: &[usize] = &[145usize];
const FN_434_CALLEES: &[usize] = &[0usize, 145usize, 144usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_73b22c86974f, step: None, globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8b1879040661, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f322e9d48b53, step: None, globals: &[], callees: FN_323_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_aae20f87b9e1, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d888033f3f6e, step: None, globals: &[], callees: FN_308_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_54ae92acd7b4, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_16bd58876bd1, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_98a73c65b3ec, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8d15cf5738bb, step: None, globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fca6a0b6ce17, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d54405ca7f25, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_e8510d5f1150, step: None, globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_9c33bf677977, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea_step), globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_361_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8596aa9f009f, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fe209c5586cd, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2aaeae48a362, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_922803e8dfe8, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3804ae0acb15, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b0e7b74973a2, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05e1f60998d4, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8adec88d2a0e, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_30e5d26495ad, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e0bfecc4511c, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c37e22d5ea9, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5a859c017e0a, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_73cf63cf5de4, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8efe510c511d, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7ac76c637f62, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9a6b12bb05fb, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_989ecb741d5a, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ef0210c05b15, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_b833a93f6e03, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_6b514a5ef125, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60_step), globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_479c389a72ee, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_c06952c00bac, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_2eb67990b5d1, step: None, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181_step), globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_98ad1027b6cf, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_e5e266eea04b, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_6c8a1c3df591, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_653f4790895f, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_773fe50b5b26, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_ff9b01edaef7, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_c012487b593c, step: None, globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_414_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_956d6f3dcc81, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ea0ab680c7cd, step: None, globals: &[], callees: FN_319_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a76883250b4e, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e304a1f22f36, step: None, globals: &[], callees: FN_275_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_783d1454743e, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ae9409bd26fc, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_570c08eb9cbc, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3735255d0a27, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_198_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_167630576857, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_84d4570a52b5, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d270031700ca, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f31bc0eb602c, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32ce52164137, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_a7eaab79b88b, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_6cb2ec14e701, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_5dd7b8014a2d, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_db416c5557c5, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_45337339ce72, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fbb25452354f, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_001f4118f1df, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18_step), globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f95b1a847a80, step: None, globals: &[], callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_20ff12211aa5, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bec55bd6845c, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_425_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1eeea372d6b1, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a5b67704aaef, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_66006b659e6a, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3e24d6682e9c, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d138fcd4188e, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e496e861a778, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_43a93d340228, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_92fe54de52f3, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7c50f761e7a0, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0165bc20e83f, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2a5a8902b3f5, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9dddb3681d3, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_541c00244dce, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_541c00244dce_step), globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_c767fa04848e, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_3219266306c2, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_3219266306c2_step), globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0b3c6368c0de, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_0b3c6368c0de_step), globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0883221743ac, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f421848d31f9, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_f421848d31f9_step), globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_595e50ea54fe, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_595e50ea54fe_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0d3a3ebf223b, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e897de20b721, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4182f7698bfd, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7e56b8999f70, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400_step), globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_0e29d9c9aef6, step: None, globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ecaafb90cd9f, step: None, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_108f16cb088f, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_7a9967c0887e, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_9935e3da7590, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bee9cbbe507f, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_3b06666e1c75, step: None, globals: &[], callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_e88298083e10, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_4f56dd360f45, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_419c1a3b749d, step: None, globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_04531d293696, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_04531d293696_step), globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_3c745fa9157c, step: None, globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_957b733432c1, step: None, globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d0076618766f, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_29730114ec2d, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_419_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9c7ce9c1b410, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_2c3943b5dfda, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_430_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_745423f1f88b, step: None, globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_434_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_37f0cebc4b71, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (1116720u128, [0x1f, 0x3c, 0xc9, 0x5a, 0xfb, 0xf9, 0x78, 0x9d, 0x6a, 0xfe, 0xe5, 0x6e, 0x67, 0x47, 0xf8, 0xf7, 0x70, 0xb5, 0x8f, 0xe4, 0x66, 0x81, 0x00, 0x84, 0x9d, 0x96, 0x48, 0x70, 0xfd, 0x0c, 0x49, 0x66]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_92792/2608@l8589994023",
    accounting_version: 2u32,
    wasm_sha256: [0x5d, 0x76, 0xa7, 0x42, 0x97, 0x28, 0x89, 0x2c, 0x95, 0x7f, 0x68, 0x65, 0x3a, 0xbb, 0x39, 0x6f, 0xcd, 0xc9, 0x2d, 0x9b, 0xc6, 0x5b, 0x66, 0x96, 0x8b, 0x46, 0x28, 0xbd, 0x78, 0xa0, 0x9e, 0x88],
    entry_func_name: "step",
    has_start_func: false,
    initial_memory_pages: 1usize,
    initial_table_elements: 0usize,
    static_data_end: 0usize,
    num_memories: 1usize,
    num_tables: 0usize,
    graph_targets: GRAPH_TARGETS,
};


fn instantiate_substitute() -> Box<dyn WasmSubstituteInstance> {
    let g0: i32 = 0i32;
    let g1: i32 = 0i32;
    let g2: i32 = 0i32;
    let g3: i32 = 0i32;
    let g4: i32 = 0i32;
    let g5: i32 = 0i32;
    let g6: i32 = 0i32;
    let g7: i32 = 0i32;
    let g8: i32 = 0i32;
    let g9: i32 = 0i32;
    let g10: i32 = 0i32;
    let g11: i32 = 0i32;
    let g12: i32 = 0i32;
    let g13: i32 = 0i32;
    let g14: i32 = 0i32;
    let g15: i32 = 0i32;
    let g16: i32 = 0i32;
    let g17: i32 = 0i32;
    let g18: i32 = 0i32;
    let g19: i32 = 0i32;
    let g20: i32 = 0i32;
    let g21: i32 = 0i32;
    let g22: i32 = 0i32;
    let g23: i32 = 0i32;
    let g24: i32 = 0i32;
    let g25: i32 = 0i32;
    let g26: i32 = 0i32;
    let g27: i32 = 0i32;
    let g28: i32 = 0i32;
    let g29: i32 = 0i32;
    let g30: i32 = 0i32;
    let g31: i32 = 0i32;
    let g32: i32 = 0i32;
    let g33: i32 = 256i32;
    let memories = vec![
        WasmLinearMemory::new(1u32, None),
    ];
    let tables = vec![
    ];
    let passive_data: Vec<Option<&'static [u8]>> = vec![
    ];
    let passive_elems: Vec<Option<&'static [Option<u32>]>> = vec![
    ];
    let mut vm = SubstituteVm::new(memories, tables, passive_data, passive_elems);
    vm.heap_ptr = g33;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32];
    Box::new(SubstituteInstance { vm })
}

impl WasmSubstituteInstance for SubstituteInstance {
    fn meta(&self) -> SubstituteModuleMeta {
        MODULE_META
    }

    fn vm(&self) -> &SubstituteVm {
        &self.vm
    }

    fn vm_mut(&mut self) -> &mut SubstituteVm {
        &mut self.vm
    }

    fn exported_memory_index(&self) -> Option<usize> {
        Some(0usize)
    }

    fn exported_global_i32(&self, name: &str) -> Option<i32> {
        match name {
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__c_23" => self.vm.globals_i32.get(24usize).copied(),
            "__c_24" => self.vm.globals_i32.get(25usize).copied(),
            "__c_25" => self.vm.globals_i32.get(26usize).copied(),
            "__c_26" => self.vm.globals_i32.get(27usize).copied(),
            "__c_27" => self.vm.globals_i32.get(28usize).copied(),
            "__c_28" => self.vm.globals_i32.get(29usize).copied(),
            "__c_29" => self.vm.globals_i32.get(30usize).copied(),
            "__c_30" => self.vm.globals_i32.get(31usize).copied(),
            "__c_31" => self.vm.globals_i32.get(32usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            _ => None,
        }
    }

    fn set_heap_ptr(&mut self, val: i32) -> bool {
        self.vm.heap_ptr = val;
        true
    }

    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let _ = (in_ptr, in_len);
        let vm = &mut self.vm;
        vm.enter_call()?;
        vm.begin_fast_epoch();
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 2usize, host);
        vm.end_fast_epoch();
        vm.exit_call();
        res
    }
}

#[must_use]
pub fn descriptor() -> WasmSubstituteDescriptor {
    WasmSubstituteDescriptor {
        meta: MODULE_META,
        instantiate: instantiate_substitute,
    }
}
}

pub mod desc_3 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize];
const FN_0_CALLEES: &[usize] = &[145usize];
const FN_1_CALLEES: &[usize] = &[0usize, 145usize];
const FN_2_CALLEES: &[usize] = &[0usize, 145usize];
const FN_3_CALLEES: &[usize] = &[0usize, 145usize];
const FN_4_CALLEES: &[usize] = &[0usize, 145usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 145usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 145usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 145usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 145usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 145usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 145usize];
const FN_12_CALLEES: &[usize] = &[0usize, 140usize];
const FN_13_CALLEES: &[usize] = &[0usize, 140usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 145usize];
const FN_19_CALLEES: &[usize] = &[0usize, 145usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 145usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 140usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 145usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 145usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 145usize];
const FN_29_CALLEES: &[usize] = &[0usize, 145usize];
const FN_30_CALLEES: &[usize] = &[0usize, 145usize];
const FN_31_CALLEES: &[usize] = &[0usize, 145usize];
const FN_32_CALLEES: &[usize] = &[0usize, 145usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 141usize, 0usize, 145usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 141usize, 1usize, 145usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 145usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 145usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 141usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 141usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 142usize];
const FN_40_CALLEES: &[usize] = &[0usize, 142usize];
const FN_41_CALLEES: &[usize] = &[0usize, 142usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 141usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 145usize, 141usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 140usize, 145usize, 2usize, 146usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 143usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 145usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 145usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize];
const FN_56_CALLEES: &[usize] = &[0usize];
const FN_57_CALLEES: &[usize] = &[0usize, 145usize];
const FN_58_CALLEES: &[usize] = &[0usize, 145usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 145usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 145usize];
const FN_64_CALLEES: &[usize] = &[0usize, 145usize];
const FN_65_CALLEES: &[usize] = &[0usize, 145usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 145usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 145usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 145usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 145usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 145usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 145usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 145usize];
const FN_73_CALLEES: &[usize] = &[0usize, 144usize];
const FN_74_CALLEES: &[usize] = &[0usize, 144usize];
const FN_75_CALLEES: &[usize] = &[0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_81_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_82_GLOBALS: &[usize] = &[15usize];
const FN_82_CALLEES: &[usize] = &[0usize, 45usize];
const FN_83_GLOBALS: &[usize] = &[8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_84_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 144usize, 145usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 144usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 144usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 145usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 145usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 145usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 144usize, 145usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 144usize, 145usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 145usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 145usize];
const FN_96_CALLEES: &[usize] = &[0usize, 145usize];
const FN_97_CALLEES: &[usize] = &[0usize, 145usize];
const FN_98_CALLEES: &[usize] = &[0usize, 145usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 141usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 144usize];
const FN_105_CALLEES: &[usize] = &[0usize, 27usize];
const FN_106_CALLEES: &[usize] = &[0usize, 51usize];
const FN_107_CALLEES: &[usize] = &[0usize, 52usize];
const FN_108_CALLEES: &[usize] = &[0usize, 53usize];
const FN_109_CALLEES: &[usize] = &[0usize, 54usize];
const FN_110_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 55usize];
const FN_112_CALLEES: &[usize] = &[0usize, 56usize];
const FN_113_CALLEES: &[usize] = &[0usize, 60usize];
const FN_114_CALLEES: &[usize] = &[0usize, 61usize];
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 6usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 145usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 145usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 145usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 145usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 145usize, 19usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 145usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 145usize, 0usize, 140usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 145usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 145usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 20usize, 1usize, 8usize, 0usize, 0usize, 1usize, 147usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 19usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 148usize];
const FN_136_CALLEES: &[usize] = &[0usize, 145usize];
const FN_137_CALLEES: &[usize] = &[0usize, 145usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 145usize];
const FN_143_CALLEES: &[usize] = &[0usize, 145usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 19usize, 8usize, 1usize, 0usize, 147usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 19usize, 1usize, 2usize, 8usize, 1usize, 147usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 145usize, 1usize, 21usize, 19usize, 20usize, 0usize, 8usize, 0usize, 0usize, 147usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 19usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 145usize, 19usize, 21usize, 2usize, 1usize, 8usize, 0usize, 147usize, 34usize, 1usize, 141usize, 0usize, 0usize, 147usize, 20usize, 148usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 145usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 145usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 145usize];
const FN_155_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_CALLEES: &[usize] = &[0usize, 35usize];
const FN_161_CALLEES: &[usize] = &[0usize, 89usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_CALLEES: &[usize] = &[0usize, 91usize];
const FN_165_CALLEES: &[usize] = &[0usize, 145usize];
const FN_166_CALLEES: &[usize] = &[0usize, 145usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_170_CALLEES: &[usize] = &[0usize, 145usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 141usize, 142usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 149usize, 0usize, 141usize, 142usize, 53usize, 9usize, 20usize, 149usize, 150usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 147usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 147usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 145usize, 22usize, 151usize, 1usize, 152usize, 153usize, 154usize, 0usize, 19usize, 17usize, 149usize, 142usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 22usize, 151usize, 145usize, 3usize, 155usize, 156usize, 153usize, 1usize, 0usize, 147usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 145usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 145usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 22usize, 56usize, 59usize, 60usize, 147usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 147usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 140usize, 54usize, 55usize, 145usize, 13usize, 3usize, 12usize, 8usize, 142usize, 1usize, 20usize, 2usize, 20usize, 147usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 22usize, 154usize, 142usize, 150usize, 2usize, 147usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 23usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 145usize, 23usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 145usize, 7usize, 1usize, 147usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 145usize, 23usize, 59usize, 13usize, 147usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 145usize, 23usize, 59usize, 60usize, 61usize, 7usize, 147usize, 141usize, 149usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 145usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 145usize, 1usize, 5usize, 69usize, 7usize, 147usize, 141usize, 149usize, 150usize, 154usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 22usize, 151usize, 152usize, 153usize, 154usize];
const FN_200_CALLEES: &[usize] = &[0usize, 145usize, 7usize, 157usize, 7usize, 22usize, 5usize, 0usize, 147usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 23usize, 145usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 8usize, 145usize];
const FN_204_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 23usize, 3usize, 1usize, 147usize, 2usize, 8usize, 158usize];
const FN_205_CALLEES: &[usize] = &[0usize, 145usize, 2usize, 0usize, 1usize, 13usize, 4usize, 23usize, 147usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_CALLEES: &[usize] = &[0usize, 59usize];
const FN_211_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 59usize, 76usize, 2usize, 0usize, 0usize, 1usize, 145usize];
const FN_212_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 1usize, 1usize, 8usize];
const FN_213_GLOBALS: &[usize] = &[5usize];
const FN_213_CALLEES: &[usize] = &[0usize, 13usize, 23usize, 59usize, 1usize, 145usize, 3usize, 147usize];
const FN_214_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 54usize, 3usize, 147usize];
const FN_215_CALLEES: &[usize] = &[0usize, 13usize, 23usize, 59usize, 1usize, 8usize, 3usize, 8usize, 145usize, 147usize];
const FN_216_CALLEES: &[usize] = &[0usize, 23usize, 1usize, 13usize, 4usize, 147usize];
const FN_217_CALLEES: &[usize] = &[0usize, 79usize, 13usize, 2usize, 1usize, 3usize, 147usize, 1usize, 8usize, 160usize, 145usize];
const FN_218_CALLEES: &[usize] = &[0usize, 104usize];
const FN_219_CALLEES: &[usize] = &[0usize, 77usize];
const FN_220_GLOBALS: &[usize] = &[5usize];
const FN_220_CALLEES: &[usize] = &[0usize, 63usize, 150usize, 64usize, 145usize];
const FN_221_CALLEES: &[usize] = &[0usize, 150usize];
const FN_222_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 3usize, 3usize, 14usize];
const FN_223_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 3usize];
const FN_224_CALLEES: &[usize] = &[0usize, 83usize, 145usize];
const FN_225_CALLEES: &[usize] = &[0usize, 83usize, 145usize];
const FN_226_CALLEES: &[usize] = &[0usize, 83usize, 145usize];
const FN_227_CALLEES: &[usize] = &[0usize, 83usize, 145usize];
const FN_228_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 145usize];
const FN_229_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 72usize];
const FN_230_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 72usize];
const FN_231_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 72usize];
const FN_232_CALLEES: &[usize] = &[0usize, 145usize, 7usize, 71usize, 2usize, 4usize, 14usize, 15usize, 13usize];
const FN_233_CALLEES: &[usize] = &[0usize, 145usize, 7usize, 71usize, 5usize, 3usize, 14usize, 3usize, 0usize, 8usize];
const FN_234_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 23usize, 72usize, 3usize, 147usize];
const FN_235_CALLEES: &[usize] = &[0usize, 145usize, 140usize, 72usize, 13usize, 4usize, 28usize, 13usize, 3usize, 27usize, 147usize, 93usize];
const FN_236_CALLEES: &[usize] = &[0usize, 145usize, 72usize, 13usize, 0usize, 3usize, 147usize, 93usize];
const FN_237_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 71usize, 140usize, 9usize, 4usize, 3usize];
const FN_238_CALLEES: &[usize] = &[0usize, 77usize, 145usize, 96usize];
const FN_239_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 94usize, 161usize, 78usize];
const FN_240_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 71usize, 140usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_241_CALLEES: &[usize] = &[0usize, 77usize, 145usize, 99usize];
const FN_242_CALLEES: &[usize] = &[0usize, 83usize, 145usize, 95usize, 161usize, 0usize, 94usize, 78usize];
const FN_243_CALLEES: &[usize] = &[0usize, 145usize];
const FN_244_CALLEES: &[usize] = &[0usize];
const FN_245_CALLEES: &[usize] = &[0usize];
const FN_246_CALLEES: &[usize] = &[0usize, 63usize];
const FN_247_CALLEES: &[usize] = &[0usize, 64usize, 145usize];
const FN_248_CALLEES: &[usize] = &[0usize];
const FN_249_CALLEES: &[usize] = &[0usize, 155usize, 156usize, 152usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_CALLEES: &[usize] = &[0usize, 104usize, 134usize, 103usize];
const FN_253_GLOBALS: &[usize] = &[26usize];
const FN_253_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 3usize, 147usize];
const FN_254_CALLEES: &[usize] = &[0usize, 23usize, 145usize];
const FN_255_CALLEES: &[usize] = &[0usize, 22usize, 145usize];
const FN_256_CALLEES: &[usize] = &[0usize, 13usize, 90usize, 3usize, 147usize];
const FN_257_CALLEES: &[usize] = &[0usize, 109usize, 13usize, 145usize, 3usize, 159usize, 147usize];
const FN_258_CALLEES: &[usize] = &[0usize, 145usize, 110usize];
const FN_259_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize];
const FN_260_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 153usize];
const FN_262_CALLEES: &[usize] = &[0usize, 140usize];
const FN_263_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 147usize];
const FN_264_CALLEES: &[usize] = &[0usize, 111usize];
const FN_265_GLOBALS: &[usize] = &[27usize, 28usize];
const FN_265_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_266_GLOBALS: &[usize] = &[25usize];
const FN_266_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_267_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 145usize];
const FN_268_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 145usize, 4usize, 4usize, 2usize, 147usize, 1usize, 152usize, 7usize, 111usize, 107usize];
const FN_269_CALLEES: &[usize] = &[0usize, 145usize, 110usize, 0usize, 159usize, 4usize, 13usize, 3usize, 147usize];
const FN_270_GLOBALS: &[usize] = &[25usize];
const FN_270_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_271_GLOBALS: &[usize] = &[24usize, 30usize];
const FN_271_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_272_GLOBALS: &[usize] = &[25usize];
const FN_272_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_273_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 110usize, 71usize, 113usize];
const FN_274_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 145usize, 159usize, 3usize, 147usize];
const FN_275_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize];
const FN_276_CALLEES: &[usize] = &[0usize, 23usize, 145usize, 110usize];
const FN_277_CALLEES: &[usize] = &[0usize, 23usize, 145usize, 13usize, 4usize, 3usize, 147usize, 1usize];
const FN_278_CALLEES: &[usize] = &[0usize, 3usize, 2usize, 145usize, 103usize, 81usize, 110usize, 104usize, 112usize, 0usize];
const FN_279_CALLEES: &[usize] = &[0usize, 145usize, 115usize, 0usize, 159usize, 110usize, 71usize];
const FN_280_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 72usize, 159usize, 147usize, 115usize, 0usize, 4usize, 110usize];
const FN_281_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_281_CALLEES: &[usize] = &[0usize, 139usize, 145usize, 13usize, 0usize, 59usize, 3usize, 138usize, 71usize, 112usize, 116usize, 152usize, 117usize, 4usize, 107usize, 116usize, 147usize];
const FN_282_CALLEES: &[usize] = &[0usize, 116usize, 153usize, 145usize, 2usize];
const FN_283_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 3usize, 4usize, 147usize, 115usize, 0usize, 159usize, 110usize, 71usize];
const FN_284_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 1usize, 4usize, 147usize, 115usize, 0usize, 159usize, 110usize, 71usize, 13usize];
const FN_285_CALLEES: &[usize] = &[0usize, 145usize, 72usize, 0usize];
const FN_286_CALLEES: &[usize] = &[0usize, 0usize, 145usize];
const FN_287_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 72usize, 3usize, 147usize];
const FN_288_CALLEES: &[usize] = &[0usize, 113usize, 116usize, 152usize, 145usize, 0usize, 159usize, 72usize, 0usize, 0usize];
const FN_289_CALLEES: &[usize] = &[0usize, 159usize, 145usize, 71usize, 13usize, 3usize, 24usize, 72usize, 0usize, 140usize, 3usize, 119usize, 113usize, 117usize, 152usize, 0usize, 118usize];
const FN_290_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 24usize, 145usize, 72usize, 0usize, 140usize, 3usize, 119usize, 113usize, 117usize, 152usize, 0usize, 118usize, 159usize, 147usize];
const FN_291_GLOBALS: &[usize] = &[25usize];
const FN_291_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 118usize];
const FN_292_GLOBALS: &[usize] = &[25usize];
const FN_292_CALLEES: &[usize] = &[0usize, 114usize, 0usize, 59usize];
const FN_293_GLOBALS: &[usize] = &[24usize];
const FN_293_CALLEES: &[usize] = &[0usize, 59usize];
const FN_294_CALLEES: &[usize] = &[0usize, 145usize, 3usize, 119usize, 71usize, 113usize, 116usize, 152usize, 140usize, 2usize, 121usize];
const FN_295_CALLEES: &[usize] = &[0usize, 71usize, 112usize, 145usize, 113usize, 3usize, 119usize, 113usize, 138usize, 152usize, 141usize, 64usize, 110usize, 136usize, 2usize, 121usize, 120usize, 122usize, 0usize, 159usize];
const FN_296_CALLEES: &[usize] = &[0usize, 145usize, 6usize];
const FN_297_GLOBALS: &[usize] = &[25usize];
const FN_297_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 8usize, 145usize];
const FN_298_GLOBALS: &[usize] = &[25usize, 24usize, 31usize, 27usize];
const FN_298_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 3usize, 74usize, 71usize, 112usize, 145usize, 110usize, 121usize, 142usize, 152usize, 113usize, 14usize, 4usize, 61usize, 75usize, 113usize, 116usize, 153usize, 2usize, 5usize, 2usize, 147usize];
const FN_299_CALLEES: &[usize] = &[0usize, 135usize, 145usize, 0usize];
const FN_300_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 2usize, 4usize, 0usize, 113usize, 117usize, 152usize, 115usize, 3usize, 0usize, 159usize, 11usize];
const FN_301_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 3usize, 125usize];
const FN_302_CALLEES: &[usize] = &[0usize, 145usize, 72usize, 0usize];
const FN_303_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 24usize, 145usize, 2usize, 1usize, 147usize];
const FN_304_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 71usize, 24usize, 140usize, 3usize, 72usize, 23usize, 113usize, 116usize, 152usize, 153usize, 0usize, 159usize, 147usize];
const FN_305_CALLEES: &[usize] = &[0usize, 145usize, 120usize, 13usize, 14usize, 3usize, 0usize, 24usize, 140usize, 71usize, 147usize, 1usize, 123usize, 124usize, 123usize, 131usize, 152usize, 112usize, 4usize, 23usize];
const FN_306_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 23usize, 145usize, 5usize, 147usize];
const FN_307_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 152usize, 7usize, 145usize, 3usize, 147usize];
const FN_308_CALLEES: &[usize] = &[0usize, 2usize, 145usize, 0usize, 159usize, 13usize, 4usize, 7usize, 71usize, 4usize, 2usize, 147usize, 3usize];
const FN_309_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 151usize, 152usize, 23usize, 4usize, 72usize, 109usize, 102usize, 4usize, 147usize];
const FN_310_CALLEES: &[usize] = &[0usize, 13usize, 109usize, 145usize, 102usize, 118usize, 23usize, 3usize, 147usize, 3usize, 24usize, 140usize];
const FN_311_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 71usize];
const FN_312_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 16usize];
const FN_313_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_313_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 159usize];
const FN_314_GLOBALS: &[usize] = &[25usize];
const FN_314_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 145usize, 0usize, 3usize, 16usize];
const FN_315_GLOBALS: &[usize] = &[25usize];
const FN_315_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 145usize, 0usize, 16usize, 3usize, 3usize, 4usize, 147usize];
const FN_316_CALLEES: &[usize] = &[0usize, 2usize, 145usize, 0usize, 159usize, 17usize, 3usize, 3usize];
const FN_317_GLOBALS: &[usize] = &[25usize];
const FN_317_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 145usize, 0usize, 17usize, 3usize, 5usize, 3usize];
const FN_318_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_318_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 145usize, 0usize, 108usize, 16usize, 3usize, 61usize, 109usize, 147usize];
const FN_319_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 17usize, 3usize, 3usize, 2usize, 0usize, 13usize, 8usize, 4usize, 147usize];
const FN_320_CALLEES: &[usize] = &[0usize, 2usize, 145usize, 0usize, 159usize, 0usize, 8usize, 15usize, 125usize, 13usize, 3usize, 3usize, 16usize, 4usize, 2usize, 3usize, 147usize];
const FN_321_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 145usize, 3usize, 147usize];
const FN_322_CALLEES: &[usize] = &[0usize, 114usize, 145usize, 0usize, 159usize, 1usize, 2usize, 15usize, 0usize, 8usize, 127usize, 18usize, 4usize, 112usize, 113usize, 3usize, 2usize];
const FN_323_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 13usize, 3usize, 8usize, 4usize, 147usize];
const FN_324_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 3usize, 4usize, 147usize];
const FN_325_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 24usize, 145usize, 151usize, 152usize, 2usize, 1usize, 147usize];
const FN_326_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 145usize, 0usize, 159usize, 0usize, 8usize, 15usize, 125usize, 111usize, 24usize, 110usize, 3usize, 4usize, 147usize];
const FN_327_CALLEES: &[usize] = &[0usize, 125usize, 126usize, 145usize, 13usize, 1usize, 72usize, 0usize, 71usize, 113usize, 116usize, 152usize, 153usize, 0usize, 159usize, 5usize, 0usize, 132usize, 133usize, 3usize, 147usize, 130usize, 134usize, 4usize, 127usize];
const FN_328_CALLEES: &[usize] = &[0usize, 145usize, 3usize, 72usize, 0usize, 71usize, 113usize, 117usize, 152usize, 15usize];
const FN_329_CALLEES: &[usize] = &[0usize, 145usize, 140usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 147usize, 1usize];
const FN_330_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 5usize, 7usize, 2usize, 131usize, 5usize, 147usize, 7usize];
const FN_331_CALLEES: &[usize] = &[0usize, 112usize];
const FN_332_CALLEES: &[usize] = &[0usize, 128usize, 145usize, 13usize, 1usize, 133usize, 114usize, 134usize, 3usize, 132usize, 24usize, 126usize, 7usize, 72usize, 128usize, 125usize, 5usize, 152usize, 153usize, 0usize, 7usize, 5usize, 132usize, 147usize, 137usize, 25usize, 14usize, 23usize, 129usize, 26usize, 2usize, 0usize, 4usize, 4usize, 0usize, 136usize, 27usize, 112usize, 127usize, 137usize, 1usize, 4usize];
const FN_333_GLOBALS: &[usize] = &[24usize];
const FN_333_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 59usize, 73usize, 24usize, 147usize, 3usize, 71usize, 113usize, 72usize, 0usize, 117usize, 152usize, 153usize, 120usize, 122usize, 0usize, 159usize, 4usize, 116usize, 110usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 109usize, 4usize, 159usize, 147usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 143usize];
const FN_336_GLOBALS: &[usize] = &[32usize, 25usize];
const FN_336_CALLEES: &[usize] = &[0usize, 0usize, 2usize, 145usize, 111usize, 0usize, 4usize, 159usize, 11usize, 114usize, 71usize, 2usize, 13usize, 3usize, 8usize, 4usize, 147usize, 12usize, 119usize, 23usize, 4usize, 118usize, 122usize, 121usize, 142usize, 152usize, 120usize, 112usize, 10usize, 124usize, 2usize, 59usize, 8usize, 130usize, 11usize, 9usize, 133usize, 12usize, 13usize];
const FN_337_GLOBALS: &[usize] = &[25usize, 24usize, 31usize, 27usize];
const FN_337_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 74usize, 61usize, 75usize, 71usize, 113usize, 5usize, 2usize];
const FN_338_CALLEES: &[usize] = &[0usize, 145usize, 121usize, 152usize, 5usize];
const FN_339_GLOBALS: &[usize] = &[24usize, 29usize, 26usize];
const FN_339_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 3usize, 2usize, 16usize, 22usize];
const FN_340_CALLEES: &[usize] = &[0usize, 0usize];
const FN_341_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 3usize, 147usize];
const FN_342_CALLEES: &[usize] = &[0usize, 4usize, 23usize, 145usize, 112usize];
const FN_343_CALLEES: &[usize] = &[0usize, 4usize, 23usize, 145usize, 112usize, 13usize, 4usize, 3usize, 147usize, 1usize];
const FN_344_CALLEES: &[usize] = &[0usize, 114usize, 13usize, 4usize, 3usize, 147usize];
const FN_345_GLOBALS: &[usize] = &[25usize];
const FN_345_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_346_CALLEES: &[usize] = &[0usize, 111usize];
const FN_347_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 23usize, 4usize, 24usize, 4usize, 147usize, 1usize, 25usize, 14usize, 111usize, 114usize, 135usize, 26usize, 2usize, 0usize, 140usize];
const FN_348_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 133usize, 134usize, 132usize, 3usize, 147usize, 145usize];
const FN_349_CALLEES: &[usize] = &[0usize, 130usize, 13usize, 132usize, 129usize, 4usize, 147usize];
const FN_350_GLOBALS: &[usize] = &[24usize];
const FN_350_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 113usize];
const FN_351_GLOBALS: &[usize] = &[27usize, 28usize];
const FN_351_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_352_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_352_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 145usize, 0usize, 108usize, 61usize, 109usize];
const FN_353_GLOBALS: &[usize] = &[25usize];
const FN_353_CALLEES: &[usize] = &[0usize, 120usize, 145usize, 1usize, 13usize, 72usize, 118usize, 132usize, 133usize, 0usize, 71usize, 113usize, 116usize, 152usize, 153usize, 0usize, 59usize, 1usize, 123usize, 3usize, 147usize, 124usize, 123usize, 131usize];
const FN_354_GLOBALS: &[usize] = &[25usize];
const FN_354_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 145usize, 0usize];
const FN_355_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 162usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 72usize, 159usize, 147usize, 63usize, 82usize, 162usize, 110usize, 7usize, 64usize, 70usize];
const FN_357_CALLEES: &[usize] = &[0usize, 153usize, 145usize, 64usize, 110usize];
const FN_358_CALLEES: &[usize] = &[0usize, 12usize, 143usize];
const FN_359_CALLEES: &[usize] = &[0usize, 82usize, 145usize, 162usize, 110usize, 7usize, 64usize, 70usize];
const FN_360_CALLEES: &[usize] = &[0usize, 145usize, 64usize, 110usize];
const FN_361_CALLEES: &[usize] = &[0usize, 145usize, 102usize, 63usize, 7usize, 5usize, 147usize, 139usize];
const FN_362_CALLEES: &[usize] = &[0usize, 136usize, 122usize, 145usize, 63usize, 12usize];
const FN_363_CALLEES: &[usize] = &[0usize, 106usize, 108usize, 105usize, 145usize];
const FN_364_CALLEES: &[usize] = &[145usize];
const FN_386_CALLEES: &[usize] = &[145usize];
const FN_387_CALLEES: &[usize] = &[145usize];
const FN_390_CALLEES: &[usize] = &[145usize];
const FN_393_CALLEES: &[usize] = &[146usize];
const FN_395_CALLEES: &[usize] = &[145usize];
const FN_398_CALLEES: &[usize] = &[145usize];
const FN_407_CALLEES: &[usize] = &[145usize];
const FN_408_CALLEES: &[usize] = &[145usize];
const FN_411_CALLEES: &[usize] = &[145usize];
const FN_413_CALLEES: &[usize] = &[145usize];
const FN_415_CALLEES: &[usize] = &[145usize];
const FN_416_CALLEES: &[usize] = &[145usize];
const FN_417_CALLEES: &[usize] = &[159usize];
const FN_419_CALLEES: &[usize] = &[158usize];
const FN_420_CALLEES: &[usize] = &[145usize];
const FN_422_CALLEES: &[usize] = &[145usize];
const FN_425_CALLEES: &[usize] = &[145usize];
const FN_426_CALLEES: &[usize] = &[145usize];
const FN_428_CALLEES: &[usize] = &[145usize];
const FN_431_CALLEES: &[usize] = &[145usize];
const FN_435_CALLEES: &[usize] = &[0usize, 145usize, 144usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_73b22c86974f, step: None, globals: &[], callees: FN_284_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8b1879040661, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f322e9d48b53, step: None, globals: &[], callees: FN_324_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_aae20f87b9e1, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d888033f3f6e, step: None, globals: &[], callees: FN_309_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_54ae92acd7b4, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_16bd58876bd1, step: None, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_98a73c65b3ec, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8d15cf5738bb, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fca6a0b6ce17, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d54405ca7f25, step: None, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_9980af9e8a58, step: None, globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_9c33bf677977, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea_step), globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_362_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8596aa9f009f, step: None, globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fe209c5586cd, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2aaeae48a362, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_922803e8dfe8, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3804ae0acb15, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b0e7b74973a2, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05e1f60998d4, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8adec88d2a0e, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_30e5d26495ad, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e0bfecc4511c, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c37e22d5ea9, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5a859c017e0a, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_73cf63cf5de4, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8efe510c511d, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7ac76c637f62, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9a6b12bb05fb, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_989ecb741d5a, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ef0210c05b15, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_b833a93f6e03, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_6b514a5ef125, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60_step), globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_479c389a72ee, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_c06952c00bac, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_2eb67990b5d1, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181_step), globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_98ad1027b6cf, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_e5e266eea04b, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_6c8a1c3df591, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_653f4790895f, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_773fe50b5b26, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_ff9b01edaef7, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_c012487b593c, step: None, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ea0ab680c7cd, step: None, globals: &[], callees: FN_320_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a76883250b4e, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_276_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_783d1454743e, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ae9409bd26fc, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_570c08eb9cbc, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3735255d0a27, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_416_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_199_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_167630576857, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_84d4570a52b5, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d270031700ca, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f31bc0eb602c, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32ce52164137, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_a7eaab79b88b, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_6cb2ec14e701, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_5dd7b8014a2d, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_db416c5557c5, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_45337339ce72, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fbb25452354f, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_001f4118f1df, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f95b1a847a80, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_20ff12211aa5, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bec55bd6845c, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_426_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1eeea372d6b1, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a5b67704aaef, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_66006b659e6a, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3e24d6682e9c, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d138fcd4188e, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e496e861a778, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_c6c426aca615, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_92fe54de52f3, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7c50f761e7a0, step: None, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0165bc20e83f, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2a5a8902b3f5, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9dddb3681d3, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_541c00244dce, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_541c00244dce_step), globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_c767fa04848e, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_3219266306c2, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_3219266306c2_step), globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0b3c6368c0de, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_0b3c6368c0de_step), globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0883221743ac, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f421848d31f9, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_f421848d31f9_step), globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_595e50ea54fe, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_595e50ea54fe_step), globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0d3a3ebf223b, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed_step), globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e897de20b721, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4182f7698bfd, step: None, globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7e56b8999f70, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_0e29d9c9aef6, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ecaafb90cd9f, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_108f16cb088f, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_7a9967c0887e, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_9935e3da7590, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bee9cbbe507f, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_3b06666e1c75, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_e88298083e10, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_4f56dd360f45, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_419c1a3b749d, step: None, globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_04531d293696, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_04531d293696_step), globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_3c745fa9157c, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_957b733432c1, step: None, globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_d2d6fb73299e, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_29730114ec2d, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9c7ce9c1b410, step: None, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_431_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_425_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_54f14a3913fb, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_435_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_37f0cebc4b71, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (1116720u128, [0x32, 0xd8, 0xaf, 0xbe, 0x25, 0xff, 0x42, 0xb6, 0x64, 0xe8, 0x29, 0xa0, 0x13, 0x7d, 0x2b, 0x05, 0x4c, 0x28, 0x98, 0xee, 0x11, 0x76, 0x58, 0x5a, 0xb2, 0x44, 0xef, 0x50, 0xc2, 0x0a, 0x58, 0x4a]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_92792/2608@l8589994064",
    accounting_version: 2u32,
    wasm_sha256: [0x46, 0x21, 0x08, 0xcc, 0xf6, 0xed, 0x2f, 0xf9, 0x87, 0x5a, 0x1c, 0xec, 0xd0, 0x86, 0xf1, 0xd4, 0x71, 0x3f, 0x0f, 0x43, 0x5a, 0x8c, 0x60, 0x74, 0x78, 0xdb, 0x82, 0x32, 0x93, 0x28, 0xcf, 0x9a],
    entry_func_name: "step",
    has_start_func: false,
    initial_memory_pages: 1usize,
    initial_table_elements: 0usize,
    static_data_end: 0usize,
    num_memories: 1usize,
    num_tables: 0usize,
    graph_targets: GRAPH_TARGETS,
};


fn instantiate_substitute() -> Box<dyn WasmSubstituteInstance> {
    let g0: i32 = 0i32;
    let g1: i32 = 0i32;
    let g2: i32 = 0i32;
    let g3: i32 = 0i32;
    let g4: i32 = 0i32;
    let g5: i32 = 0i32;
    let g6: i32 = 0i32;
    let g7: i32 = 0i32;
    let g8: i32 = 0i32;
    let g9: i32 = 0i32;
    let g10: i32 = 0i32;
    let g11: i32 = 0i32;
    let g12: i32 = 0i32;
    let g13: i32 = 0i32;
    let g14: i32 = 0i32;
    let g15: i32 = 0i32;
    let g16: i32 = 0i32;
    let g17: i32 = 0i32;
    let g18: i32 = 0i32;
    let g19: i32 = 0i32;
    let g20: i32 = 0i32;
    let g21: i32 = 0i32;
    let g22: i32 = 0i32;
    let g23: i32 = 0i32;
    let g24: i32 = 0i32;
    let g25: i32 = 0i32;
    let g26: i32 = 0i32;
    let g27: i32 = 0i32;
    let g28: i32 = 0i32;
    let g29: i32 = 0i32;
    let g30: i32 = 0i32;
    let g31: i32 = 0i32;
    let g32: i32 = 0i32;
    let g33: i32 = 256i32;
    let memories = vec![
        WasmLinearMemory::new(1u32, None),
    ];
    let tables = vec![
    ];
    let passive_data: Vec<Option<&'static [u8]>> = vec![
    ];
    let passive_elems: Vec<Option<&'static [Option<u32>]>> = vec![
    ];
    let mut vm = SubstituteVm::new(memories, tables, passive_data, passive_elems);
    vm.heap_ptr = g33;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32];
    Box::new(SubstituteInstance { vm })
}

impl WasmSubstituteInstance for SubstituteInstance {
    fn meta(&self) -> SubstituteModuleMeta {
        MODULE_META
    }

    fn vm(&self) -> &SubstituteVm {
        &self.vm
    }

    fn vm_mut(&mut self) -> &mut SubstituteVm {
        &mut self.vm
    }

    fn exported_memory_index(&self) -> Option<usize> {
        Some(0usize)
    }

    fn exported_global_i32(&self, name: &str) -> Option<i32> {
        match name {
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__c_23" => self.vm.globals_i32.get(24usize).copied(),
            "__c_24" => self.vm.globals_i32.get(25usize).copied(),
            "__c_25" => self.vm.globals_i32.get(26usize).copied(),
            "__c_26" => self.vm.globals_i32.get(27usize).copied(),
            "__c_27" => self.vm.globals_i32.get(28usize).copied(),
            "__c_28" => self.vm.globals_i32.get(29usize).copied(),
            "__c_29" => self.vm.globals_i32.get(30usize).copied(),
            "__c_30" => self.vm.globals_i32.get(31usize).copied(),
            "__c_31" => self.vm.globals_i32.get(32usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            _ => None,
        }
    }

    fn set_heap_ptr(&mut self, val: i32) -> bool {
        self.vm.heap_ptr = val;
        true
    }

    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let _ = (in_ptr, in_len);
        let vm = &mut self.vm;
        vm.enter_call()?;
        vm.begin_fast_epoch();
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 2usize, host);
        vm.end_fast_epoch();
        vm.exit_call();
        res
    }
}

#[must_use]
pub fn descriptor() -> WasmSubstituteDescriptor {
    WasmSubstituteDescriptor {
        meta: MODULE_META,
        instantiate: instantiate_substitute,
    }
}
}

pub mod desc_4 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize];
const FN_0_CALLEES: &[usize] = &[145usize];
const FN_1_CALLEES: &[usize] = &[0usize, 145usize];
const FN_2_CALLEES: &[usize] = &[0usize, 145usize];
const FN_3_CALLEES: &[usize] = &[0usize, 145usize];
const FN_4_CALLEES: &[usize] = &[0usize, 145usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 145usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 145usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 145usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 145usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 145usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 145usize];
const FN_12_CALLEES: &[usize] = &[0usize, 140usize];
const FN_13_CALLEES: &[usize] = &[0usize, 140usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 145usize];
const FN_19_CALLEES: &[usize] = &[0usize, 145usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 145usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 140usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 145usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 145usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 145usize];
const FN_29_CALLEES: &[usize] = &[0usize, 145usize];
const FN_30_CALLEES: &[usize] = &[0usize, 145usize];
const FN_31_CALLEES: &[usize] = &[0usize, 145usize];
const FN_32_CALLEES: &[usize] = &[0usize, 145usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 141usize, 0usize, 145usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 141usize, 1usize, 145usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 145usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 145usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 141usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 141usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 142usize];
const FN_40_CALLEES: &[usize] = &[0usize, 142usize];
const FN_41_CALLEES: &[usize] = &[0usize, 142usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 141usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 145usize, 141usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 140usize, 145usize, 2usize, 146usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 143usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 145usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 145usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize];
const FN_56_CALLEES: &[usize] = &[0usize];
const FN_57_CALLEES: &[usize] = &[0usize, 145usize];
const FN_58_CALLEES: &[usize] = &[0usize, 145usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 145usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 145usize];
const FN_64_CALLEES: &[usize] = &[0usize, 145usize];
const FN_65_CALLEES: &[usize] = &[0usize, 145usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 145usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 145usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 145usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 145usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 145usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 145usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 145usize];
const FN_73_CALLEES: &[usize] = &[0usize, 144usize];
const FN_74_CALLEES: &[usize] = &[0usize, 144usize];
const FN_75_CALLEES: &[usize] = &[0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_81_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_82_GLOBALS: &[usize] = &[15usize];
const FN_82_CALLEES: &[usize] = &[0usize, 45usize];
const FN_83_GLOBALS: &[usize] = &[8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_84_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 144usize, 145usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 144usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 144usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 145usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 145usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 145usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 144usize, 145usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 144usize, 145usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 145usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 145usize];
const FN_96_CALLEES: &[usize] = &[0usize, 145usize];
const FN_97_CALLEES: &[usize] = &[0usize, 145usize];
const FN_98_CALLEES: &[usize] = &[0usize, 145usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 141usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 144usize];
const FN_105_CALLEES: &[usize] = &[0usize, 27usize];
const FN_106_CALLEES: &[usize] = &[0usize, 51usize];
const FN_107_CALLEES: &[usize] = &[0usize, 52usize];
const FN_108_CALLEES: &[usize] = &[0usize, 53usize];
const FN_109_CALLEES: &[usize] = &[0usize, 54usize];
const FN_110_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 55usize];
const FN_112_CALLEES: &[usize] = &[0usize, 56usize];
const FN_113_CALLEES: &[usize] = &[0usize, 60usize];
const FN_114_CALLEES: &[usize] = &[0usize, 61usize];
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 6usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 145usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 145usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 145usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 145usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 145usize, 19usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 145usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 145usize, 0usize, 140usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 145usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 145usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 145usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 20usize, 1usize, 8usize, 0usize, 0usize, 1usize, 147usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 19usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 148usize];
const FN_136_CALLEES: &[usize] = &[0usize, 145usize];
const FN_137_CALLEES: &[usize] = &[0usize, 145usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 145usize];
const FN_143_CALLEES: &[usize] = &[0usize, 145usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 19usize, 8usize, 1usize, 0usize, 147usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 19usize, 1usize, 2usize, 8usize, 1usize, 147usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 145usize, 1usize, 21usize, 19usize, 20usize, 0usize, 8usize, 0usize, 0usize, 147usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 19usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 145usize, 19usize, 21usize, 2usize, 1usize, 8usize, 0usize, 147usize, 34usize, 1usize, 141usize, 0usize, 0usize, 147usize, 20usize, 148usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 145usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 145usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 145usize];
const FN_155_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_CALLEES: &[usize] = &[0usize, 35usize];
const FN_161_CALLEES: &[usize] = &[0usize, 89usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_CALLEES: &[usize] = &[0usize, 91usize];
const FN_165_CALLEES: &[usize] = &[0usize, 145usize];
const FN_166_CALLEES: &[usize] = &[0usize, 145usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 145usize];
const FN_170_CALLEES: &[usize] = &[0usize, 145usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 141usize, 142usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 149usize, 0usize, 141usize, 142usize, 53usize, 9usize, 20usize, 149usize, 150usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 147usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 147usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 145usize, 22usize, 151usize, 1usize, 152usize, 153usize, 154usize, 0usize, 19usize, 17usize, 149usize, 142usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 22usize, 151usize, 145usize, 3usize, 155usize, 156usize, 153usize, 1usize, 0usize, 147usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 145usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 145usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 22usize, 56usize, 59usize, 60usize, 147usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 147usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 140usize, 54usize, 55usize, 145usize, 13usize, 3usize, 12usize, 8usize, 142usize, 1usize, 20usize, 2usize, 20usize, 147usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 22usize, 154usize, 142usize, 150usize, 2usize, 147usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 23usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 145usize, 23usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 145usize, 7usize, 1usize, 147usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 145usize, 23usize, 59usize, 13usize, 147usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 145usize, 23usize, 59usize, 60usize, 61usize, 7usize, 147usize, 141usize, 149usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 145usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 145usize, 1usize, 5usize, 69usize, 7usize, 147usize, 141usize, 149usize, 150usize, 154usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 22usize, 151usize, 152usize, 153usize, 154usize];
const FN_200_CALLEES: &[usize] = &[0usize, 145usize, 7usize, 157usize, 7usize, 22usize, 5usize, 0usize, 147usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 23usize, 145usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 8usize, 145usize];
const FN_204_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 23usize, 3usize, 1usize, 147usize, 2usize, 8usize, 158usize];
const FN_205_CALLEES: &[usize] = &[0usize, 145usize, 2usize, 0usize, 1usize, 13usize, 4usize, 23usize, 147usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize];
const FN_208_CALLEES: &[usize] = &[0usize, 59usize];
const FN_209_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 59usize, 74usize, 2usize, 0usize, 0usize, 1usize, 145usize];
const FN_210_CALLEES: &[usize] = &[0usize, 23usize, 59usize, 1usize, 1usize, 8usize];
const FN_211_GLOBALS: &[usize] = &[5usize];
const FN_211_CALLEES: &[usize] = &[0usize, 13usize, 23usize, 59usize, 1usize, 145usize, 3usize, 147usize];
const FN_212_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 54usize, 3usize, 147usize];
const FN_213_CALLEES: &[usize] = &[0usize, 13usize, 23usize, 59usize, 1usize, 8usize, 3usize, 8usize, 145usize, 147usize];
const FN_214_CALLEES: &[usize] = &[0usize, 23usize, 1usize, 13usize, 4usize, 147usize];
const FN_215_CALLEES: &[usize] = &[0usize, 77usize, 13usize, 2usize, 1usize, 3usize, 147usize, 1usize, 8usize, 160usize, 145usize];
const FN_216_CALLEES: &[usize] = &[0usize, 104usize];
const FN_217_CALLEES: &[usize] = &[0usize, 75usize];
const FN_218_GLOBALS: &[usize] = &[5usize];
const FN_218_CALLEES: &[usize] = &[0usize, 63usize, 150usize, 64usize, 145usize];
const FN_219_CALLEES: &[usize] = &[0usize, 150usize];
const FN_220_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 3usize, 3usize, 14usize];
const FN_221_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 3usize];
const FN_222_CALLEES: &[usize] = &[0usize, 81usize, 145usize];
const FN_223_CALLEES: &[usize] = &[0usize, 81usize, 145usize];
const FN_224_CALLEES: &[usize] = &[0usize, 81usize, 145usize];
const FN_225_CALLEES: &[usize] = &[0usize, 81usize, 145usize];
const FN_226_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 145usize];
const FN_227_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 72usize];
const FN_228_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 72usize];
const FN_229_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 72usize];
const FN_230_CALLEES: &[usize] = &[0usize, 145usize, 7usize, 71usize, 2usize, 4usize, 14usize, 15usize, 13usize];
const FN_231_CALLEES: &[usize] = &[0usize, 145usize, 7usize, 71usize, 5usize, 3usize, 14usize, 3usize, 0usize, 8usize];
const FN_232_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 23usize, 72usize, 3usize, 147usize];
const FN_233_CALLEES: &[usize] = &[0usize, 145usize, 140usize, 72usize, 13usize, 4usize, 28usize, 13usize, 3usize, 27usize, 147usize, 91usize];
const FN_234_CALLEES: &[usize] = &[0usize, 145usize, 72usize, 13usize, 0usize, 3usize, 147usize, 91usize];
const FN_235_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 71usize, 140usize, 9usize, 4usize, 3usize];
const FN_236_CALLEES: &[usize] = &[0usize, 75usize, 145usize, 94usize];
const FN_237_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 92usize, 161usize, 76usize];
const FN_238_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 71usize, 140usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_239_CALLEES: &[usize] = &[0usize, 75usize, 145usize, 97usize];
const FN_240_CALLEES: &[usize] = &[0usize, 81usize, 145usize, 93usize, 161usize, 0usize, 92usize, 76usize];
const FN_241_CALLEES: &[usize] = &[0usize, 145usize];
const FN_242_CALLEES: &[usize] = &[0usize];
const FN_243_CALLEES: &[usize] = &[0usize];
const FN_244_CALLEES: &[usize] = &[0usize, 63usize];
const FN_245_CALLEES: &[usize] = &[0usize, 64usize, 145usize];
const FN_246_CALLEES: &[usize] = &[0usize];
const FN_247_CALLEES: &[usize] = &[0usize];
const FN_248_CALLEES: &[usize] = &[0usize];
const FN_249_CALLEES: &[usize] = &[0usize, 155usize, 156usize, 152usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_CALLEES: &[usize] = &[0usize, 102usize, 134usize, 101usize];
const FN_253_GLOBALS: &[usize] = &[26usize];
const FN_253_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 3usize, 147usize];
const FN_254_CALLEES: &[usize] = &[0usize, 23usize, 145usize];
const FN_255_CALLEES: &[usize] = &[0usize, 22usize, 145usize];
const FN_256_CALLEES: &[usize] = &[0usize, 13usize, 88usize, 3usize, 147usize];
const FN_257_CALLEES: &[usize] = &[0usize, 109usize, 13usize, 145usize, 3usize, 159usize, 147usize];
const FN_258_CALLEES: &[usize] = &[0usize, 145usize, 110usize];
const FN_259_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize];
const FN_260_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 153usize];
const FN_262_CALLEES: &[usize] = &[0usize, 140usize];
const FN_263_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 147usize];
const FN_264_CALLEES: &[usize] = &[0usize, 111usize];
const FN_265_GLOBALS: &[usize] = &[27usize, 28usize];
const FN_265_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_266_GLOBALS: &[usize] = &[25usize];
const FN_266_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_267_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 145usize];
const FN_268_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 145usize, 4usize, 4usize, 2usize, 147usize, 1usize, 152usize, 7usize, 111usize, 107usize];
const FN_269_CALLEES: &[usize] = &[0usize, 145usize, 110usize, 0usize, 159usize, 4usize, 13usize, 3usize, 147usize];
const FN_270_GLOBALS: &[usize] = &[25usize];
const FN_270_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_271_GLOBALS: &[usize] = &[24usize, 29usize];
const FN_271_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_272_GLOBALS: &[usize] = &[25usize];
const FN_272_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_273_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 110usize, 71usize, 113usize];
const FN_274_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 145usize, 159usize, 3usize, 147usize];
const FN_275_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize];
const FN_276_CALLEES: &[usize] = &[0usize, 23usize, 145usize, 110usize];
const FN_277_CALLEES: &[usize] = &[0usize, 23usize, 145usize, 13usize, 4usize, 3usize, 147usize, 1usize];
const FN_278_CALLEES: &[usize] = &[0usize, 3usize, 2usize, 145usize, 63usize, 80usize, 162usize, 110usize, 64usize, 112usize, 0usize];
const FN_279_CALLEES: &[usize] = &[0usize, 145usize, 115usize, 0usize, 159usize, 110usize, 71usize];
const FN_280_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 72usize, 159usize, 147usize, 115usize, 0usize, 4usize, 110usize];
const FN_281_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_281_CALLEES: &[usize] = &[0usize, 139usize, 145usize, 13usize, 0usize, 59usize, 3usize, 138usize, 71usize, 112usize, 116usize, 152usize, 117usize, 4usize, 107usize, 116usize, 147usize];
const FN_282_CALLEES: &[usize] = &[0usize, 116usize, 153usize, 145usize, 2usize];
const FN_283_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 3usize, 4usize, 147usize, 115usize, 0usize, 159usize, 110usize, 71usize];
const FN_284_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 1usize, 4usize, 147usize, 115usize, 0usize, 159usize, 110usize, 71usize, 13usize];
const FN_285_CALLEES: &[usize] = &[0usize, 145usize, 72usize, 0usize];
const FN_286_CALLEES: &[usize] = &[0usize, 0usize, 145usize];
const FN_287_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 72usize, 3usize, 147usize];
const FN_288_CALLEES: &[usize] = &[0usize, 113usize, 116usize, 152usize, 145usize, 0usize, 159usize, 72usize, 0usize, 0usize];
const FN_289_CALLEES: &[usize] = &[0usize, 159usize, 145usize, 71usize, 13usize, 3usize, 24usize, 72usize, 0usize, 140usize, 3usize, 119usize, 113usize, 117usize, 152usize, 0usize, 118usize];
const FN_290_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 24usize, 145usize, 72usize, 0usize, 140usize, 3usize, 119usize, 113usize, 117usize, 152usize, 0usize, 118usize, 159usize, 147usize];
const FN_291_GLOBALS: &[usize] = &[25usize];
const FN_291_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 118usize];
const FN_292_GLOBALS: &[usize] = &[25usize];
const FN_292_CALLEES: &[usize] = &[0usize, 114usize, 0usize, 59usize];
const FN_293_GLOBALS: &[usize] = &[24usize];
const FN_293_CALLEES: &[usize] = &[0usize, 59usize];
const FN_294_CALLEES: &[usize] = &[0usize, 145usize, 3usize, 119usize, 71usize, 113usize, 116usize, 152usize, 140usize, 2usize, 121usize];
const FN_295_CALLEES: &[usize] = &[0usize, 71usize, 112usize, 145usize, 113usize, 3usize, 119usize, 113usize, 138usize, 152usize, 141usize, 64usize, 110usize, 136usize, 2usize, 121usize, 120usize, 122usize, 0usize, 159usize];
const FN_296_CALLEES: &[usize] = &[0usize, 145usize, 6usize];
const FN_297_GLOBALS: &[usize] = &[25usize];
const FN_297_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 8usize, 145usize];
const FN_298_GLOBALS: &[usize] = &[25usize, 24usize, 30usize, 27usize];
const FN_298_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 3usize, 105usize, 71usize, 112usize, 145usize, 110usize, 121usize, 142usize, 152usize, 113usize, 14usize, 4usize, 61usize, 106usize, 113usize, 116usize, 153usize, 2usize, 5usize, 2usize, 147usize];
const FN_299_CALLEES: &[usize] = &[0usize, 135usize, 145usize, 0usize];
const FN_300_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 2usize, 4usize, 0usize, 113usize, 117usize, 152usize, 115usize, 3usize, 0usize, 159usize, 11usize];
const FN_301_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 3usize, 125usize];
const FN_302_CALLEES: &[usize] = &[0usize, 145usize, 72usize, 0usize];
const FN_303_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 24usize, 145usize, 2usize, 1usize, 147usize];
const FN_304_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 13usize, 71usize, 24usize, 140usize, 3usize, 72usize, 23usize, 113usize, 116usize, 152usize, 153usize, 0usize, 159usize, 147usize];
const FN_305_CALLEES: &[usize] = &[0usize, 145usize, 120usize, 13usize, 14usize, 3usize, 0usize, 24usize, 140usize, 71usize, 147usize, 1usize, 123usize, 124usize, 123usize, 131usize, 152usize, 112usize, 4usize, 23usize];
const FN_306_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 23usize, 145usize, 5usize, 147usize];
const FN_307_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 152usize, 7usize, 145usize, 3usize, 147usize];
const FN_308_CALLEES: &[usize] = &[0usize, 2usize, 145usize, 0usize, 159usize, 13usize, 4usize, 7usize, 71usize, 4usize, 2usize, 147usize, 3usize];
const FN_309_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 151usize, 152usize, 23usize, 4usize, 72usize, 109usize, 102usize, 4usize, 147usize];
const FN_310_CALLEES: &[usize] = &[0usize, 13usize, 109usize, 145usize, 102usize, 118usize, 23usize, 3usize, 147usize, 3usize, 24usize, 140usize];
const FN_311_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 71usize];
const FN_312_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 16usize];
const FN_313_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_313_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 159usize];
const FN_314_GLOBALS: &[usize] = &[25usize];
const FN_314_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 145usize, 0usize, 3usize, 16usize];
const FN_315_GLOBALS: &[usize] = &[25usize];
const FN_315_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 145usize, 0usize, 16usize, 3usize, 3usize, 4usize, 147usize];
const FN_316_CALLEES: &[usize] = &[0usize, 2usize, 145usize, 0usize, 159usize, 17usize, 3usize, 3usize];
const FN_317_GLOBALS: &[usize] = &[25usize];
const FN_317_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 145usize, 0usize, 17usize, 3usize, 5usize, 3usize];
const FN_318_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_318_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 145usize, 0usize, 108usize, 16usize, 3usize, 61usize, 109usize, 147usize];
const FN_319_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 17usize, 3usize, 3usize, 2usize, 0usize, 13usize, 8usize, 4usize, 147usize];
const FN_320_CALLEES: &[usize] = &[0usize, 2usize, 145usize, 0usize, 159usize, 0usize, 8usize, 15usize, 125usize, 13usize, 3usize, 3usize, 16usize, 4usize, 2usize, 3usize, 147usize];
const FN_321_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 145usize, 3usize, 147usize];
const FN_322_CALLEES: &[usize] = &[0usize, 114usize, 145usize, 0usize, 159usize, 1usize, 2usize, 15usize, 0usize, 8usize, 127usize, 18usize, 4usize, 112usize, 113usize, 3usize, 2usize];
const FN_323_CALLEES: &[usize] = &[0usize, 145usize, 0usize, 159usize, 13usize, 3usize, 8usize, 4usize, 147usize];
const FN_324_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 3usize, 4usize, 147usize];
const FN_325_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 24usize, 145usize, 151usize, 152usize, 2usize, 1usize, 147usize];
const FN_326_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 145usize, 0usize, 159usize, 0usize, 8usize, 15usize, 125usize, 111usize, 24usize, 110usize, 3usize, 4usize, 147usize];
const FN_327_CALLEES: &[usize] = &[0usize, 125usize, 126usize, 145usize, 13usize, 25usize, 72usize, 0usize, 71usize, 113usize, 116usize, 152usize, 153usize, 0usize, 159usize, 5usize, 0usize, 4usize, 24usize, 112usize, 4usize, 3usize, 147usize, 1usize, 130usize, 134usize, 127usize];
const FN_328_CALLEES: &[usize] = &[0usize, 145usize, 3usize, 72usize, 0usize, 71usize, 113usize, 117usize, 152usize, 15usize];
const FN_329_CALLEES: &[usize] = &[0usize, 145usize, 140usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 147usize, 1usize];
const FN_330_CALLEES: &[usize] = &[0usize, 71usize, 145usize, 5usize, 7usize, 2usize, 131usize, 5usize, 147usize, 7usize];
const FN_331_CALLEES: &[usize] = &[0usize, 112usize];
const FN_332_CALLEES: &[usize] = &[0usize, 128usize, 145usize, 13usize, 25usize, 4usize, 24usize, 112usize, 4usize, 3usize, 147usize, 1usize, 114usize, 134usize, 126usize, 7usize, 72usize, 128usize, 125usize, 5usize, 152usize, 153usize, 0usize, 7usize, 5usize, 132usize, 137usize, 26usize, 14usize, 132usize, 23usize, 129usize, 27usize, 2usize, 0usize, 4usize, 4usize, 0usize, 136usize, 28usize, 127usize, 137usize, 1usize];
const FN_333_GLOBALS: &[usize] = &[24usize];
const FN_333_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 26usize, 2usize, 59usize, 73usize, 27usize, 147usize, 3usize, 71usize, 113usize, 72usize, 0usize, 117usize, 152usize, 153usize, 120usize, 122usize, 0usize, 159usize, 4usize, 116usize, 24usize, 110usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 109usize, 4usize, 159usize, 147usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 143usize];
const FN_336_GLOBALS: &[usize] = &[31usize, 25usize];
const FN_336_CALLEES: &[usize] = &[0usize, 0usize, 2usize, 145usize, 111usize, 0usize, 4usize, 159usize, 11usize, 114usize, 71usize, 2usize, 13usize, 3usize, 8usize, 4usize, 147usize, 12usize, 119usize, 23usize, 4usize, 118usize, 122usize, 121usize, 142usize, 152usize, 120usize, 112usize, 10usize, 124usize, 2usize, 59usize, 8usize, 130usize, 11usize, 9usize, 133usize, 12usize, 13usize];
const FN_337_GLOBALS: &[usize] = &[25usize, 24usize, 30usize, 27usize];
const FN_337_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 105usize, 61usize, 106usize, 71usize, 113usize, 5usize, 2usize];
const FN_338_CALLEES: &[usize] = &[0usize, 145usize, 121usize, 152usize, 5usize];
const FN_339_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_340_CALLEES: &[usize] = &[0usize, 0usize];
const FN_341_CALLEES: &[usize] = &[0usize, 145usize, 13usize, 3usize, 147usize];
const FN_342_CALLEES: &[usize] = &[0usize, 4usize, 23usize, 145usize, 112usize];
const FN_343_CALLEES: &[usize] = &[0usize, 4usize, 23usize, 145usize, 112usize, 13usize, 4usize, 3usize, 147usize, 1usize];
const FN_344_CALLEES: &[usize] = &[0usize, 114usize, 13usize, 4usize, 3usize, 147usize];
const FN_345_GLOBALS: &[usize] = &[25usize];
const FN_345_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_346_CALLEES: &[usize] = &[0usize, 111usize];
const FN_347_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 23usize, 4usize, 24usize, 4usize, 147usize, 1usize, 26usize, 14usize, 111usize, 114usize, 135usize, 27usize, 2usize, 0usize, 140usize];
const FN_348_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 133usize, 134usize, 132usize, 3usize, 147usize, 145usize];
const FN_349_CALLEES: &[usize] = &[0usize, 130usize, 13usize, 132usize, 129usize, 4usize, 147usize];
const FN_350_GLOBALS: &[usize] = &[24usize];
const FN_350_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 113usize];
const FN_351_GLOBALS: &[usize] = &[27usize, 28usize];
const FN_351_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_352_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_352_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 145usize, 0usize, 108usize, 61usize, 109usize];
const FN_353_GLOBALS: &[usize] = &[25usize];
const FN_353_CALLEES: &[usize] = &[0usize, 120usize, 145usize, 1usize, 13usize, 72usize, 118usize, 132usize, 133usize, 0usize, 71usize, 113usize, 116usize, 152usize, 153usize, 0usize, 59usize, 1usize, 123usize, 3usize, 147usize, 124usize, 123usize, 131usize];
const FN_354_GLOBALS: &[usize] = &[25usize];
const FN_354_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 145usize, 0usize];
const FN_355_CALLEES: &[usize] = &[0usize, 7usize, 145usize, 162usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 145usize, 3usize, 72usize, 159usize, 147usize, 63usize, 80usize, 162usize, 110usize, 7usize, 64usize, 70usize];
const FN_357_CALLEES: &[usize] = &[0usize, 153usize, 145usize, 64usize, 110usize];
const FN_358_CALLEES: &[usize] = &[0usize, 12usize, 143usize];
const FN_359_CALLEES: &[usize] = &[0usize, 80usize, 145usize, 162usize, 110usize, 7usize, 64usize, 70usize];
const FN_360_CALLEES: &[usize] = &[0usize, 145usize, 64usize, 110usize];
const FN_361_CALLEES: &[usize] = &[0usize, 145usize, 102usize, 63usize, 7usize, 5usize, 147usize, 139usize];
const FN_362_CALLEES: &[usize] = &[0usize, 136usize, 122usize, 145usize, 63usize, 12usize];
const FN_363_CALLEES: &[usize] = &[0usize, 104usize, 108usize, 103usize, 145usize];
const FN_364_CALLEES: &[usize] = &[145usize];
const FN_386_CALLEES: &[usize] = &[145usize];
const FN_387_CALLEES: &[usize] = &[145usize];
const FN_390_CALLEES: &[usize] = &[145usize];
const FN_393_CALLEES: &[usize] = &[146usize];
const FN_395_CALLEES: &[usize] = &[145usize];
const FN_398_CALLEES: &[usize] = &[145usize];
const FN_407_CALLEES: &[usize] = &[145usize];
const FN_408_CALLEES: &[usize] = &[145usize];
const FN_411_CALLEES: &[usize] = &[145usize];
const FN_413_CALLEES: &[usize] = &[145usize];
const FN_415_CALLEES: &[usize] = &[145usize];
const FN_416_CALLEES: &[usize] = &[145usize];
const FN_417_CALLEES: &[usize] = &[159usize];
const FN_419_CALLEES: &[usize] = &[158usize];
const FN_420_CALLEES: &[usize] = &[145usize];
const FN_422_CALLEES: &[usize] = &[145usize];
const FN_426_CALLEES: &[usize] = &[145usize];
const FN_427_CALLEES: &[usize] = &[145usize];
const FN_429_CALLEES: &[usize] = &[145usize];
const FN_430_CALLEES: &[usize] = &[145usize];
const FN_433_CALLEES: &[usize] = &[145usize];
const FN_436_CALLEES: &[usize] = &[0usize, 145usize, 144usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_73b22c86974f, step: None, globals: &[], callees: FN_284_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8b1879040661, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f322e9d48b53, step: None, globals: &[], callees: FN_324_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_aae20f87b9e1, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d888033f3f6e, step: None, globals: &[], callees: FN_309_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_54ae92acd7b4, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_16bd58876bd1, step: None, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_98a73c65b3ec, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8d15cf5738bb, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fca6a0b6ce17, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_d5e5d307cff9, step: None, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_b6e53cf02c37, step: None, globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_9c33bf677977, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea_step), globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_362_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8596aa9f009f, step: None, globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fe209c5586cd, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2aaeae48a362, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_922803e8dfe8, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3804ae0acb15, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b0e7b74973a2, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05e1f60998d4, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8adec88d2a0e, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_30e5d26495ad, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e0bfecc4511c, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c37e22d5ea9, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5a859c017e0a, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_73cf63cf5de4, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8efe510c511d, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7ac76c637f62, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_601ad6c8a246, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_989ecb741d5a, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ef0210c05b15, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_b833a93f6e03, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_6b514a5ef125, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60_step), globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_479c389a72ee, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_c06952c00bac, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_2eb67990b5d1, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181_step), globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_3fba3dcf2d48, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_e5e266eea04b, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_6c8a1c3df591, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_653f4790895f, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_773fe50b5b26, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_ff9b01edaef7, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_c012487b593c, step: None, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ea0ab680c7cd, step: None, globals: &[], callees: FN_320_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a76883250b4e, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_276_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_783d1454743e, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ae9409bd26fc, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_570c08eb9cbc, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3735255d0a27, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_416_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_199_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_167630576857, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_84d4570a52b5, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d270031700ca, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f31bc0eb602c, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32ce52164137, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_a7eaab79b88b, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_6cb2ec14e701, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_5dd7b8014a2d, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_db416c5557c5, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_45337339ce72, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fbb25452354f, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_001f4118f1df, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f95b1a847a80, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_430_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_20ff12211aa5, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bec55bd6845c, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1eeea372d6b1, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a5b67704aaef, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_66006b659e6a, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3e24d6682e9c, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d138fcd4188e, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e496e861a778, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_c6c426aca615, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7c50f761e7a0, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0165bc20e83f, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2a5a8902b3f5, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9dddb3681d3, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_541c00244dce, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_541c00244dce_step), globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_c767fa04848e, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_3219266306c2, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_3219266306c2_step), globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0b3c6368c0de, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_0b3c6368c0de_step), globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0883221743ac, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f421848d31f9, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_f421848d31f9_step), globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_595e50ea54fe, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_595e50ea54fe_step), globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_92fe54de52f3, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_8793511d0eee, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed_step), globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e897de20b721, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4182f7698bfd, step: None, globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7e56b8999f70, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_0e29d9c9aef6, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ecaafb90cd9f, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_108f16cb088f, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_7a9967c0887e, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_9935e3da7590, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bee9cbbe507f, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_3b06666e1c75, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_e88298083e10, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_4f56dd360f45, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_419c1a3b749d, step: None, globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_04531d293696, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_04531d293696_step), globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_3c745fa9157c, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_957b733432c1, step: None, globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_d2d6fb73299e, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_29730114ec2d, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_433_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_426_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_54f14a3913fb, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_436_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_552e4781d23e, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (1116720u128, [0x27, 0xba, 0x98, 0xe7, 0xd1, 0xbb, 0x90, 0x62, 0x79, 0x7f, 0x8b, 0x3d, 0x01, 0x16, 0xcd, 0x18, 0x14, 0x30, 0x8e, 0xa9, 0xb2, 0x26, 0x1d, 0xd8, 0xf2, 0x2f, 0x99, 0x38, 0x6d, 0x43, 0x88, 0xef]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_92792/2608@l8589994087",
    accounting_version: 2u32,
    wasm_sha256: [0x3a, 0xab, 0xe1, 0xa5, 0x19, 0x66, 0xa1, 0x74, 0x24, 0x80, 0xc7, 0x57, 0xf1, 0x75, 0xf9, 0x3c, 0x33, 0x20, 0x0f, 0xa1, 0x19, 0xcd, 0xf3, 0x15, 0x22, 0x9a, 0x45, 0xba, 0x9b, 0xc1, 0xbb, 0x71],
    entry_func_name: "step",
    has_start_func: false,
    initial_memory_pages: 1usize,
    initial_table_elements: 0usize,
    static_data_end: 0usize,
    num_memories: 1usize,
    num_tables: 0usize,
    graph_targets: GRAPH_TARGETS,
};


fn instantiate_substitute() -> Box<dyn WasmSubstituteInstance> {
    let g0: i32 = 0i32;
    let g1: i32 = 0i32;
    let g2: i32 = 0i32;
    let g3: i32 = 0i32;
    let g4: i32 = 0i32;
    let g5: i32 = 0i32;
    let g6: i32 = 0i32;
    let g7: i32 = 0i32;
    let g8: i32 = 0i32;
    let g9: i32 = 0i32;
    let g10: i32 = 0i32;
    let g11: i32 = 0i32;
    let g12: i32 = 0i32;
    let g13: i32 = 0i32;
    let g14: i32 = 0i32;
    let g15: i32 = 0i32;
    let g16: i32 = 0i32;
    let g17: i32 = 0i32;
    let g18: i32 = 0i32;
    let g19: i32 = 0i32;
    let g20: i32 = 0i32;
    let g21: i32 = 0i32;
    let g22: i32 = 0i32;
    let g23: i32 = 0i32;
    let g24: i32 = 0i32;
    let g25: i32 = 0i32;
    let g26: i32 = 0i32;
    let g27: i32 = 0i32;
    let g28: i32 = 0i32;
    let g29: i32 = 0i32;
    let g30: i32 = 0i32;
    let g31: i32 = 0i32;
    let g32: i32 = 256i32;
    let memories = vec![
        WasmLinearMemory::new(1u32, None),
    ];
    let tables = vec![
    ];
    let passive_data: Vec<Option<&'static [u8]>> = vec![
    ];
    let passive_elems: Vec<Option<&'static [Option<u32>]>> = vec![
    ];
    let mut vm = SubstituteVm::new(memories, tables, passive_data, passive_elems);
    vm.heap_ptr = g32;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31];
    Box::new(SubstituteInstance { vm })
}

impl WasmSubstituteInstance for SubstituteInstance {
    fn meta(&self) -> SubstituteModuleMeta {
        MODULE_META
    }

    fn vm(&self) -> &SubstituteVm {
        &self.vm
    }

    fn vm_mut(&mut self) -> &mut SubstituteVm {
        &mut self.vm
    }

    fn exported_memory_index(&self) -> Option<usize> {
        Some(0usize)
    }

    fn exported_global_i32(&self, name: &str) -> Option<i32> {
        match name {
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__c_23" => self.vm.globals_i32.get(24usize).copied(),
            "__c_24" => self.vm.globals_i32.get(25usize).copied(),
            "__c_25" => self.vm.globals_i32.get(26usize).copied(),
            "__c_26" => self.vm.globals_i32.get(27usize).copied(),
            "__c_27" => self.vm.globals_i32.get(28usize).copied(),
            "__c_28" => self.vm.globals_i32.get(29usize).copied(),
            "__c_29" => self.vm.globals_i32.get(30usize).copied(),
            "__c_30" => self.vm.globals_i32.get(31usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            _ => None,
        }
    }

    fn set_heap_ptr(&mut self, val: i32) -> bool {
        self.vm.heap_ptr = val;
        true
    }

    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let _ = (in_ptr, in_len);
        let vm = &mut self.vm;
        vm.enter_call()?;
        vm.begin_fast_epoch();
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 2usize, host);
        vm.end_fast_epoch();
        vm.exit_call();
        res
    }
}

#[must_use]
pub fn descriptor() -> WasmSubstituteDescriptor {
    WasmSubstituteDescriptor {
        meta: MODULE_META,
        instantiate: instantiate_substitute,
    }
}
}

