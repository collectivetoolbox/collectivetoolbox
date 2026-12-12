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

//! Generated native Rust WebAssembly substitute descriptors `85899_99792_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize];
const FN_0_CALLEES: &[usize] = &[152usize];
const FN_1_CALLEES: &[usize] = &[0usize, 152usize];
const FN_2_CALLEES: &[usize] = &[0usize, 152usize];
const FN_3_CALLEES: &[usize] = &[0usize, 152usize];
const FN_4_CALLEES: &[usize] = &[0usize, 152usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 152usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 152usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 152usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 152usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 152usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 152usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 152usize];
const FN_12_CALLEES: &[usize] = &[0usize, 143usize];
const FN_13_CALLEES: &[usize] = &[0usize, 143usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 152usize];
const FN_19_CALLEES: &[usize] = &[0usize, 152usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 152usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 152usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 143usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 152usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 152usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 152usize];
const FN_29_CALLEES: &[usize] = &[0usize, 152usize];
const FN_30_CALLEES: &[usize] = &[0usize, 152usize];
const FN_31_CALLEES: &[usize] = &[0usize, 152usize];
const FN_32_CALLEES: &[usize] = &[0usize, 152usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 144usize, 0usize, 152usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 144usize, 1usize, 152usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 152usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 152usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 144usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 144usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 145usize];
const FN_40_CALLEES: &[usize] = &[0usize, 145usize];
const FN_41_CALLEES: &[usize] = &[0usize, 145usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 144usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 152usize, 144usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 143usize, 152usize, 2usize, 153usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 146usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 152usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 152usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 152usize];
const FN_58_CALLEES: &[usize] = &[0usize, 152usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 152usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 152usize];
const FN_64_CALLEES: &[usize] = &[0usize, 152usize];
const FN_65_CALLEES: &[usize] = &[0usize, 152usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 152usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 152usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 152usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 152usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 152usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 152usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 152usize];
const FN_73_CALLEES: &[usize] = &[0usize, 147usize];
const FN_74_CALLEES: &[usize] = &[0usize, 147usize];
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
const FN_84_CALLEES: &[usize] = &[0usize, 147usize, 152usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 147usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 147usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 152usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 152usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 152usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 147usize, 152usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 147usize, 152usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 152usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 152usize];
const FN_96_CALLEES: &[usize] = &[0usize, 152usize];
const FN_97_CALLEES: &[usize] = &[0usize, 152usize];
const FN_98_CALLEES: &[usize] = &[0usize, 152usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 152usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 144usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 147usize];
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
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 22usize, 6usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 152usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 152usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 152usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 152usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 152usize, 22usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 152usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 152usize, 0usize, 143usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 152usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 152usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 152usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 152usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 152usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 1usize, 8usize, 0usize, 0usize, 1usize, 154usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 22usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 155usize];
const FN_136_CALLEES: &[usize] = &[0usize, 148usize];
const FN_137_CALLEES: &[usize] = &[0usize, 148usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 152usize];
const FN_143_CALLEES: &[usize] = &[0usize, 152usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 22usize, 8usize, 1usize, 0usize, 154usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 22usize, 1usize, 2usize, 8usize, 1usize, 154usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 152usize, 1usize, 24usize, 22usize, 23usize, 0usize, 8usize, 0usize, 0usize, 154usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 23usize, 2usize, 22usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 152usize, 22usize, 24usize, 2usize, 1usize, 8usize, 0usize, 154usize, 34usize, 1usize, 144usize, 0usize, 0usize, 150usize, 23usize, 151usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 152usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 152usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 152usize];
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
const FN_165_CALLEES: &[usize] = &[0usize, 152usize];
const FN_166_CALLEES: &[usize] = &[0usize, 152usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 152usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 152usize];
const FN_170_CALLEES: &[usize] = &[0usize, 152usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 144usize, 145usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 152usize, 0usize, 144usize, 145usize, 53usize, 9usize, 20usize, 156usize, 153usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 154usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 154usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 152usize, 25usize, 154usize, 1usize, 155usize, 156usize, 157usize, 0usize, 19usize, 17usize, 152usize, 145usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 25usize, 154usize, 152usize, 3usize, 158usize, 159usize, 156usize, 1usize, 0usize, 154usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 152usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 152usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 25usize, 56usize, 59usize, 60usize, 154usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 154usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 143usize, 54usize, 55usize, 152usize, 13usize, 3usize, 12usize, 8usize, 145usize, 1usize, 20usize, 2usize, 23usize, 154usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 25usize, 157usize, 145usize, 153usize, 2usize, 154usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 26usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 152usize, 26usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 152usize, 7usize, 1usize, 154usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 152usize, 26usize, 59usize, 13usize, 154usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 152usize, 26usize, 59usize, 60usize, 61usize, 7usize, 154usize, 144usize, 156usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 152usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 152usize, 1usize, 5usize, 69usize, 7usize, 154usize, 144usize, 156usize, 153usize, 157usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 25usize, 154usize, 155usize, 156usize, 157usize];
const FN_200_CALLEES: &[usize] = &[0usize, 152usize, 7usize, 160usize, 7usize, 25usize, 5usize, 0usize, 154usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 26usize, 152usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 8usize, 152usize];
const FN_204_CALLEES: &[usize] = &[0usize, 152usize, 13usize, 26usize, 3usize, 1usize, 154usize, 2usize, 8usize, 161usize];
const FN_205_CALLEES: &[usize] = &[0usize, 152usize, 2usize, 0usize, 1usize, 13usize, 4usize, 26usize, 154usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize, 158usize, 159usize, 155usize];
const FN_208_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_208_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_GLOBALS: &[usize] = &[28usize, 25usize];
const FN_210_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_211_CALLEES: &[usize] = &[0usize];
const FN_212_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_213_CALLEES: &[usize] = &[0usize, 59usize];
const FN_214_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 59usize, 77usize, 2usize, 0usize, 0usize, 1usize, 152usize];
const FN_215_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize, 1usize, 8usize];
const FN_216_GLOBALS: &[usize] = &[5usize];
const FN_216_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 152usize, 3usize, 154usize];
const FN_217_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 54usize, 3usize, 154usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 8usize, 3usize, 8usize, 152usize, 154usize];
const FN_219_CALLEES: &[usize] = &[0usize, 26usize, 1usize, 13usize, 4usize, 154usize];
const FN_220_CALLEES: &[usize] = &[0usize, 80usize, 13usize, 2usize, 1usize, 3usize, 154usize, 1usize, 8usize, 163usize, 152usize];
const FN_221_CALLEES: &[usize] = &[0usize, 104usize];
const FN_222_CALLEES: &[usize] = &[0usize, 78usize];
const FN_223_GLOBALS: &[usize] = &[5usize];
const FN_223_CALLEES: &[usize] = &[0usize, 63usize, 157usize, 64usize, 152usize];
const FN_224_CALLEES: &[usize] = &[0usize, 157usize];
const FN_225_CALLEES: &[usize] = &[0usize, 71usize, 152usize, 3usize, 3usize, 14usize];
const FN_226_CALLEES: &[usize] = &[0usize, 71usize, 152usize, 3usize];
const FN_227_CALLEES: &[usize] = &[0usize, 84usize, 152usize];
const FN_228_CALLEES: &[usize] = &[0usize, 84usize, 152usize];
const FN_229_CALLEES: &[usize] = &[0usize, 84usize, 152usize];
const FN_230_CALLEES: &[usize] = &[0usize, 84usize, 152usize];
const FN_231_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 152usize];
const FN_232_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 72usize];
const FN_233_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 13usize, 72usize];
const FN_234_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 13usize, 72usize];
const FN_235_CALLEES: &[usize] = &[0usize, 152usize, 7usize, 71usize, 2usize, 4usize, 14usize, 15usize, 13usize];
const FN_236_CALLEES: &[usize] = &[0usize, 152usize, 7usize, 71usize, 5usize, 3usize, 14usize, 3usize, 0usize, 8usize];
const FN_237_CALLEES: &[usize] = &[0usize, 13usize, 152usize, 26usize, 72usize, 3usize, 154usize];
const FN_238_CALLEES: &[usize] = &[0usize, 152usize, 143usize, 72usize, 13usize, 4usize, 28usize, 13usize, 3usize, 27usize, 154usize, 94usize];
const FN_239_CALLEES: &[usize] = &[0usize, 152usize, 72usize, 13usize, 0usize, 3usize, 154usize, 94usize];
const FN_240_CALLEES: &[usize] = &[0usize, 7usize, 152usize, 71usize, 143usize, 9usize, 4usize, 3usize];
const FN_241_CALLEES: &[usize] = &[0usize, 78usize, 152usize, 97usize];
const FN_242_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 95usize, 164usize, 79usize];
const FN_243_CALLEES: &[usize] = &[0usize, 7usize, 152usize, 71usize, 143usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_244_CALLEES: &[usize] = &[0usize, 78usize, 152usize, 100usize];
const FN_245_CALLEES: &[usize] = &[0usize, 84usize, 152usize, 96usize, 164usize, 0usize, 95usize, 79usize];
const FN_246_CALLEES: &[usize] = &[0usize, 152usize];
const FN_247_CALLEES: &[usize] = &[0usize];
const FN_248_CALLEES: &[usize] = &[0usize];
const FN_249_CALLEES: &[usize] = &[0usize, 63usize];
const FN_250_CALLEES: &[usize] = &[0usize, 64usize, 152usize];
const FN_251_GLOBALS: &[usize] = &[29usize];
const FN_251_CALLEES: &[usize] = &[0usize, 152usize, 13usize, 3usize, 154usize];
const FN_252_CALLEES: &[usize] = &[0usize, 26usize, 152usize];
const FN_253_CALLEES: &[usize] = &[0usize, 25usize, 152usize];
const FN_254_CALLEES: &[usize] = &[0usize, 13usize, 91usize, 3usize, 154usize];
const FN_255_CALLEES: &[usize] = &[0usize, 108usize, 13usize, 152usize, 3usize, 162usize, 154usize];
const FN_256_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 162usize];
const FN_257_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 162usize];
const FN_258_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_259_CALLEES: &[usize] = &[0usize, 143usize];
const FN_260_CALLEES: &[usize] = &[0usize, 110usize, 13usize, 4usize, 3usize, 154usize];
const FN_261_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_261_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_262_GLOBALS: &[usize] = &[24usize];
const FN_262_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_263_CALLEES: &[usize] = &[0usize, 2usize, 8usize, 152usize];
const FN_264_CALLEES: &[usize] = &[0usize, 152usize, 109usize, 0usize, 162usize, 4usize, 13usize, 3usize, 154usize];
const FN_265_GLOBALS: &[usize] = &[24usize];
const FN_265_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_266_GLOBALS: &[usize] = &[24usize];
const FN_266_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_267_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 162usize, 109usize, 71usize, 111usize];
const FN_268_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 152usize, 162usize, 3usize, 154usize];
const FN_269_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 162usize];
const FN_270_CALLEES: &[usize] = &[0usize, 26usize, 152usize, 108usize];
const FN_271_CALLEES: &[usize] = &[0usize, 26usize, 152usize, 13usize, 4usize, 3usize, 154usize, 1usize];
const FN_272_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 152usize, 63usize, 83usize, 165usize, 109usize, 64usize, 110usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 13usize, 152usize, 3usize, 72usize, 162usize, 154usize, 112usize, 0usize, 4usize, 109usize];
const FN_274_GLOBALS: &[usize] = &[28usize, 24usize];
const FN_274_CALLEES: &[usize] = &[0usize, 73usize, 152usize, 13usize, 0usize, 59usize, 3usize, 116usize, 71usize, 110usize, 113usize, 155usize, 115usize, 113usize, 117usize, 118usize, 111usize, 11usize, 4usize, 154usize, 61usize, 74usize, 75usize];
const FN_275_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 152usize, 2usize];
const FN_276_CALLEES: &[usize] = &[0usize, 152usize, 13usize, 3usize, 4usize, 154usize, 112usize, 0usize, 162usize, 109usize, 71usize];
const FN_277_CALLEES: &[usize] = &[0usize, 13usize, 152usize, 3usize, 1usize, 4usize, 154usize, 112usize, 0usize, 162usize, 109usize, 71usize, 13usize];
const FN_278_CALLEES: &[usize] = &[0usize, 152usize, 72usize, 0usize];
const FN_279_CALLEES: &[usize] = &[0usize, 0usize, 152usize];
const FN_280_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 13usize, 72usize, 3usize, 154usize];
const FN_281_CALLEES: &[usize] = &[0usize, 162usize, 152usize, 71usize, 13usize, 3usize, 27usize, 72usize, 0usize, 143usize, 3usize, 116usize, 111usize, 114usize, 155usize, 0usize, 115usize, 111usize];
const FN_282_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 27usize, 152usize, 72usize, 0usize, 143usize, 3usize, 116usize, 111usize, 114usize, 155usize, 0usize, 115usize, 111usize, 162usize, 154usize];
const FN_283_GLOBALS: &[usize] = &[24usize];
const FN_283_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 114usize];
const FN_284_GLOBALS: &[usize] = &[28usize];
const FN_284_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 111usize];
const FN_285_GLOBALS: &[usize] = &[24usize];
const FN_285_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_286_GLOBALS: &[usize] = &[24usize];
const FN_286_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_287_CALLEES: &[usize] = &[0usize];
const FN_288_CALLEES: &[usize] = &[0usize];
const FN_289_CALLEES: &[usize] = &[0usize];
const FN_290_CALLEES: &[usize] = &[0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 105usize, 138usize, 104usize];
const FN_292_CALLEES: &[usize] = &[0usize, 152usize, 109usize];
const FN_293_CALLEES: &[usize] = &[0usize, 109usize];
const FN_294_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 152usize, 4usize, 4usize, 2usize, 154usize, 1usize, 155usize, 7usize, 109usize, 105usize];
const FN_295_CALLEES: &[usize] = &[0usize, 152usize, 112usize, 0usize, 162usize, 109usize, 71usize];
const FN_296_CALLEES: &[usize] = &[0usize, 111usize, 113usize, 155usize, 152usize, 0usize, 162usize, 72usize, 0usize, 0usize];
const FN_297_GLOBALS: &[usize] = &[24usize];
const FN_297_CALLEES: &[usize] = &[0usize, 112usize, 0usize, 59usize];
const FN_298_GLOBALS: &[usize] = &[28usize];
const FN_298_CALLEES: &[usize] = &[0usize, 59usize];
const FN_299_GLOBALS: &[usize] = &[24usize];
const FN_299_CALLEES: &[usize] = &[0usize, 152usize, 3usize, 116usize, 71usize, 111usize, 113usize, 155usize, 142usize, 2usize, 125usize, 112usize, 0usize, 59usize];
const FN_300_CALLEES: &[usize] = &[0usize, 71usize, 110usize, 152usize, 111usize, 3usize, 116usize, 111usize, 138usize, 155usize, 143usize, 64usize, 109usize, 140usize, 2usize, 125usize, 115usize, 126usize, 0usize, 162usize];
const FN_301_CALLEES: &[usize] = &[0usize, 152usize, 6usize];
const FN_302_GLOBALS: &[usize] = &[24usize];
const FN_302_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 8usize, 152usize];
const FN_303_GLOBALS: &[usize] = &[24usize, 28usize, 30usize, 26usize];
const FN_303_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 3usize, 119usize, 71usize, 110usize, 152usize, 109usize, 121usize, 144usize, 155usize, 111usize, 14usize, 4usize, 61usize, 120usize, 111usize, 113usize, 156usize, 2usize, 5usize, 2usize, 154usize];
const FN_304_CALLEES: &[usize] = &[0usize, 139usize, 152usize, 0usize];
const FN_305_CALLEES: &[usize] = &[0usize, 71usize, 152usize, 2usize, 4usize, 0usize, 111usize, 114usize, 155usize, 123usize, 3usize, 0usize, 162usize, 11usize];
const FN_306_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 3usize, 125usize];
const FN_307_CALLEES: &[usize] = &[0usize, 152usize, 72usize, 0usize];
const FN_308_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 152usize, 2usize, 1usize, 154usize];
const FN_309_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 13usize, 71usize, 27usize, 143usize, 3usize, 72usize, 26usize, 111usize, 113usize, 155usize, 156usize, 0usize, 162usize, 154usize];
const FN_310_CALLEES: &[usize] = &[0usize, 152usize, 117usize, 13usize, 14usize, 3usize, 0usize, 27usize, 143usize, 71usize, 154usize, 1usize, 123usize, 124usize, 127usize, 131usize, 155usize, 110usize, 4usize, 26usize];
const FN_311_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 26usize, 152usize, 5usize, 154usize];
const FN_312_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 155usize, 7usize, 152usize, 3usize, 154usize];
const FN_313_CALLEES: &[usize] = &[0usize, 2usize, 152usize, 0usize, 162usize, 13usize, 4usize, 7usize, 71usize, 4usize, 2usize, 154usize, 3usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 152usize, 3usize, 154usize, 155usize, 26usize, 4usize, 72usize, 108usize, 102usize, 4usize, 154usize];
const FN_315_CALLEES: &[usize] = &[0usize, 13usize, 108usize, 152usize, 102usize, 115usize, 26usize, 3usize, 154usize, 3usize, 27usize, 143usize];
const FN_316_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 162usize, 71usize];
const FN_317_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 162usize, 16usize];
const FN_318_GLOBALS: &[usize] = &[28usize, 24usize];
const FN_318_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 162usize];
const FN_319_GLOBALS: &[usize] = &[24usize];
const FN_319_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 152usize, 0usize, 3usize, 16usize];
const FN_320_GLOBALS: &[usize] = &[24usize];
const FN_320_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 152usize, 0usize, 16usize, 143usize, 3usize, 3usize, 4usize, 154usize];
const FN_321_CALLEES: &[usize] = &[0usize, 2usize, 152usize, 0usize, 162usize, 17usize, 3usize, 3usize];
const FN_322_GLOBALS: &[usize] = &[24usize];
const FN_322_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 152usize, 0usize, 17usize, 3usize, 5usize, 3usize];
const FN_323_GLOBALS: &[usize] = &[24usize, 28usize];
const FN_323_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 152usize, 0usize, 118usize, 16usize, 3usize, 61usize, 119usize, 154usize];
const FN_324_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 162usize, 17usize, 3usize, 3usize, 2usize, 0usize, 13usize, 8usize, 4usize, 154usize];
const FN_325_CALLEES: &[usize] = &[0usize, 2usize, 152usize, 0usize, 162usize, 0usize, 8usize, 15usize, 129usize, 13usize, 3usize, 3usize, 16usize, 4usize, 2usize, 3usize, 154usize];
const FN_326_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 152usize, 3usize, 154usize];
const FN_327_CALLEES: &[usize] = &[0usize, 112usize, 152usize, 0usize, 162usize, 1usize, 2usize, 15usize, 0usize, 8usize, 131usize, 18usize, 4usize, 110usize, 111usize, 3usize, 2usize];
const FN_328_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 162usize, 13usize, 3usize, 8usize, 4usize, 154usize];
const FN_329_CALLEES: &[usize] = &[0usize, 13usize, 152usize, 3usize, 3usize, 4usize, 154usize];
const FN_330_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 152usize, 154usize, 155usize, 2usize, 1usize, 154usize];
const FN_331_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 152usize, 0usize, 162usize, 0usize, 8usize, 15usize, 129usize, 109usize, 27usize, 108usize, 3usize, 4usize, 154usize];
const FN_332_GLOBALS: &[usize] = &[24usize];
const FN_332_CALLEES: &[usize] = &[0usize, 129usize, 126usize, 152usize, 13usize, 28usize, 72usize, 0usize, 71usize, 111usize, 113usize, 155usize, 156usize, 0usize, 162usize, 5usize, 112usize, 59usize, 140usize, 4usize, 0usize, 4usize, 27usize, 110usize, 4usize, 3usize, 154usize, 1usize, 134usize, 134usize, 127usize];
const FN_333_CALLEES: &[usize] = &[0usize, 152usize, 3usize, 72usize, 0usize, 71usize, 111usize, 114usize, 155usize, 15usize];
const FN_334_CALLEES: &[usize] = &[0usize, 152usize, 143usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 154usize, 1usize];
const FN_335_CALLEES: &[usize] = &[0usize, 71usize, 152usize, 5usize, 7usize, 2usize, 135usize, 5usize, 154usize, 7usize];
const FN_336_CALLEES: &[usize] = &[0usize, 110usize];
const FN_337_GLOBALS: &[usize] = &[24usize];
const FN_337_CALLEES: &[usize] = &[0usize, 132usize, 152usize, 13usize, 28usize, 4usize, 27usize, 110usize, 4usize, 3usize, 154usize, 1usize, 120usize, 134usize, 130usize, 7usize, 72usize, 128usize, 129usize, 5usize, 155usize, 156usize, 112usize, 0usize, 59usize, 111usize, 113usize, 141usize, 4usize, 0usize, 7usize, 5usize, 136usize, 141usize, 29usize, 14usize, 132usize, 26usize, 129usize, 30usize, 2usize, 0usize, 4usize, 4usize, 0usize, 136usize, 31usize, 127usize, 137usize, 1usize];
const FN_338_GLOBALS: &[usize] = &[28usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 152usize, 3usize, 29usize, 2usize, 59usize, 76usize, 30usize, 154usize, 3usize, 71usize, 111usize, 72usize, 0usize, 114usize, 155usize, 156usize, 115usize, 126usize, 0usize, 162usize, 4usize, 113usize, 27usize, 108usize];
const FN_339_CALLEES: &[usize] = &[0usize, 13usize, 152usize, 3usize, 108usize, 4usize, 162usize, 154usize];
const FN_340_CALLEES: &[usize] = &[0usize, 13usize, 145usize];
const FN_341_GLOBALS: &[usize] = &[24usize, 31usize, 25usize];
const FN_341_CALLEES: &[usize] = &[0usize, 0usize, 2usize, 152usize, 122usize, 0usize, 4usize, 162usize, 116usize, 71usize, 114usize, 155usize, 113usize, 11usize, 113usize, 59usize, 115usize, 73usize, 2usize, 112usize, 2usize, 13usize, 3usize, 8usize, 4usize, 154usize, 12usize, 124usize, 26usize, 4usize, 114usize, 122usize, 121usize, 144usize, 117usize, 110usize, 5usize, 10usize, 128usize, 2usize, 0usize, 149usize, 8usize, 130usize, 11usize, 9usize, 137usize, 12usize, 13usize];
const FN_342_GLOBALS: &[usize] = &[24usize, 28usize, 30usize, 26usize];
const FN_342_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 119usize, 61usize, 120usize, 71usize, 111usize, 5usize, 2usize];
const FN_343_CALLEES: &[usize] = &[0usize, 152usize, 121usize, 155usize, 5usize];
const FN_344_CALLEES: &[usize] = &[0usize, 0usize];
const FN_345_CALLEES: &[usize] = &[0usize, 152usize, 13usize, 3usize, 154usize];
const FN_346_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 152usize, 110usize];
const FN_347_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 152usize, 110usize, 13usize, 4usize, 3usize, 154usize, 1usize];
const FN_348_CALLEES: &[usize] = &[0usize, 120usize, 13usize, 4usize, 3usize, 154usize];
const FN_349_GLOBALS: &[usize] = &[24usize];
const FN_349_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_350_CALLEES: &[usize] = &[0usize, 109usize];
const FN_351_CALLEES: &[usize] = &[0usize, 13usize, 152usize, 3usize, 26usize, 4usize, 27usize, 4usize, 154usize, 1usize, 29usize, 14usize, 109usize, 120usize, 135usize, 30usize, 2usize, 0usize, 143usize];
const FN_352_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 133usize, 134usize, 132usize, 3usize, 154usize, 152usize];
const FN_353_CALLEES: &[usize] = &[0usize, 134usize, 13usize, 132usize, 133usize, 4usize, 154usize];
const FN_354_GLOBALS: &[usize] = &[24usize, 28usize];
const FN_354_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 152usize, 0usize, 118usize, 61usize, 119usize];
const FN_355_GLOBALS: &[usize] = &[24usize];
const FN_355_CALLEES: &[usize] = &[0usize, 117usize, 152usize, 1usize, 13usize, 72usize, 115usize, 132usize, 133usize, 0usize, 71usize, 111usize, 113usize, 155usize, 156usize, 0usize, 59usize, 1usize, 123usize, 3usize, 154usize, 124usize, 127usize, 131usize];
const FN_356_GLOBALS: &[usize] = &[24usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 152usize, 0usize];
const FN_357_CALLEES: &[usize] = &[0usize, 7usize, 152usize, 165usize];
const FN_358_CALLEES: &[usize] = &[0usize, 13usize, 152usize, 3usize, 72usize, 162usize, 154usize, 63usize, 83usize, 165usize, 109usize, 7usize, 64usize, 70usize];
const FN_359_CALLEES: &[usize] = &[0usize, 156usize, 152usize, 64usize, 109usize];
const FN_360_CALLEES: &[usize] = &[0usize, 12usize, 145usize];
const FN_361_CALLEES: &[usize] = &[0usize, 83usize, 152usize, 165usize, 109usize, 7usize, 64usize, 70usize];
const FN_362_CALLEES: &[usize] = &[0usize, 152usize, 64usize, 109usize];
const FN_363_CALLEES: &[usize] = &[0usize, 152usize, 102usize, 63usize, 7usize, 5usize, 154usize, 139usize];
const FN_364_CALLEES: &[usize] = &[0usize, 140usize, 122usize, 152usize, 63usize, 12usize];
const FN_365_CALLEES: &[usize] = &[0usize, 4usize, 152usize, 162usize, 7usize, 71usize, 4usize, 2usize, 4usize, 2usize, 154usize];
const FN_366_CALLEES: &[usize] = &[0usize, 1usize, 158usize, 159usize, 155usize];
const FN_367_CALLEES: &[usize] = &[0usize, 152usize, 72usize, 0usize, 71usize, 111usize, 114usize, 155usize, 146usize, 147usize];
const FN_368_CALLEES: &[usize] = &[0usize, 152usize, 3usize, 71usize, 111usize, 114usize, 155usize, 146usize, 147usize];
const FN_369_GLOBALS: &[usize] = &[24usize];
const FN_369_CALLEES: &[usize] = &[0usize, 112usize, 0usize, 59usize, 2usize, 3usize, 147usize, 7usize, 152usize, 5usize, 136usize, 154usize, 13usize, 3usize, 65usize, 4usize, 8usize, 66usize];
const FN_370_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 152usize, 3usize, 154usize];
const FN_371_CALLEES: &[usize] = &[0usize, 148usize, 63usize, 152usize, 13usize, 3usize, 66usize, 4usize, 67usize, 6usize, 154usize];
const FN_372_GLOBALS: &[usize] = &[28usize];
const FN_372_CALLEES: &[usize] = &[0usize, 59usize];
const FN_373_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_373_CALLEES: &[usize] = &[0usize, 162usize, 152usize, 71usize, 2usize, 61usize, 4usize];
const FN_374_GLOBALS: &[usize] = &[24usize, 28usize];
const FN_374_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 152usize, 109usize, 61usize, 13usize, 3usize, 154usize];
const FN_375_CALLEES: &[usize] = &[0usize, 26usize, 152usize, 108usize];
const FN_376_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 154usize];
const FN_377_GLOBALS: &[usize] = &[24usize];
const FN_377_CALLEES: &[usize] = &[0usize, 152usize, 0usize, 59usize, 109usize];
const FN_378_GLOBALS: &[usize] = &[24usize];
const FN_378_CALLEES: &[usize] = &[0usize, 2usize, 152usize, 109usize, 0usize, 14usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 154usize];
const FN_379_GLOBALS: &[usize] = &[24usize, 28usize];
const FN_379_CALLEES: &[usize] = &[0usize, 2usize, 152usize, 109usize, 0usize, 21usize, 8usize, 14usize, 59usize, 61usize, 19usize, 142usize, 11usize, 0usize, 102usize];
const FN_380_GLOBALS: &[usize] = &[24usize, 25usize];
const FN_380_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 0usize, 150usize, 152usize, 109usize, 14usize, 59usize, 3usize, 71usize, 2usize, 4usize, 20usize, 19usize, 1usize, 154usize, 8usize, 121usize, 155usize, 0usize, 11usize, 9usize, 11usize, 21usize];
const FN_381_CALLEES: &[usize] = &[0usize, 107usize, 121usize, 106usize, 152usize];
const FN_382_CALLEES: &[usize] = &[152usize];
const FN_404_CALLEES: &[usize] = &[152usize];
const FN_405_CALLEES: &[usize] = &[152usize];
const FN_408_CALLEES: &[usize] = &[152usize];
const FN_411_CALLEES: &[usize] = &[149usize];
const FN_413_CALLEES: &[usize] = &[152usize];
const FN_416_CALLEES: &[usize] = &[152usize];
const FN_425_CALLEES: &[usize] = &[152usize];
const FN_426_CALLEES: &[usize] = &[152usize];
const FN_429_CALLEES: &[usize] = &[152usize];
const FN_431_CALLEES: &[usize] = &[152usize];
const FN_433_CALLEES: &[usize] = &[152usize];
const FN_434_CALLEES: &[usize] = &[152usize];
const FN_435_CALLEES: &[usize] = &[162usize];
const FN_437_CALLEES: &[usize] = &[161usize];
const FN_438_CALLEES: &[usize] = &[152usize];
const FN_440_CALLEES: &[usize] = &[152usize];
const FN_444_CALLEES: &[usize] = &[152usize];
const FN_445_CALLEES: &[usize] = &[152usize];
const FN_447_CALLEES: &[usize] = &[152usize];
const FN_448_CALLEES: &[usize] = &[152usize];
const FN_451_CALLEES: &[usize] = &[152usize];
const FN_454_CALLEES: &[usize] = &[0usize, 152usize, 151usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_73b22c86974f, step: None, globals: &[], callees: FN_277_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8b1879040661, step: None, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f322e9d48b53, step: None, globals: &[], callees: FN_329_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_aae20f87b9e1, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d888033f3f6e, step: None, globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c8a674d104ae, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_7b0537c5e408, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2967f42caf0e, step: None, globals: FN_274_GLOBALS, callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a508b4d106af, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_5ebed7ce0a49, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fca6a0b6ce17, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_e2b0e1f8be43, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_3979c3ef66c9, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_9c33bf677977, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea_step), globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_9cbf2fde2971, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_9cbf2fde2971_step), globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9fe34d5bc31d, step: None, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_12::ChunkFns::f_6ca61b68a7d7, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_80a15ee5b56a, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2290ff3ab7fc, step: None, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_601ad6c8a246, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_989ecb741d5a, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e2e8725c1754, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7ac76c637f62, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_b833a93f6e03, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_6b514a5ef125, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60_step), globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_479c389a72ee, step: None, globals: &[], callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_c06952c00bac, step: None, globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_2eb67990b5d1, step: None, globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181_step), globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_3fba3dcf2d48, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_e5e266eea04b, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_6c8a1c3df591, step: None, globals: &[], callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_653f4790895f, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_773fe50b5b26, step: None, globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_ff9b01edaef7, step: None, globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_c012487b593c, step: None, globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2bee69eae73b, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_24f235dea10b, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_7734a6f3d3fe, step: None, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_411_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_433_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ea0ab680c7cd, step: None, globals: &[], callees: FN_325_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a76883250b4e, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_270_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab299085f3bb, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_f2fab9d527d6, step: None, globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_570c08eb9cbc, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3735255d0a27, step: None, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_434_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f31bc0eb602c, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32ce52164137, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_a7eaab79b88b, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_fa439deffdb7, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_ad5cdad4da24, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_63d63a138a99, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_45337339ce72, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fbb25452354f, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_001f4118f1df, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18_step), globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f95b1a847a80, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_413c0a0d9362, step: None, globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_10080e617c5e, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c6a762959ff0, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_447_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_448_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_99132d0baba5, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_206a9173bcd0, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_445_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_95410fcf1b60, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7c50f761e7a0, step: None, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0165bc20e83f, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2a5a8902b3f5, step: None, globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9dddb3681d3, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_541c00244dce, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_541c00244dce_step), globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_c767fa04848e, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_3219266306c2, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_3219266306c2_step), globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0b3c6368c0de, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_0b3c6368c0de_step), globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0883221743ac, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f421848d31f9, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_f421848d31f9_step), globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_595e50ea54fe, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_595e50ea54fe_step), globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e897de20b721, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4182f7698bfd, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400_step), globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_28593beb22d2, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_b716be86fba7, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_ef343691739d, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed_step), globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7e56b8999f70, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_89107073595b, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ecaafb90cd9f, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_108f16cb088f, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_7a9967c0887e, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_9935e3da7590, step: None, globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bee9cbbe507f, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_3b06666e1c75, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_e88298083e10, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_4f56dd360f45, step: None, globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_419c1a3b749d, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f5831a29d2f0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_f5831a29d2f0_step), globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_12::ChunkFns::f_c11aa2594200, step: None, globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_957b733432c1, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_d2d6fb73299e, step: None, globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_29730114ec2d, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_754b80282c2c, step: None, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab09ab8e028e, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5da9459ad39f, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_43dde9e70384, step: None, globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_438_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_344_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_451_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_444_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_54f14a3913fb, step: None, globals: FN_251_GLOBALS, callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_454_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_242584f0625b, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_RET_I32,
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
    (1116720u128, [0x7a, 0x52, 0x4d, 0xa8, 0xc9, 0xc6, 0x6b, 0xc3, 0xec, 0x18, 0x0d, 0xdd, 0xbc, 0x4d, 0x0f, 0x09, 0x15, 0x5d, 0x2b, 0xfe, 0x8e, 0x40, 0xff, 0x46, 0x55, 0xa8, 0x0c, 0x60, 0x76, 0x6e, 0xee, 0x96]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590004986",
    accounting_version: 2u32,
    wasm_sha256: [0xac, 0x73, 0xd7, 0x8a, 0x49, 0x8e, 0xf3, 0x7f, 0x05, 0x34, 0xb0, 0x2b, 0xb5, 0x3c, 0x33, 0x34, 0x81, 0xe4, 0xf9, 0x7c, 0xa8, 0x23, 0x52, 0x99, 0x9f, 0x8b, 0x45, 0xf7, 0x5c, 0x4e, 0x00, 0xe9],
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

pub mod desc_1 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize];
const FN_0_CALLEES: &[usize] = &[154usize];
const FN_1_CALLEES: &[usize] = &[0usize, 154usize];
const FN_2_CALLEES: &[usize] = &[0usize, 154usize];
const FN_3_CALLEES: &[usize] = &[0usize, 154usize];
const FN_4_CALLEES: &[usize] = &[0usize, 154usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 154usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 154usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 154usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 154usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 154usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 154usize];
const FN_12_CALLEES: &[usize] = &[0usize, 148usize];
const FN_13_CALLEES: &[usize] = &[0usize, 148usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 154usize];
const FN_19_CALLEES: &[usize] = &[0usize, 154usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 154usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 148usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 154usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 154usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 154usize];
const FN_29_CALLEES: &[usize] = &[0usize, 154usize];
const FN_30_CALLEES: &[usize] = &[0usize, 154usize];
const FN_31_CALLEES: &[usize] = &[0usize, 154usize];
const FN_32_CALLEES: &[usize] = &[0usize, 154usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 149usize, 0usize, 154usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 149usize, 1usize, 154usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 154usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 154usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 149usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 149usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 150usize];
const FN_40_CALLEES: &[usize] = &[0usize, 150usize];
const FN_41_CALLEES: &[usize] = &[0usize, 150usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 149usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 154usize, 149usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 148usize, 154usize, 2usize, 155usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 151usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 154usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 154usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 154usize];
const FN_58_CALLEES: &[usize] = &[0usize, 154usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 154usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 154usize];
const FN_64_CALLEES: &[usize] = &[0usize, 154usize];
const FN_65_CALLEES: &[usize] = &[0usize, 154usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 154usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 154usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 154usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 154usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 154usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 154usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 154usize];
const FN_73_CALLEES: &[usize] = &[0usize, 152usize];
const FN_74_CALLEES: &[usize] = &[0usize, 152usize];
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
const FN_84_CALLEES: &[usize] = &[0usize, 152usize, 154usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 152usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 152usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 154usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 154usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 154usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 152usize, 154usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 152usize, 154usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 154usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 154usize];
const FN_96_CALLEES: &[usize] = &[0usize, 154usize];
const FN_97_CALLEES: &[usize] = &[0usize, 154usize];
const FN_98_CALLEES: &[usize] = &[0usize, 154usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 149usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 152usize];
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
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 22usize, 8usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 154usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 154usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 154usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 154usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 154usize, 22usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 154usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 154usize, 0usize, 148usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 154usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 154usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 154usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 154usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 154usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 1usize, 8usize, 0usize, 0usize, 1usize, 156usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 22usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 157usize];
const FN_136_CALLEES: &[usize] = &[0usize, 153usize];
const FN_137_CALLEES: &[usize] = &[0usize, 153usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 154usize];
const FN_143_CALLEES: &[usize] = &[0usize, 154usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 22usize, 8usize, 1usize, 0usize, 156usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 22usize, 1usize, 2usize, 8usize, 1usize, 156usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 154usize, 1usize, 24usize, 22usize, 23usize, 0usize, 8usize, 0usize, 0usize, 156usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 23usize, 2usize, 22usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 154usize, 22usize, 24usize, 2usize, 1usize, 8usize, 0usize, 156usize, 34usize, 1usize, 149usize, 0usize, 0usize, 155usize, 23usize, 156usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 154usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 154usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 154usize];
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
const FN_165_CALLEES: &[usize] = &[0usize, 154usize];
const FN_166_CALLEES: &[usize] = &[0usize, 154usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_170_CALLEES: &[usize] = &[0usize, 154usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 149usize, 150usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 157usize, 0usize, 149usize, 150usize, 53usize, 9usize, 20usize, 158usize, 158usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 156usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 156usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 154usize, 25usize, 159usize, 1usize, 160usize, 161usize, 162usize, 0usize, 19usize, 17usize, 157usize, 150usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 25usize, 159usize, 154usize, 3usize, 163usize, 164usize, 161usize, 1usize, 0usize, 156usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 154usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 154usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 25usize, 56usize, 59usize, 60usize, 156usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 156usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 148usize, 54usize, 55usize, 154usize, 13usize, 3usize, 12usize, 8usize, 150usize, 1usize, 20usize, 2usize, 23usize, 156usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 25usize, 162usize, 150usize, 158usize, 2usize, 156usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 26usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 154usize, 26usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 154usize, 7usize, 1usize, 156usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 154usize, 26usize, 59usize, 13usize, 156usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 154usize, 26usize, 59usize, 60usize, 61usize, 7usize, 156usize, 149usize, 158usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 154usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 154usize, 1usize, 5usize, 69usize, 7usize, 156usize, 149usize, 158usize, 158usize, 162usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 25usize, 159usize, 160usize, 161usize, 162usize];
const FN_200_CALLEES: &[usize] = &[0usize, 154usize, 9usize, 165usize, 166usize, 7usize, 25usize, 5usize, 0usize, 156usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 26usize, 154usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 10usize, 154usize];
const FN_204_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 26usize, 3usize, 1usize, 156usize, 2usize, 10usize, 167usize];
const FN_205_CALLEES: &[usize] = &[0usize, 154usize, 2usize, 0usize, 1usize, 13usize, 4usize, 26usize, 156usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize, 163usize, 164usize, 160usize];
const FN_208_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_208_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_209_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_210_CALLEES: &[usize] = &[0usize, 59usize];
const FN_211_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 59usize, 74usize, 2usize, 0usize, 0usize, 1usize, 154usize];
const FN_212_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize, 1usize, 8usize];
const FN_213_GLOBALS: &[usize] = &[5usize];
const FN_213_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 154usize, 3usize, 156usize];
const FN_214_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 54usize, 3usize, 156usize];
const FN_215_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 10usize, 3usize, 8usize, 154usize, 156usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 1usize, 13usize, 4usize, 156usize];
const FN_217_CALLEES: &[usize] = &[0usize, 77usize, 13usize, 2usize, 1usize, 3usize, 156usize, 1usize, 10usize, 169usize, 154usize];
const FN_218_CALLEES: &[usize] = &[0usize, 104usize];
const FN_219_CALLEES: &[usize] = &[0usize, 75usize];
const FN_220_GLOBALS: &[usize] = &[5usize];
const FN_220_CALLEES: &[usize] = &[0usize, 63usize, 159usize, 64usize, 154usize];
const FN_221_CALLEES: &[usize] = &[0usize, 159usize];
const FN_222_CALLEES: &[usize] = &[0usize, 71usize, 154usize, 3usize, 3usize, 7usize];
const FN_223_CALLEES: &[usize] = &[0usize, 71usize, 154usize, 3usize];
const FN_224_CALLEES: &[usize] = &[0usize, 81usize, 154usize];
const FN_225_CALLEES: &[usize] = &[0usize, 81usize, 154usize];
const FN_226_CALLEES: &[usize] = &[0usize, 81usize, 154usize];
const FN_227_CALLEES: &[usize] = &[0usize, 81usize, 154usize];
const FN_228_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 154usize];
const FN_229_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 72usize];
const FN_230_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 13usize, 72usize];
const FN_231_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 6usize, 72usize];
const FN_232_CALLEES: &[usize] = &[0usize, 154usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_233_CALLEES: &[usize] = &[0usize, 154usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_234_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 154usize, 3usize, 156usize];
const FN_235_CALLEES: &[usize] = &[0usize, 154usize, 148usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 156usize, 91usize];
const FN_236_CALLEES: &[usize] = &[0usize, 154usize, 72usize, 13usize, 0usize, 3usize, 156usize, 91usize];
const FN_237_CALLEES: &[usize] = &[0usize, 7usize, 154usize, 71usize, 148usize, 9usize, 4usize, 3usize];
const FN_238_CALLEES: &[usize] = &[0usize, 75usize, 154usize, 94usize];
const FN_239_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 92usize, 170usize, 76usize];
const FN_240_CALLEES: &[usize] = &[0usize, 7usize, 154usize, 71usize, 148usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_241_CALLEES: &[usize] = &[0usize, 75usize, 154usize, 97usize];
const FN_242_CALLEES: &[usize] = &[0usize, 81usize, 154usize, 93usize, 170usize, 0usize, 92usize, 76usize];
const FN_243_CALLEES: &[usize] = &[0usize, 154usize];
const FN_244_CALLEES: &[usize] = &[0usize];
const FN_245_CALLEES: &[usize] = &[0usize];
const FN_246_CALLEES: &[usize] = &[0usize, 63usize];
const FN_247_CALLEES: &[usize] = &[0usize, 64usize, 154usize];
const FN_248_CALLEES: &[usize] = &[0usize];
const FN_249_CALLEES: &[usize] = &[0usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_GLOBALS: &[usize] = &[28usize, 24usize];
const FN_252_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_253_GLOBALS: &[usize] = &[29usize];
const FN_253_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 3usize, 156usize];
const FN_254_CALLEES: &[usize] = &[0usize, 26usize, 154usize];
const FN_255_CALLEES: &[usize] = &[0usize, 25usize, 154usize];
const FN_256_CALLEES: &[usize] = &[0usize, 13usize, 88usize, 3usize, 156usize];
const FN_257_CALLEES: &[usize] = &[0usize, 110usize, 13usize, 154usize, 3usize, 168usize, 156usize];
const FN_258_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize];
const FN_259_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize];
const FN_260_CALLEES: &[usize] = &[0usize, 1usize, 161usize];
const FN_261_CALLEES: &[usize] = &[0usize, 148usize];
const FN_262_CALLEES: &[usize] = &[0usize, 110usize, 13usize, 4usize, 3usize, 156usize];
const FN_263_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_263_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_264_GLOBALS: &[usize] = &[25usize];
const FN_264_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_265_CALLEES: &[usize] = &[0usize, 2usize, 10usize, 154usize];
const FN_266_CALLEES: &[usize] = &[0usize, 154usize, 165usize, 111usize, 0usize, 168usize, 4usize, 13usize, 3usize, 156usize];
const FN_267_GLOBALS: &[usize] = &[25usize];
const FN_267_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_268_GLOBALS: &[usize] = &[25usize];
const FN_268_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_269_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize, 111usize, 165usize, 71usize, 113usize];
const FN_270_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 154usize, 168usize, 3usize, 156usize];
const FN_271_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize];
const FN_272_CALLEES: &[usize] = &[0usize, 26usize, 154usize, 108usize];
const FN_273_CALLEES: &[usize] = &[0usize, 26usize, 154usize, 13usize, 4usize, 3usize, 156usize, 1usize];
const FN_274_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 154usize, 63usize, 80usize, 171usize, 111usize, 64usize, 112usize, 0usize];
const FN_275_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 72usize, 168usize, 156usize, 112usize, 0usize, 4usize, 111usize];
const FN_276_GLOBALS: &[usize] = &[28usize, 25usize];
const FN_276_CALLEES: &[usize] = &[0usize, 73usize, 154usize, 13usize, 0usize, 59usize, 3usize, 118usize, 0usize, 160usize, 4usize, 2usize, 10usize, 3usize, 1usize, 156usize];
const FN_277_CALLEES: &[usize] = &[0usize, 113usize, 161usize, 154usize, 2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 3usize, 4usize, 156usize, 112usize, 0usize, 168usize, 111usize, 165usize, 71usize];
const FN_279_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 1usize, 4usize, 156usize, 112usize, 0usize, 168usize, 111usize, 71usize, 13usize];
const FN_280_CALLEES: &[usize] = &[0usize, 154usize, 72usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 0usize, 154usize];
const FN_282_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 13usize, 72usize, 3usize, 156usize];
const FN_283_CALLEES: &[usize] = &[0usize, 168usize, 154usize, 71usize, 13usize, 3usize, 27usize, 72usize, 1usize, 110usize, 111usize, 2usize, 2usize];
const FN_284_GLOBALS: &[usize] = &[29usize];
const FN_284_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 154usize, 27usize, 72usize, 1usize, 110usize, 111usize, 2usize, 2usize];
const FN_285_GLOBALS: &[usize] = &[25usize];
const FN_285_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 116usize];
const FN_286_GLOBALS: &[usize] = &[28usize];
const FN_286_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 113usize];
const FN_287_GLOBALS: &[usize] = &[25usize];
const FN_287_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_288_GLOBALS: &[usize] = &[25usize];
const FN_288_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_289_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_289_CALLEES: &[usize] = &[0usize, 73usize, 154usize, 13usize, 0usize, 59usize, 3usize, 118usize, 71usize, 110usize, 2usize, 160usize, 11usize, 4usize, 156usize];
const FN_290_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_290_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 3usize, 154usize, 61usize, 156usize];
const FN_291_GLOBALS: &[usize] = &[25usize];
const FN_291_CALLEES: &[usize] = &[0usize, 71usize, 110usize, 154usize, 113usize, 161usize, 0usize, 59usize, 117usize, 115usize, 119usize, 120usize, 111usize, 5usize, 160usize, 6usize];
const FN_292_GLOBALS: &[usize] = &[25usize];
const FN_292_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_293_GLOBALS: &[usize] = &[25usize];
const FN_293_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_294_GLOBALS: &[usize] = &[28usize, 25usize];
const FN_294_CALLEES: &[usize] = &[0usize, 0usize, 154usize, 0usize, 61usize, 59usize, 0usize];
const FN_295_CALLEES: &[usize] = &[0usize, 0usize, 154usize, 0usize];
const FN_296_CALLEES: &[usize] = &[0usize, 71usize, 110usize, 108usize, 154usize, 113usize, 161usize, 115usize, 119usize, 120usize, 109usize, 111usize, 2usize];
const FN_297_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 0usize, 71usize, 148usize, 3usize, 156usize];
const FN_298_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 116usize, 71usize, 113usize, 114usize, 160usize, 0usize, 148usize, 3usize, 156usize];
const FN_299_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 115usize, 113usize, 111usize, 72usize, 0usize, 71usize, 114usize, 160usize, 0usize, 168usize, 116usize, 148usize, 3usize, 156usize];
const FN_300_CALLEES: &[usize] = &[0usize];
const FN_301_CALLEES: &[usize] = &[0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 102usize, 138usize, 101usize];
const FN_303_CALLEES: &[usize] = &[0usize, 154usize, 111usize];
const FN_304_CALLEES: &[usize] = &[0usize, 109usize];
const FN_305_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 154usize, 4usize, 4usize, 2usize, 156usize, 1usize, 160usize, 9usize, 109usize, 105usize];
const FN_306_CALLEES: &[usize] = &[0usize, 154usize, 112usize, 0usize, 168usize, 111usize, 71usize];
const FN_307_CALLEES: &[usize] = &[0usize, 113usize, 113usize, 160usize, 154usize, 0usize, 168usize, 72usize, 0usize, 0usize];
const FN_308_GLOBALS: &[usize] = &[25usize];
const FN_308_CALLEES: &[usize] = &[0usize, 114usize, 0usize, 59usize];
const FN_309_GLOBALS: &[usize] = &[28usize];
const FN_309_CALLEES: &[usize] = &[0usize, 59usize];
const FN_310_GLOBALS: &[usize] = &[25usize];
const FN_310_CALLEES: &[usize] = &[0usize, 154usize, 3usize, 116usize, 71usize, 113usize, 113usize, 160usize, 142usize, 2usize, 125usize, 114usize, 0usize, 59usize];
const FN_311_CALLEES: &[usize] = &[0usize, 71usize, 110usize, 154usize, 111usize, 3usize, 116usize, 113usize, 17usize, 160usize];
const FN_312_CALLEES: &[usize] = &[0usize, 154usize, 8usize];
const FN_313_GLOBALS: &[usize] = &[25usize];
const FN_313_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 10usize, 154usize];
const FN_314_GLOBALS: &[usize] = &[25usize, 28usize, 30usize, 26usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 3usize, 105usize, 71usize, 0usize, 160usize, 154usize, 4usize, 61usize, 106usize, 113usize, 1usize, 5usize, 2usize, 156usize];
const FN_315_CALLEES: &[usize] = &[0usize, 139usize, 154usize, 0usize];
const FN_316_CALLEES: &[usize] = &[0usize, 71usize, 154usize, 2usize, 4usize, 0usize, 113usize, 114usize, 160usize, 123usize, 3usize, 0usize, 168usize, 11usize];
const FN_317_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 3usize, 125usize];
const FN_318_CALLEES: &[usize] = &[0usize, 154usize, 72usize, 0usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 154usize, 2usize, 1usize, 156usize];
const FN_320_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 13usize, 71usize, 27usize, 148usize, 3usize, 72usize, 26usize, 113usize, 113usize, 160usize, 161usize, 0usize, 168usize, 156usize];
const FN_321_CALLEES: &[usize] = &[0usize, 154usize, 117usize, 13usize, 14usize, 3usize, 0usize, 27usize, 148usize, 71usize, 156usize, 3usize, 123usize, 124usize, 127usize, 131usize, 160usize, 110usize, 4usize, 26usize];
const FN_322_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 26usize, 154usize, 5usize, 156usize];
const FN_323_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 160usize, 9usize, 154usize, 3usize, 156usize];
const FN_324_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 0usize, 168usize, 13usize, 4usize, 7usize, 71usize, 4usize, 2usize, 156usize, 3usize];
const FN_325_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 159usize, 160usize, 26usize, 4usize, 72usize, 110usize, 102usize, 4usize, 156usize];
const FN_326_CALLEES: &[usize] = &[0usize, 13usize, 110usize, 154usize, 102usize, 115usize, 26usize, 3usize, 156usize, 5usize, 27usize, 148usize];
const FN_327_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize, 71usize];
const FN_328_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize, 16usize];
const FN_329_GLOBALS: &[usize] = &[28usize, 25usize];
const FN_329_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 168usize];
const FN_330_GLOBALS: &[usize] = &[25usize];
const FN_330_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 154usize, 0usize, 3usize, 16usize];
const FN_331_GLOBALS: &[usize] = &[25usize];
const FN_331_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 154usize, 0usize, 16usize, 148usize, 3usize, 3usize, 4usize, 156usize];
const FN_332_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 0usize, 168usize, 17usize, 3usize, 3usize];
const FN_333_GLOBALS: &[usize] = &[25usize];
const FN_333_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 154usize, 0usize, 17usize, 3usize, 7usize, 3usize];
const FN_334_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 154usize, 0usize, 118usize, 16usize, 3usize, 61usize, 119usize, 156usize];
const FN_335_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize, 17usize, 3usize, 3usize, 2usize, 0usize, 13usize, 10usize, 4usize, 156usize];
const FN_336_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 0usize, 168usize, 0usize, 10usize, 15usize, 129usize, 13usize, 3usize, 3usize, 16usize, 6usize, 4usize, 5usize, 156usize];
const FN_337_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 154usize, 3usize, 156usize];
const FN_338_CALLEES: &[usize] = &[0usize, 114usize, 154usize, 0usize, 168usize, 1usize, 2usize, 15usize, 0usize, 10usize, 131usize, 18usize, 6usize, 110usize, 111usize, 5usize, 4usize];
const FN_339_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize, 13usize, 3usize, 10usize, 4usize, 156usize];
const FN_340_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 5usize, 4usize, 156usize];
const FN_341_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 154usize, 159usize, 160usize, 2usize, 1usize, 156usize];
const FN_342_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 154usize, 0usize, 168usize, 0usize, 10usize, 15usize, 129usize, 109usize, 27usize, 108usize, 3usize, 4usize, 156usize];
const FN_343_GLOBALS: &[usize] = &[25usize];
const FN_343_CALLEES: &[usize] = &[0usize, 129usize, 126usize, 154usize, 13usize, 28usize, 72usize, 0usize, 71usize, 113usize, 113usize, 160usize, 161usize, 0usize, 168usize, 7usize, 114usize, 59usize, 140usize, 6usize, 3usize, 4usize, 27usize, 110usize, 4usize, 3usize, 156usize, 1usize, 134usize, 134usize, 127usize];
const FN_344_CALLEES: &[usize] = &[0usize, 154usize, 3usize, 72usize, 0usize, 71usize, 113usize, 114usize, 160usize, 15usize];
const FN_345_CALLEES: &[usize] = &[0usize, 154usize, 148usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 156usize, 1usize];
const FN_346_CALLEES: &[usize] = &[0usize, 71usize, 154usize, 5usize, 7usize, 2usize, 135usize, 5usize, 156usize, 7usize];
const FN_347_CALLEES: &[usize] = &[0usize, 110usize];
const FN_348_CALLEES: &[usize] = &[0usize, 132usize, 154usize, 18usize, 19usize, 152usize, 20usize];
const FN_349_GLOBALS: &[usize] = &[28usize];
const FN_349_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 29usize, 2usize, 59usize, 107usize, 30usize, 156usize, 3usize, 71usize, 113usize, 72usize, 0usize, 114usize, 160usize, 161usize, 117usize, 126usize, 0usize, 168usize, 4usize, 113usize, 27usize, 108usize];
const FN_350_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 110usize, 4usize, 168usize, 156usize];
const FN_351_CALLEES: &[usize] = &[0usize, 15usize, 145usize];
const FN_352_GLOBALS: &[usize] = &[31usize, 24usize, 25usize];
const FN_352_CALLEES: &[usize] = &[0usize, 0usize, 146usize, 154usize, 147usize, 0usize, 168usize, 116usize, 122usize, 121usize, 144usize, 160usize, 117usize, 110usize, 124usize, 165usize, 122usize, 5usize, 12usize, 128usize, 4usize, 0usize, 149usize, 9usize];
const FN_353_GLOBALS: &[usize] = &[25usize, 28usize, 30usize, 26usize];
const FN_353_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 105usize, 61usize, 106usize, 71usize, 113usize, 5usize, 2usize];
const FN_354_CALLEES: &[usize] = &[0usize, 154usize, 121usize, 160usize, 7usize];
const FN_355_CALLEES: &[usize] = &[0usize, 0usize];
const FN_356_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 3usize, 156usize];
const FN_357_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 154usize, 110usize];
const FN_358_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 154usize, 110usize, 13usize, 4usize, 3usize, 156usize, 1usize];
const FN_359_CALLEES: &[usize] = &[0usize, 120usize, 13usize, 4usize, 3usize, 156usize];
const FN_360_GLOBALS: &[usize] = &[25usize];
const FN_360_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_361_CALLEES: &[usize] = &[0usize, 109usize];
const FN_362_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 26usize, 4usize, 27usize, 4usize, 156usize, 1usize, 29usize, 14usize, 109usize, 120usize, 135usize, 30usize, 2usize, 0usize, 148usize];
const FN_363_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 133usize, 134usize, 132usize, 3usize, 156usize, 154usize];
const FN_364_CALLEES: &[usize] = &[0usize, 134usize, 13usize, 132usize, 133usize, 4usize, 156usize];
const FN_365_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_365_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 154usize, 0usize, 118usize, 61usize, 119usize];
const FN_366_GLOBALS: &[usize] = &[25usize];
const FN_366_CALLEES: &[usize] = &[0usize, 117usize, 154usize, 1usize, 13usize, 72usize, 115usize, 132usize, 133usize, 0usize, 71usize, 113usize, 113usize, 160usize, 161usize, 0usize, 59usize, 3usize, 123usize, 3usize, 156usize, 124usize, 127usize, 131usize];
const FN_367_GLOBALS: &[usize] = &[25usize];
const FN_367_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 154usize, 0usize];
const FN_368_CALLEES: &[usize] = &[0usize, 9usize, 154usize, 171usize];
const FN_369_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 72usize, 168usize, 156usize, 63usize, 80usize, 171usize, 111usize, 9usize, 64usize, 70usize];
const FN_370_CALLEES: &[usize] = &[0usize, 161usize, 154usize, 64usize, 111usize];
const FN_371_CALLEES: &[usize] = &[0usize, 14usize, 145usize];
const FN_372_CALLEES: &[usize] = &[0usize, 80usize, 154usize, 171usize, 111usize, 9usize, 64usize, 70usize];
const FN_373_CALLEES: &[usize] = &[0usize, 154usize, 64usize, 111usize];
const FN_374_CALLEES: &[usize] = &[0usize, 154usize, 102usize, 63usize, 7usize, 5usize, 156usize, 139usize];
const FN_375_CALLEES: &[usize] = &[0usize, 140usize, 122usize, 154usize, 63usize, 14usize];
const FN_376_CALLEES: &[usize] = &[0usize, 4usize, 154usize, 168usize, 7usize, 71usize, 4usize, 2usize, 4usize, 2usize, 156usize];
const FN_377_CALLEES: &[usize] = &[0usize, 1usize, 163usize, 164usize, 160usize];
const FN_378_CALLEES: &[usize] = &[0usize, 154usize, 72usize, 0usize, 71usize, 113usize, 114usize, 160usize, 146usize, 147usize];
const FN_379_CALLEES: &[usize] = &[0usize, 154usize, 3usize, 71usize, 113usize, 114usize, 160usize, 146usize, 147usize];
const FN_380_GLOBALS: &[usize] = &[25usize];
const FN_380_CALLEES: &[usize] = &[0usize, 114usize, 0usize, 59usize, 2usize, 3usize, 147usize, 7usize, 154usize, 5usize, 136usize, 156usize, 13usize, 3usize, 65usize, 4usize, 10usize, 66usize];
const FN_381_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 154usize, 3usize, 156usize];
const FN_382_CALLEES: &[usize] = &[0usize, 148usize, 63usize, 154usize, 13usize, 3usize, 66usize, 4usize, 67usize, 6usize, 156usize];
const FN_383_GLOBALS: &[usize] = &[28usize];
const FN_383_CALLEES: &[usize] = &[0usize, 59usize];
const FN_384_GLOBALS: &[usize] = &[24usize, 28usize];
const FN_384_CALLEES: &[usize] = &[0usize, 168usize, 154usize, 71usize, 2usize, 61usize, 4usize];
const FN_385_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_385_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 154usize, 111usize, 165usize, 61usize, 13usize, 3usize, 156usize];
const FN_386_CALLEES: &[usize] = &[0usize, 26usize, 154usize, 108usize];
const FN_387_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 156usize];
const FN_388_GLOBALS: &[usize] = &[25usize];
const FN_388_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 59usize, 111usize];
const FN_389_GLOBALS: &[usize] = &[25usize];
const FN_389_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 111usize, 0usize, 16usize, 165usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 156usize];
const FN_390_GLOBALS: &[usize] = &[25usize];
const FN_390_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 111usize, 0usize, 21usize, 10usize, 16usize, 0usize, 1usize, 0usize, 102usize];
const FN_391_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 0usize, 150usize, 154usize, 165usize, 111usize, 1usize, 16usize, 59usize, 0usize, 4usize, 71usize, 2usize, 3usize, 145usize, 20usize, 0usize, 1usize, 0usize, 144usize, 1usize, 11usize, 21usize, 10usize, 156usize];
const FN_392_CALLEES: &[usize] = &[0usize, 138usize, 160usize, 154usize, 161usize, 143usize, 64usize, 111usize, 140usize, 2usize, 125usize, 117usize, 126usize, 0usize, 168usize, 8usize];
const FN_393_CALLEES: &[usize] = &[0usize, 110usize, 154usize, 111usize, 121usize, 144usize, 161usize, 111usize, 14usize, 0usize];
const FN_394_GLOBALS: &[usize] = &[25usize];
const FN_394_CALLEES: &[usize] = &[0usize, 110usize, 154usize, 111usize, 113usize, 160usize, 161usize, 0usize, 59usize, 111usize, 121usize, 144usize, 165usize, 2usize, 14usize, 0usize];
const FN_395_GLOBALS: &[usize] = &[25usize];
const FN_395_CALLEES: &[usize] = &[0usize, 132usize, 154usize, 72usize, 128usize, 129usize, 7usize, 160usize, 161usize, 114usize, 0usize, 59usize, 113usize, 113usize, 141usize, 6usize, 3usize, 13usize, 7usize, 5usize, 136usize, 156usize, 3usize];
const FN_396_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 1usize, 133usize, 120usize, 134usize, 3usize, 132usize, 27usize, 130usize, 9usize, 7usize, 156usize];
const FN_397_CALLEES: &[usize] = &[0usize, 29usize, 14usize, 132usize, 26usize, 154usize, 129usize, 30usize, 2usize, 0usize, 4usize, 156usize];
const FN_398_CALLEES: &[usize] = &[0usize, 29usize, 14usize, 26usize, 154usize, 30usize, 2usize, 0usize, 4usize, 156usize];
const FN_399_CALLEES: &[usize] = &[0usize, 141usize, 8usize, 4usize, 26usize, 154usize, 0usize, 4usize, 0usize, 29usize, 31usize, 2usize, 13usize, 30usize, 3usize, 156usize, 136usize];
const FN_400_CALLEES: &[usize] = &[0usize, 141usize, 13usize, 29usize, 2usize, 154usize, 14usize, 0usize, 4usize, 26usize, 30usize, 156usize, 3usize];
const FN_401_CALLEES: &[usize] = &[0usize, 151usize, 29usize, 13usize, 30usize, 154usize, 26usize, 14usize, 31usize, 2usize, 0usize, 156usize, 3usize, 134usize, 136usize];
const FN_402_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 132usize, 110usize];
const FN_403_CALLEES: &[usize] = &[0usize, 1usize, 143usize, 13usize, 127usize, 137usize, 4usize, 154usize, 3usize, 156usize, 141usize, 29usize, 30usize, 26usize, 2usize, 4usize];
const FN_404_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_404_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 21usize, 154usize, 61usize, 19usize, 142usize, 111usize];
const FN_405_GLOBALS: &[usize] = &[25usize];
const FN_405_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 154usize, 165usize, 111usize, 21usize, 1usize, 11usize];
const FN_406_GLOBALS: &[usize] = &[25usize];
const FN_406_CALLEES: &[usize] = &[0usize, 19usize, 154usize, 2usize, 0usize, 16usize, 1usize, 13usize, 4usize, 3usize, 156usize, 10usize];
const FN_407_GLOBALS: &[usize] = &[25usize];
const FN_407_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 19usize, 154usize, 165usize, 111usize, 1usize, 13usize, 4usize, 3usize, 156usize];
const FN_408_CALLEES: &[usize] = &[0usize, 121usize, 160usize, 154usize, 0usize, 10usize, 13usize, 11usize];
const FN_409_CALLEES: &[usize] = &[0usize, 154usize, 16usize];
const FN_410_CALLEES: &[usize] = &[0usize, 154usize];
const FN_411_GLOBALS: &[usize] = &[25usize];
const FN_411_CALLEES: &[usize] = &[0usize, 154usize, 111usize, 1usize, 0usize, 59usize];
const FN_412_CALLEES: &[usize] = &[0usize, 154usize, 16usize, 165usize, 111usize];
const FN_413_GLOBALS: &[usize] = &[25usize];
const FN_413_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 111usize, 0usize, 4usize, 168usize, 118usize, 71usize, 114usize, 160usize, 115usize, 11usize, 165usize, 113usize, 59usize, 117usize, 73usize, 2usize];
const FN_414_CALLEES: &[usize] = &[0usize, 114usize, 154usize, 165usize, 111usize, 0usize, 168usize, 71usize, 2usize, 4usize, 13usize, 3usize, 10usize, 4usize, 156usize, 12usize, 124usize, 26usize, 4usize];
const FN_415_CALLEES: &[usize] = &[0usize, 154usize, 160usize, 59usize, 128usize, 121usize, 165usize, 111usize, 137usize, 10usize, 130usize, 14usize, 15usize, 13usize];
const FN_416_GLOBALS: &[usize] = &[25usize];
const FN_416_CALLEES: &[usize] = &[0usize, 114usize, 0usize, 59usize, 10usize, 130usize, 160usize, 13usize, 11usize, 5usize, 154usize];
const FN_417_CALLEES: &[usize] = &[0usize, 104usize, 121usize, 103usize, 154usize];
const FN_418_CALLEES: &[usize] = &[154usize];
const FN_440_CALLEES: &[usize] = &[154usize];
const FN_441_CALLEES: &[usize] = &[154usize];
const FN_444_CALLEES: &[usize] = &[154usize];
const FN_447_CALLEES: &[usize] = &[154usize];
const FN_449_CALLEES: &[usize] = &[154usize];
const FN_452_CALLEES: &[usize] = &[154usize];
const FN_461_CALLEES: &[usize] = &[154usize];
const FN_462_CALLEES: &[usize] = &[154usize];
const FN_465_CALLEES: &[usize] = &[154usize];
const FN_467_CALLEES: &[usize] = &[154usize];
const FN_468_CALLEES: &[usize] = &[154usize];
const FN_470_CALLEES: &[usize] = &[154usize];
const FN_471_CALLEES: &[usize] = &[154usize];
const FN_472_CALLEES: &[usize] = &[168usize];
const FN_474_CALLEES: &[usize] = &[167usize];
const FN_475_CALLEES: &[usize] = &[154usize];
const FN_477_CALLEES: &[usize] = &[154usize];
const FN_481_CALLEES: &[usize] = &[154usize];
const FN_482_CALLEES: &[usize] = &[154usize];
const FN_484_CALLEES: &[usize] = &[154usize];
const FN_485_CALLEES: &[usize] = &[154usize];
const FN_488_CALLEES: &[usize] = &[154usize];
const FN_491_CALLEES: &[usize] = &[0usize, 154usize, 153usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_73b22c86974f, step: None, globals: &[], callees: FN_279_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4d1d87f7b5d9, step: None, globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411_step), globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9bdb6ea79e7a, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8b1879040661, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f322e9d48b53, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_99faf14cf36b, step: None, globals: &[], callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_269ed3315896, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5b6ec500f6f8, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_aae20f87b9e1, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d888033f3f6e, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c8a674d104ae, step: None, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_ef3400598853, step: None, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e29cdabad067, step: None, globals: &[], callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_de04eb10e466, step: None, globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_7676718a1ff2, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_7676718a1ff2_step), globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e5a4fbbfe0d2, step: None, globals: &[], callees: FN_408_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_fba7e0fac21e, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_fba7e0fac21e_step), globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_7b0537c5e408, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_80606daed8d6, step: None, globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b7287a47fc28, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f3d2425ae32b, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_5ebed7ce0a49, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5854868cae17, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_e2b0e1f8be43, step: None, globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9a30be9d1c9f, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_9c33bf677977, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea_step), globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_9cbf2fde2971, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_9cbf2fde2971_step), globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_7b5065e5ca9e, step: None, globals: &[], callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8632e649eff6, step: None, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0a2ec038fe0c, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_808a68e84229, step: None, globals: &[], callees: FN_403_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_c65cceba152b, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_c65cceba152b_step), globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_017b432a0e82, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_2372f2198261, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_2372f2198261_step), globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_2a9dc758cb9d, step: None, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_15f8c38bc8e0, step: None, globals: &[], callees: FN_410_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_291006025f05, step: None, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_78f4ffb165fa, step: None, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e876147b5c3d, step: None, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_3ab216b11d29, step: None, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_601ad6c8a246, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_921fd9359060, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7ac76c637f62, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_b833a93f6e03, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_6b514a5ef125, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60_step), globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_479c389a72ee, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_c06952c00bac, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_2eb67990b5d1, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_3fba3dcf2d48, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_e5e266eea04b, step: None, globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_6c8a1c3df591, step: None, globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_653f4790895f, step: None, globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_773fe50b5b26, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_ff9b01edaef7, step: None, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_c012487b593c, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2bee69eae73b, step: None, globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_24f235dea10b, step: None, globals: &[], callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_7734a6f3d3fe, step: None, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_053205d29a06, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0717950c6984, step: None, globals: &[], callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_32aca949f823, step: None, globals: &[], callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_144e254f3ab4, step: None, globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_33ae85314f77, step: None, globals: &[], callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_447_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_472_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_474_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_477_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_452_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_462_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_465_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_470_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ea0ab680c7cd, step: None, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a76883250b4e, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_272_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_83da63fdf23a, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2f8fe88af663, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4a753edb6153, step: None, globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ca2f44c9c36d, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab299085f3bb, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_f2fab9d527d6, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_570c08eb9cbc, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3735255d0a27, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_471_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f31bc0eb602c, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c0c764e47833, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_cdc4be7dc6a1, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_63d63a138a99, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_45337339ce72, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fbb25452354f, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_001f4118f1df, step: None, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18_step), globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f95b1a847a80, step: None, globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_63a6491eeea5, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_10080e617c5e, step: None, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c6a762959ff0, step: None, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_484_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_99132d0baba5, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_206a9173bcd0, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_482_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_dc95c29e6249, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7c50f761e7a0, step: None, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0165bc20e83f, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2a5a8902b3f5, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_237_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_ef343691739d, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_95410fcf1b60, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e897de20b721, step: None, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4182f7698bfd, step: None, globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400_step), globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_28593beb22d2, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_b716be86fba7, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed_step), globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7e56b8999f70, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_89107073595b, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ecaafb90cd9f, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_108f16cb088f, step: None, globals: &[], callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_7a9967c0887e, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_9935e3da7590, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bee9cbbe507f, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_3b06666e1c75, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_e88298083e10, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_4f56dd360f45, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_419c1a3b749d, step: None, globals: &[], callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_04f3ae870579, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_04f3ae870579_step), globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_12::ChunkFns::f_c11aa2594200, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_957b733432c1, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_d2d6fb73299e, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_29730114ec2d, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_754b80282c2c, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab09ab8e028e, step: None, globals: &[], callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5da9459ad39f, step: None, globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_43dde9e70384, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_368ecd2ab853, step: None, globals: &[], callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_d0618fd14acc, step: None, globals: &[], callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_475_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0033e871dc28, step: None, globals: &[], callees: FN_398_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_488_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_461_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_481_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_54f14a3913fb, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_491_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_242584f0625b, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I64_I64_I32_I32_RET_I32,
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
    (1116720u128, [0xc3, 0xfc, 0xa5, 0xa4, 0x24, 0xd0, 0xcc, 0x88, 0xfc, 0x01, 0xfe, 0x2c, 0xec, 0x03, 0x6a, 0x55, 0xdf, 0x03, 0x83, 0x1f, 0xe4, 0xae, 0xf3, 0x27, 0x28, 0xec, 0xcb, 0xac, 0x86, 0xaf, 0xcd, 0xe0]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590006825",
    accounting_version: 2u32,
    wasm_sha256: [0xfc, 0x0a, 0x69, 0x7c, 0x4f, 0xf4, 0x6f, 0x35, 0x37, 0xd8, 0xe9, 0xa2, 0x85, 0x49, 0xbf, 0x76, 0x5c, 0xda, 0x97, 0xa6, 0xe8, 0x4b, 0x6a, 0xb8, 0xdc, 0xaa, 0xdc, 0x67, 0xfa, 0xb6, 0xec, 0xb3],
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

pub mod desc_2 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize];
const FN_0_CALLEES: &[usize] = &[154usize];
const FN_1_CALLEES: &[usize] = &[0usize, 154usize];
const FN_2_CALLEES: &[usize] = &[0usize, 154usize];
const FN_3_CALLEES: &[usize] = &[0usize, 154usize];
const FN_4_CALLEES: &[usize] = &[0usize, 154usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 154usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 154usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 154usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 154usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 154usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 154usize];
const FN_12_CALLEES: &[usize] = &[0usize, 148usize];
const FN_13_CALLEES: &[usize] = &[0usize, 148usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 154usize];
const FN_19_CALLEES: &[usize] = &[0usize, 154usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 154usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 148usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 154usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 154usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 154usize];
const FN_29_CALLEES: &[usize] = &[0usize, 154usize];
const FN_30_CALLEES: &[usize] = &[0usize, 154usize];
const FN_31_CALLEES: &[usize] = &[0usize, 154usize];
const FN_32_CALLEES: &[usize] = &[0usize, 154usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 149usize, 0usize, 154usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 149usize, 1usize, 154usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 154usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 154usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 149usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 149usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 150usize];
const FN_40_CALLEES: &[usize] = &[0usize, 150usize];
const FN_41_CALLEES: &[usize] = &[0usize, 150usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 149usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 154usize, 149usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 148usize, 154usize, 2usize, 155usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 151usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 154usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 154usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 154usize];
const FN_58_CALLEES: &[usize] = &[0usize, 154usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 154usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 154usize];
const FN_64_CALLEES: &[usize] = &[0usize, 154usize];
const FN_65_CALLEES: &[usize] = &[0usize, 154usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 154usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 154usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 154usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 154usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 154usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 154usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 154usize];
const FN_73_CALLEES: &[usize] = &[0usize, 152usize];
const FN_74_CALLEES: &[usize] = &[0usize, 152usize];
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
const FN_84_CALLEES: &[usize] = &[0usize, 152usize, 154usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 152usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 152usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 154usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 154usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 154usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 152usize, 154usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 152usize, 154usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 154usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 154usize];
const FN_96_CALLEES: &[usize] = &[0usize, 154usize];
const FN_97_CALLEES: &[usize] = &[0usize, 154usize];
const FN_98_CALLEES: &[usize] = &[0usize, 154usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 149usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 152usize];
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
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 22usize, 8usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 154usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 154usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 154usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 154usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 154usize, 22usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 154usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 154usize, 0usize, 148usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 154usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 154usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 154usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 154usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 154usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 1usize, 8usize, 0usize, 0usize, 1usize, 156usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 22usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 157usize];
const FN_136_CALLEES: &[usize] = &[0usize, 153usize];
const FN_137_CALLEES: &[usize] = &[0usize, 153usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 154usize];
const FN_143_CALLEES: &[usize] = &[0usize, 154usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 22usize, 8usize, 1usize, 0usize, 156usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 22usize, 1usize, 2usize, 8usize, 1usize, 156usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 154usize, 1usize, 24usize, 22usize, 23usize, 0usize, 8usize, 0usize, 0usize, 156usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 23usize, 2usize, 22usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 154usize, 22usize, 24usize, 2usize, 1usize, 8usize, 0usize, 156usize, 34usize, 1usize, 149usize, 0usize, 0usize, 155usize, 23usize, 156usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 154usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 154usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 154usize];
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
const FN_165_CALLEES: &[usize] = &[0usize, 154usize];
const FN_166_CALLEES: &[usize] = &[0usize, 154usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_170_CALLEES: &[usize] = &[0usize, 154usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 149usize, 150usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 157usize, 0usize, 149usize, 150usize, 53usize, 9usize, 20usize, 158usize, 158usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 156usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 156usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 154usize, 25usize, 159usize, 1usize, 160usize, 161usize, 162usize, 0usize, 19usize, 17usize, 157usize, 150usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 25usize, 159usize, 154usize, 3usize, 163usize, 164usize, 161usize, 1usize, 0usize, 156usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 154usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 154usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 25usize, 56usize, 59usize, 60usize, 156usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 156usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 148usize, 54usize, 55usize, 154usize, 13usize, 3usize, 12usize, 8usize, 150usize, 1usize, 20usize, 2usize, 23usize, 156usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 25usize, 162usize, 150usize, 158usize, 2usize, 156usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 26usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 154usize, 26usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 154usize, 7usize, 1usize, 156usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 154usize, 26usize, 59usize, 13usize, 156usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 154usize, 26usize, 59usize, 60usize, 61usize, 7usize, 156usize, 149usize, 158usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 154usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 154usize, 1usize, 5usize, 69usize, 7usize, 156usize, 149usize, 158usize, 158usize, 162usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 25usize, 159usize, 160usize, 161usize, 162usize];
const FN_200_CALLEES: &[usize] = &[0usize, 154usize, 9usize, 165usize, 166usize, 7usize, 25usize, 5usize, 0usize, 156usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 26usize, 154usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 10usize, 154usize];
const FN_204_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 26usize, 3usize, 1usize, 156usize, 2usize, 10usize, 167usize];
const FN_205_CALLEES: &[usize] = &[0usize, 154usize, 2usize, 0usize, 1usize, 13usize, 4usize, 26usize, 156usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize, 163usize, 164usize, 160usize];
const FN_208_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_208_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_209_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_210_CALLEES: &[usize] = &[0usize, 59usize];
const FN_211_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 59usize, 74usize, 2usize, 0usize, 0usize, 1usize, 154usize];
const FN_212_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize, 1usize, 8usize];
const FN_213_GLOBALS: &[usize] = &[5usize];
const FN_213_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 154usize, 3usize, 156usize];
const FN_214_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 54usize, 3usize, 156usize];
const FN_215_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 10usize, 3usize, 8usize, 154usize, 156usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 1usize, 13usize, 4usize, 156usize];
const FN_217_CALLEES: &[usize] = &[0usize, 77usize, 13usize, 2usize, 1usize, 3usize, 156usize, 1usize, 10usize, 169usize, 154usize];
const FN_218_CALLEES: &[usize] = &[0usize, 104usize];
const FN_219_CALLEES: &[usize] = &[0usize, 75usize];
const FN_220_GLOBALS: &[usize] = &[5usize];
const FN_220_CALLEES: &[usize] = &[0usize, 63usize, 159usize, 64usize, 154usize];
const FN_221_CALLEES: &[usize] = &[0usize, 159usize];
const FN_222_CALLEES: &[usize] = &[0usize, 71usize, 154usize, 3usize, 3usize, 7usize];
const FN_223_CALLEES: &[usize] = &[0usize, 71usize, 154usize, 3usize];
const FN_224_CALLEES: &[usize] = &[0usize, 81usize, 154usize];
const FN_225_CALLEES: &[usize] = &[0usize, 81usize, 154usize];
const FN_226_CALLEES: &[usize] = &[0usize, 81usize, 154usize];
const FN_227_CALLEES: &[usize] = &[0usize, 81usize, 154usize];
const FN_228_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 154usize];
const FN_229_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 72usize];
const FN_230_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 13usize, 72usize];
const FN_231_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 6usize, 72usize];
const FN_232_CALLEES: &[usize] = &[0usize, 154usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_233_CALLEES: &[usize] = &[0usize, 154usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_234_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 154usize, 3usize, 156usize];
const FN_235_CALLEES: &[usize] = &[0usize, 154usize, 148usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 156usize, 91usize];
const FN_236_CALLEES: &[usize] = &[0usize, 154usize, 72usize, 13usize, 0usize, 3usize, 156usize, 91usize];
const FN_237_CALLEES: &[usize] = &[0usize, 7usize, 154usize, 71usize, 148usize, 9usize, 4usize, 3usize];
const FN_238_CALLEES: &[usize] = &[0usize, 75usize, 154usize, 94usize];
const FN_239_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 92usize, 170usize, 76usize];
const FN_240_CALLEES: &[usize] = &[0usize, 7usize, 154usize, 71usize, 148usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_241_CALLEES: &[usize] = &[0usize, 75usize, 154usize, 97usize];
const FN_242_CALLEES: &[usize] = &[0usize, 81usize, 154usize, 93usize, 170usize, 0usize, 92usize, 76usize];
const FN_243_CALLEES: &[usize] = &[0usize, 154usize];
const FN_244_CALLEES: &[usize] = &[0usize];
const FN_245_CALLEES: &[usize] = &[0usize];
const FN_246_CALLEES: &[usize] = &[0usize, 63usize];
const FN_247_CALLEES: &[usize] = &[0usize, 64usize, 154usize];
const FN_248_CALLEES: &[usize] = &[0usize];
const FN_249_CALLEES: &[usize] = &[0usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_GLOBALS: &[usize] = &[28usize, 24usize];
const FN_252_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_253_GLOBALS: &[usize] = &[29usize];
const FN_253_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 3usize, 156usize];
const FN_254_CALLEES: &[usize] = &[0usize, 26usize, 154usize];
const FN_255_CALLEES: &[usize] = &[0usize, 25usize, 154usize];
const FN_256_CALLEES: &[usize] = &[0usize, 13usize, 88usize, 3usize, 156usize];
const FN_257_CALLEES: &[usize] = &[0usize, 110usize, 13usize, 154usize, 3usize, 168usize, 156usize];
const FN_258_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize];
const FN_259_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize];
const FN_260_CALLEES: &[usize] = &[0usize, 1usize, 161usize];
const FN_261_CALLEES: &[usize] = &[0usize, 148usize];
const FN_262_CALLEES: &[usize] = &[0usize, 110usize, 13usize, 4usize, 3usize, 156usize];
const FN_263_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_263_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_264_GLOBALS: &[usize] = &[25usize];
const FN_264_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_265_CALLEES: &[usize] = &[0usize, 2usize, 10usize, 154usize];
const FN_266_CALLEES: &[usize] = &[0usize, 154usize, 165usize, 111usize, 0usize, 168usize, 4usize, 13usize, 3usize, 156usize];
const FN_267_GLOBALS: &[usize] = &[25usize];
const FN_267_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_268_GLOBALS: &[usize] = &[25usize];
const FN_268_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_269_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize, 165usize, 111usize, 71usize, 113usize];
const FN_270_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 154usize, 168usize, 3usize, 156usize];
const FN_271_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize];
const FN_272_CALLEES: &[usize] = &[0usize, 26usize, 154usize, 108usize];
const FN_273_CALLEES: &[usize] = &[0usize, 26usize, 154usize, 13usize, 4usize, 3usize, 156usize, 1usize];
const FN_274_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 154usize, 63usize, 80usize, 171usize, 111usize, 64usize, 112usize, 0usize];
const FN_275_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 72usize, 168usize, 156usize, 112usize, 0usize, 4usize, 111usize];
const FN_276_GLOBALS: &[usize] = &[28usize, 25usize];
const FN_276_CALLEES: &[usize] = &[0usize, 73usize, 154usize, 13usize, 0usize, 59usize, 3usize, 118usize, 0usize, 160usize, 4usize, 2usize, 10usize, 3usize, 1usize, 156usize];
const FN_277_CALLEES: &[usize] = &[0usize, 113usize, 161usize, 154usize, 2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 3usize, 4usize, 156usize, 112usize, 0usize, 168usize, 165usize, 111usize, 71usize];
const FN_279_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 1usize, 4usize, 156usize, 112usize, 0usize, 168usize, 111usize, 71usize, 165usize, 13usize];
const FN_280_CALLEES: &[usize] = &[0usize, 154usize, 72usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 0usize, 154usize];
const FN_282_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 13usize, 72usize, 3usize, 156usize];
const FN_283_CALLEES: &[usize] = &[0usize, 168usize, 154usize, 71usize, 13usize, 3usize, 27usize, 72usize, 1usize, 110usize, 111usize, 2usize, 2usize];
const FN_284_GLOBALS: &[usize] = &[29usize];
const FN_284_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 154usize, 27usize, 72usize, 1usize, 110usize, 111usize, 2usize, 2usize];
const FN_285_GLOBALS: &[usize] = &[25usize];
const FN_285_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 116usize];
const FN_286_GLOBALS: &[usize] = &[28usize];
const FN_286_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 113usize];
const FN_287_GLOBALS: &[usize] = &[25usize];
const FN_287_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_288_GLOBALS: &[usize] = &[25usize];
const FN_288_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_289_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_289_CALLEES: &[usize] = &[0usize, 73usize, 154usize, 13usize, 0usize, 59usize, 3usize, 118usize, 71usize, 110usize, 2usize, 160usize, 11usize, 4usize, 156usize];
const FN_290_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_290_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 3usize, 154usize, 61usize, 156usize];
const FN_291_GLOBALS: &[usize] = &[25usize];
const FN_291_CALLEES: &[usize] = &[0usize, 71usize, 110usize, 154usize, 113usize, 161usize, 0usize, 59usize, 117usize, 115usize, 119usize, 120usize, 111usize, 5usize, 160usize, 6usize];
const FN_292_GLOBALS: &[usize] = &[25usize];
const FN_292_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_293_GLOBALS: &[usize] = &[25usize];
const FN_293_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_294_GLOBALS: &[usize] = &[28usize, 25usize];
const FN_294_CALLEES: &[usize] = &[0usize, 0usize, 154usize, 0usize, 61usize, 59usize, 0usize];
const FN_295_CALLEES: &[usize] = &[0usize, 0usize, 154usize, 0usize];
const FN_296_CALLEES: &[usize] = &[0usize, 71usize, 110usize, 108usize, 154usize, 113usize, 161usize, 115usize, 119usize, 120usize, 109usize, 111usize, 2usize];
const FN_297_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 0usize, 71usize, 148usize, 3usize, 156usize];
const FN_298_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 116usize, 71usize, 113usize, 114usize, 160usize, 0usize, 148usize, 3usize, 156usize];
const FN_299_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 115usize, 113usize, 111usize, 72usize, 0usize, 71usize, 114usize, 160usize, 0usize, 168usize, 116usize, 148usize, 3usize, 156usize];
const FN_300_CALLEES: &[usize] = &[0usize];
const FN_301_CALLEES: &[usize] = &[0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 102usize, 138usize, 101usize];
const FN_303_CALLEES: &[usize] = &[0usize, 154usize, 111usize];
const FN_304_CALLEES: &[usize] = &[0usize, 109usize];
const FN_305_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 154usize, 4usize, 4usize, 2usize, 156usize, 1usize, 160usize, 9usize, 109usize, 105usize];
const FN_306_CALLEES: &[usize] = &[0usize, 154usize, 112usize, 0usize, 168usize, 111usize, 71usize];
const FN_307_CALLEES: &[usize] = &[0usize, 113usize, 113usize, 160usize, 154usize, 0usize, 168usize, 72usize, 0usize, 0usize];
const FN_308_GLOBALS: &[usize] = &[25usize];
const FN_308_CALLEES: &[usize] = &[0usize, 114usize, 0usize, 59usize];
const FN_309_GLOBALS: &[usize] = &[28usize];
const FN_309_CALLEES: &[usize] = &[0usize, 59usize];
const FN_310_GLOBALS: &[usize] = &[25usize];
const FN_310_CALLEES: &[usize] = &[0usize, 154usize, 3usize, 116usize, 71usize, 113usize, 113usize, 160usize, 142usize, 2usize, 125usize, 114usize, 0usize, 59usize];
const FN_311_CALLEES: &[usize] = &[0usize, 71usize, 110usize, 154usize, 111usize, 3usize, 116usize, 113usize, 17usize, 160usize];
const FN_312_CALLEES: &[usize] = &[0usize, 154usize, 8usize];
const FN_313_GLOBALS: &[usize] = &[25usize];
const FN_313_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 10usize, 154usize];
const FN_314_GLOBALS: &[usize] = &[25usize, 28usize, 30usize, 26usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 3usize, 105usize, 71usize, 0usize, 160usize, 154usize, 4usize, 61usize, 106usize, 113usize, 1usize, 5usize, 2usize, 156usize];
const FN_315_CALLEES: &[usize] = &[0usize, 139usize, 154usize, 0usize];
const FN_316_CALLEES: &[usize] = &[0usize, 71usize, 154usize, 2usize, 4usize, 0usize, 113usize, 114usize, 160usize, 123usize, 3usize, 0usize, 168usize, 11usize];
const FN_317_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 3usize, 125usize];
const FN_318_CALLEES: &[usize] = &[0usize, 154usize, 72usize, 0usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 154usize, 2usize, 1usize, 156usize];
const FN_320_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 13usize, 71usize, 27usize, 148usize, 3usize, 72usize, 26usize, 113usize, 113usize, 160usize, 161usize, 0usize, 168usize, 156usize];
const FN_321_CALLEES: &[usize] = &[0usize, 154usize, 117usize, 13usize, 14usize, 3usize, 0usize, 27usize, 148usize, 71usize, 156usize, 3usize, 123usize, 124usize, 127usize, 131usize, 160usize, 110usize, 4usize, 26usize];
const FN_322_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 26usize, 154usize, 5usize, 156usize];
const FN_323_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 160usize, 9usize, 154usize, 3usize, 156usize];
const FN_324_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 0usize, 168usize, 13usize, 4usize, 7usize, 71usize, 4usize, 2usize, 156usize, 3usize];
const FN_325_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 159usize, 160usize, 26usize, 4usize, 72usize, 110usize, 102usize, 4usize, 156usize];
const FN_326_CALLEES: &[usize] = &[0usize, 13usize, 110usize, 154usize, 102usize, 115usize, 26usize, 3usize, 156usize, 5usize, 27usize, 148usize];
const FN_327_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize, 71usize];
const FN_328_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize, 16usize];
const FN_329_GLOBALS: &[usize] = &[28usize, 25usize];
const FN_329_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 168usize];
const FN_330_GLOBALS: &[usize] = &[25usize];
const FN_330_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 154usize, 0usize, 3usize, 16usize];
const FN_331_GLOBALS: &[usize] = &[25usize];
const FN_331_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 154usize, 0usize, 16usize, 148usize, 3usize, 3usize, 4usize, 156usize];
const FN_332_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 0usize, 168usize, 17usize, 3usize, 3usize];
const FN_333_GLOBALS: &[usize] = &[25usize];
const FN_333_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 154usize, 0usize, 17usize, 3usize, 7usize, 3usize];
const FN_334_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 59usize, 2usize, 154usize, 0usize, 118usize, 16usize, 3usize, 61usize, 119usize, 156usize];
const FN_335_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize, 17usize, 3usize, 3usize, 2usize, 0usize, 13usize, 10usize, 4usize, 156usize];
const FN_336_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 0usize, 168usize, 0usize, 10usize, 15usize, 129usize, 13usize, 3usize, 3usize, 16usize, 6usize, 4usize, 5usize, 156usize];
const FN_337_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 154usize, 3usize, 156usize];
const FN_338_CALLEES: &[usize] = &[0usize, 114usize, 154usize, 0usize, 168usize, 1usize, 2usize, 15usize, 0usize, 10usize, 131usize, 18usize, 6usize, 110usize, 111usize, 5usize, 4usize];
const FN_339_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 168usize, 13usize, 3usize, 10usize, 4usize, 156usize];
const FN_340_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 5usize, 4usize, 156usize];
const FN_341_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 154usize, 159usize, 160usize, 2usize, 1usize, 156usize];
const FN_342_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 154usize, 0usize, 168usize, 0usize, 10usize, 15usize, 129usize, 109usize, 27usize, 108usize, 3usize, 4usize, 156usize];
const FN_343_GLOBALS: &[usize] = &[25usize];
const FN_343_CALLEES: &[usize] = &[0usize, 129usize, 126usize, 154usize, 13usize, 28usize, 72usize, 0usize, 71usize, 113usize, 113usize, 160usize, 161usize, 0usize, 168usize, 7usize, 114usize, 59usize, 140usize, 6usize, 3usize, 4usize, 27usize, 110usize, 4usize, 3usize, 156usize, 1usize, 134usize, 134usize, 127usize];
const FN_344_CALLEES: &[usize] = &[0usize, 154usize, 3usize, 72usize, 0usize, 71usize, 113usize, 114usize, 160usize, 15usize];
const FN_345_CALLEES: &[usize] = &[0usize, 154usize, 148usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 156usize, 1usize];
const FN_346_CALLEES: &[usize] = &[0usize, 71usize, 154usize, 5usize, 7usize, 2usize, 135usize, 5usize, 156usize, 7usize];
const FN_347_CALLEES: &[usize] = &[0usize, 110usize];
const FN_348_CALLEES: &[usize] = &[0usize, 132usize, 154usize, 18usize, 19usize, 152usize, 20usize];
const FN_349_GLOBALS: &[usize] = &[28usize];
const FN_349_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 29usize, 2usize, 59usize, 107usize, 30usize, 156usize, 3usize, 71usize, 113usize, 72usize, 0usize, 114usize, 160usize, 161usize, 117usize, 126usize, 0usize, 168usize, 4usize, 113usize, 27usize, 108usize];
const FN_350_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 110usize, 4usize, 168usize, 156usize];
const FN_351_CALLEES: &[usize] = &[0usize, 15usize, 145usize];
const FN_352_GLOBALS: &[usize] = &[31usize, 24usize, 25usize];
const FN_352_CALLEES: &[usize] = &[0usize, 0usize, 146usize, 154usize, 147usize, 0usize, 168usize, 116usize, 122usize, 121usize, 144usize, 160usize, 117usize, 110usize, 124usize, 165usize, 122usize, 5usize, 12usize, 128usize, 4usize, 0usize, 149usize, 9usize];
const FN_353_GLOBALS: &[usize] = &[25usize, 28usize, 30usize, 26usize];
const FN_353_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 105usize, 61usize, 106usize, 71usize, 113usize, 5usize, 2usize];
const FN_354_CALLEES: &[usize] = &[0usize, 154usize, 121usize, 160usize, 7usize];
const FN_355_CALLEES: &[usize] = &[0usize, 0usize];
const FN_356_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 3usize, 156usize];
const FN_357_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 154usize, 110usize];
const FN_358_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 154usize, 110usize, 13usize, 4usize, 3usize, 156usize, 1usize];
const FN_359_CALLEES: &[usize] = &[0usize, 120usize, 13usize, 4usize, 3usize, 156usize];
const FN_360_GLOBALS: &[usize] = &[25usize];
const FN_360_CALLEES: &[usize] = &[0usize, 0usize, 59usize];
const FN_361_CALLEES: &[usize] = &[0usize, 109usize];
const FN_362_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 26usize, 4usize, 27usize, 4usize, 156usize, 1usize, 29usize, 14usize, 109usize, 120usize, 135usize, 30usize, 2usize, 0usize, 148usize];
const FN_363_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 133usize, 134usize, 132usize, 3usize, 156usize, 154usize];
const FN_364_CALLEES: &[usize] = &[0usize, 134usize, 13usize, 132usize, 133usize, 4usize, 156usize];
const FN_365_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_365_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 154usize, 0usize, 118usize, 61usize, 119usize];
const FN_366_GLOBALS: &[usize] = &[25usize];
const FN_366_CALLEES: &[usize] = &[0usize, 117usize, 154usize, 1usize, 13usize, 72usize, 115usize, 132usize, 133usize, 0usize, 71usize, 113usize, 113usize, 160usize, 161usize, 0usize, 59usize, 3usize, 123usize, 3usize, 156usize, 124usize, 127usize, 131usize];
const FN_367_GLOBALS: &[usize] = &[25usize];
const FN_367_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 2usize, 154usize, 0usize];
const FN_368_CALLEES: &[usize] = &[0usize, 9usize, 154usize, 171usize];
const FN_369_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 3usize, 72usize, 168usize, 156usize, 63usize, 80usize, 171usize, 111usize, 9usize, 64usize, 165usize, 70usize];
const FN_370_CALLEES: &[usize] = &[0usize, 161usize, 154usize, 64usize, 111usize];
const FN_371_CALLEES: &[usize] = &[0usize, 14usize, 145usize];
const FN_372_CALLEES: &[usize] = &[0usize, 80usize, 154usize, 171usize, 111usize, 9usize, 64usize, 165usize, 70usize];
const FN_373_CALLEES: &[usize] = &[0usize, 154usize, 64usize, 111usize];
const FN_374_CALLEES: &[usize] = &[0usize, 154usize, 102usize, 63usize, 7usize, 5usize, 156usize, 139usize];
const FN_375_CALLEES: &[usize] = &[0usize, 140usize, 122usize, 154usize, 63usize, 14usize];
const FN_376_CALLEES: &[usize] = &[0usize, 4usize, 154usize, 168usize, 7usize, 71usize, 4usize, 2usize, 4usize, 2usize, 156usize];
const FN_377_CALLEES: &[usize] = &[0usize, 1usize, 163usize, 164usize, 160usize];
const FN_378_CALLEES: &[usize] = &[0usize, 154usize, 72usize, 0usize, 71usize, 113usize, 114usize, 160usize, 146usize, 147usize];
const FN_379_CALLEES: &[usize] = &[0usize, 154usize, 3usize, 71usize, 113usize, 114usize, 160usize, 146usize, 147usize];
const FN_380_GLOBALS: &[usize] = &[25usize];
const FN_380_CALLEES: &[usize] = &[0usize, 114usize, 0usize, 59usize, 2usize, 3usize, 147usize, 7usize, 154usize, 5usize, 136usize, 156usize, 13usize, 3usize, 65usize, 4usize, 10usize, 66usize];
const FN_381_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 154usize, 3usize, 156usize];
const FN_382_CALLEES: &[usize] = &[0usize, 148usize, 63usize, 154usize, 13usize, 3usize, 66usize, 4usize, 67usize, 6usize, 156usize];
const FN_383_GLOBALS: &[usize] = &[28usize];
const FN_383_CALLEES: &[usize] = &[0usize, 59usize];
const FN_384_GLOBALS: &[usize] = &[24usize, 28usize];
const FN_384_CALLEES: &[usize] = &[0usize, 168usize, 154usize, 71usize, 2usize, 61usize, 4usize];
const FN_385_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_385_CALLEES: &[usize] = &[0usize, 0usize, 59usize, 154usize, 111usize, 165usize, 61usize, 13usize, 3usize, 156usize];
const FN_386_CALLEES: &[usize] = &[0usize, 26usize, 154usize, 108usize];
const FN_387_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 156usize];
const FN_388_GLOBALS: &[usize] = &[25usize];
const FN_388_CALLEES: &[usize] = &[0usize, 154usize, 0usize, 59usize, 111usize, 165usize];
const FN_389_GLOBALS: &[usize] = &[25usize];
const FN_389_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 111usize, 0usize, 16usize, 165usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 156usize];
const FN_390_GLOBALS: &[usize] = &[25usize];
const FN_390_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 111usize, 0usize, 21usize, 10usize, 16usize, 0usize, 1usize, 0usize, 102usize];
const FN_391_GLOBALS: &[usize] = &[25usize, 24usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 0usize, 150usize, 154usize, 165usize, 111usize, 1usize, 16usize, 59usize, 0usize, 4usize, 71usize, 2usize, 3usize, 145usize, 20usize, 0usize, 1usize, 0usize, 144usize, 1usize, 11usize, 21usize, 10usize, 156usize];
const FN_392_CALLEES: &[usize] = &[0usize, 138usize, 160usize, 154usize, 161usize, 143usize, 64usize, 111usize, 140usize, 2usize, 125usize, 117usize, 126usize, 0usize, 168usize, 8usize];
const FN_393_CALLEES: &[usize] = &[0usize, 110usize, 154usize, 111usize, 121usize, 144usize, 161usize, 111usize, 14usize, 0usize];
const FN_394_GLOBALS: &[usize] = &[25usize];
const FN_394_CALLEES: &[usize] = &[0usize, 110usize, 154usize, 111usize, 113usize, 160usize, 161usize, 0usize, 59usize, 111usize, 165usize, 121usize, 144usize, 2usize, 14usize, 0usize];
const FN_395_GLOBALS: &[usize] = &[25usize];
const FN_395_CALLEES: &[usize] = &[0usize, 132usize, 154usize, 72usize, 128usize, 129usize, 7usize, 160usize, 161usize, 114usize, 0usize, 59usize, 113usize, 113usize, 141usize, 6usize, 3usize, 13usize, 7usize, 5usize, 136usize, 156usize, 3usize];
const FN_396_CALLEES: &[usize] = &[0usize, 13usize, 154usize, 1usize, 133usize, 120usize, 134usize, 3usize, 132usize, 27usize, 130usize, 9usize, 7usize, 156usize];
const FN_397_CALLEES: &[usize] = &[0usize, 29usize, 14usize, 132usize, 26usize, 154usize, 129usize, 30usize, 2usize, 0usize, 4usize, 156usize];
const FN_398_CALLEES: &[usize] = &[0usize, 29usize, 14usize, 26usize, 154usize, 30usize, 2usize, 0usize, 4usize, 156usize];
const FN_399_CALLEES: &[usize] = &[0usize, 141usize, 8usize, 4usize, 26usize, 154usize, 0usize, 4usize, 0usize, 29usize, 31usize, 2usize, 13usize, 30usize, 3usize, 156usize, 136usize];
const FN_400_CALLEES: &[usize] = &[0usize, 141usize, 13usize, 29usize, 2usize, 154usize, 14usize, 0usize, 4usize, 26usize, 30usize, 156usize, 3usize];
const FN_401_CALLEES: &[usize] = &[0usize, 151usize, 29usize, 13usize, 30usize, 154usize, 26usize, 14usize, 31usize, 2usize, 0usize, 156usize, 3usize, 134usize, 136usize];
const FN_402_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 132usize, 110usize];
const FN_403_CALLEES: &[usize] = &[0usize, 1usize, 143usize, 13usize, 127usize, 137usize, 4usize, 154usize, 3usize, 156usize, 141usize, 29usize, 30usize, 26usize, 2usize, 4usize];
const FN_404_GLOBALS: &[usize] = &[25usize, 28usize];
const FN_404_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 21usize, 154usize, 61usize, 19usize, 142usize, 165usize, 111usize];
const FN_405_GLOBALS: &[usize] = &[25usize];
const FN_405_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 154usize, 165usize, 111usize, 21usize, 1usize, 11usize];
const FN_406_GLOBALS: &[usize] = &[25usize];
const FN_406_CALLEES: &[usize] = &[0usize, 19usize, 154usize, 2usize, 0usize, 16usize, 1usize, 13usize, 4usize, 3usize, 156usize, 10usize];
const FN_407_GLOBALS: &[usize] = &[25usize];
const FN_407_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 59usize, 19usize, 154usize, 165usize, 111usize, 1usize, 13usize, 4usize, 3usize, 156usize];
const FN_408_CALLEES: &[usize] = &[0usize, 121usize, 160usize, 154usize, 0usize, 10usize, 13usize, 11usize];
const FN_409_CALLEES: &[usize] = &[0usize, 154usize, 16usize];
const FN_410_CALLEES: &[usize] = &[0usize, 154usize];
const FN_411_GLOBALS: &[usize] = &[25usize];
const FN_411_CALLEES: &[usize] = &[0usize, 154usize, 111usize, 1usize, 0usize, 59usize, 165usize];
const FN_412_CALLEES: &[usize] = &[0usize, 154usize, 16usize, 165usize, 111usize];
const FN_413_GLOBALS: &[usize] = &[25usize];
const FN_413_CALLEES: &[usize] = &[0usize, 2usize, 154usize, 111usize, 0usize, 4usize, 165usize, 168usize, 118usize, 71usize, 114usize, 160usize, 115usize, 11usize, 113usize, 59usize, 117usize, 73usize, 2usize];
const FN_414_CALLEES: &[usize] = &[0usize, 114usize, 154usize, 165usize, 111usize, 0usize, 168usize, 71usize, 2usize, 4usize, 13usize, 3usize, 10usize, 4usize, 156usize, 12usize, 124usize, 26usize, 4usize];
const FN_415_CALLEES: &[usize] = &[0usize, 154usize, 160usize, 59usize, 128usize, 121usize, 165usize, 111usize, 137usize, 10usize, 130usize, 14usize, 15usize, 13usize];
const FN_416_GLOBALS: &[usize] = &[25usize];
const FN_416_CALLEES: &[usize] = &[0usize, 114usize, 0usize, 59usize, 10usize, 130usize, 160usize, 13usize, 11usize, 5usize, 154usize];
const FN_417_CALLEES: &[usize] = &[0usize, 104usize, 121usize, 103usize, 154usize];
const FN_418_CALLEES: &[usize] = &[154usize];
const FN_440_CALLEES: &[usize] = &[154usize];
const FN_441_CALLEES: &[usize] = &[154usize];
const FN_444_CALLEES: &[usize] = &[154usize];
const FN_447_CALLEES: &[usize] = &[154usize];
const FN_449_CALLEES: &[usize] = &[154usize];
const FN_452_CALLEES: &[usize] = &[154usize];
const FN_461_CALLEES: &[usize] = &[154usize];
const FN_462_CALLEES: &[usize] = &[154usize];
const FN_465_CALLEES: &[usize] = &[154usize];
const FN_467_CALLEES: &[usize] = &[154usize];
const FN_468_CALLEES: &[usize] = &[154usize];
const FN_470_CALLEES: &[usize] = &[154usize];
const FN_471_CALLEES: &[usize] = &[154usize];
const FN_472_CALLEES: &[usize] = &[168usize];
const FN_474_CALLEES: &[usize] = &[167usize];
const FN_475_CALLEES: &[usize] = &[154usize];
const FN_477_CALLEES: &[usize] = &[154usize];
const FN_481_CALLEES: &[usize] = &[154usize];
const FN_482_CALLEES: &[usize] = &[154usize];
const FN_484_CALLEES: &[usize] = &[154usize];
const FN_485_CALLEES: &[usize] = &[154usize];
const FN_488_CALLEES: &[usize] = &[154usize];
const FN_491_CALLEES: &[usize] = &[0usize, 154usize, 153usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b817d5743d83, step: None, globals: &[], callees: FN_279_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4d1d87f7b5d9, step: None, globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411_step), globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9bdb6ea79e7a, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8b1879040661, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f322e9d48b53, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_58259e10b3f4, step: None, globals: &[], callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_269ed3315896, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5b6ec500f6f8, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_aae20f87b9e1, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d888033f3f6e, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c8a674d104ae, step: None, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_ef3400598853, step: None, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e29cdabad067, step: None, globals: &[], callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_de04eb10e466, step: None, globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_0a2ad6b6e83d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_0a2ad6b6e83d_step), globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e5a4fbbfe0d2, step: None, globals: &[], callees: FN_408_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_68912650549d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_68912650549d_step), globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_7b0537c5e408, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_80606daed8d6, step: None, globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b7287a47fc28, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f3d2425ae32b, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_5ebed7ce0a49, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5854868cae17, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_e2b0e1f8be43, step: None, globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9a30be9d1c9f, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_9c33bf677977, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea_step), globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_9cbf2fde2971, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_9cbf2fde2971_step), globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_7b5065e5ca9e, step: None, globals: &[], callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8632e649eff6, step: None, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0a2ec038fe0c, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_808a68e84229, step: None, globals: &[], callees: FN_403_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_290e9762e6bd, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_290e9762e6bd_step), globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_017b432a0e82, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_2372f2198261, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_2372f2198261_step), globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_ce19de1e72dc, step: None, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_15f8c38bc8e0, step: None, globals: &[], callees: FN_410_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_445379840fd2, step: None, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6608cb4c560c, step: None, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e876147b5c3d, step: None, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1f4cc8606439, step: None, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_601ad6c8a246, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b96fbe172a93, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7ac76c637f62, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_b833a93f6e03, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_6b514a5ef125, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60_step), globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_479c389a72ee, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_c06952c00bac, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_2eb67990b5d1, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_3fba3dcf2d48, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_e5e266eea04b, step: None, globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_6c8a1c3df591, step: None, globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_653f4790895f, step: None, globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_773fe50b5b26, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_32ab3a3df080, step: None, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_332ff1f852b1, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2bee69eae73b, step: None, globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_24f235dea10b, step: None, globals: &[], callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_7734a6f3d3fe, step: None, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_053205d29a06, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0717950c6984, step: None, globals: &[], callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a50d91e910ff, step: None, globals: &[], callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_85a867fb57ca, step: None, globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_97a633bf710f, step: None, globals: &[], callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_447_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_472_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_474_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_477_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_452_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_462_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_465_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_470_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ea0ab680c7cd, step: None, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a76883250b4e, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_272_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_83da63fdf23a, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2f8fe88af663, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4a753edb6153, step: None, globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ca2f44c9c36d, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab299085f3bb, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_f2fab9d527d6, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_570c08eb9cbc, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3735255d0a27, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_471_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f31bc0eb602c, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1520f078f33c, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2dbdaa9f22ef, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_63d63a138a99, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_45337339ce72, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fbb25452354f, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_001f4118f1df, step: None, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18_step), globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f95b1a847a80, step: None, globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5774c63889f3, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_10080e617c5e, step: None, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_3313d7da4aa5, step: None, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_484_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_99132d0baba5, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_206a9173bcd0, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_482_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_ccdb77462f68, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7c50f761e7a0, step: None, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_0165bc20e83f, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2a5a8902b3f5, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_237_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_ef343691739d, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_95410fcf1b60, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e897de20b721, step: None, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4182f7698bfd, step: None, globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4a9140831400_step), globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_28593beb22d2, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_b716be86fba7, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed_step), globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7e56b8999f70, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_89107073595b, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ecaafb90cd9f, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_108f16cb088f, step: None, globals: &[], callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_7a9967c0887e, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_9935e3da7590, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bee9cbbe507f, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_3b06666e1c75, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_e88298083e10, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_4f56dd360f45, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_419c1a3b749d, step: None, globals: &[], callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_42491ba67e87, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_42491ba67e87_step), globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_12::ChunkFns::f_c11aa2594200, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_957b733432c1, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_d2d6fb73299e, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_29730114ec2d, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_754b80282c2c, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab09ab8e028e, step: None, globals: &[], callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5da9459ad39f, step: None, globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_43dde9e70384, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_368ecd2ab853, step: None, globals: &[], callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_d0618fd14acc, step: None, globals: &[], callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_475_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0033e871dc28, step: None, globals: &[], callees: FN_398_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_488_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_461_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_481_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_54f14a3913fb, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_491_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_242584f0625b, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I64_I64_I32_I32_RET_I32,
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
    (1116720u128, [0x6c, 0xcf, 0x38, 0xb3, 0x4a, 0x9c, 0x69, 0x7c, 0x31, 0x96, 0x5a, 0x49, 0xa7, 0xdb, 0xa2, 0xc5, 0xce, 0xed, 0x91, 0x58, 0x28, 0x99, 0x97, 0xce, 0xea, 0xcf, 0x5c, 0xaf, 0xfc, 0xd7, 0x7c, 0xdf]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590013752",
    accounting_version: 2u32,
    wasm_sha256: [0x74, 0x07, 0x32, 0x41, 0x52, 0x1d, 0xba, 0x5e, 0x19, 0x51, 0xfb, 0x2c, 0xd7, 0x89, 0xa2, 0x69, 0x2c, 0x63, 0xfe, 0x25, 0x5b, 0xf2, 0x43, 0xbf, 0x32, 0x30, 0x2b, 0x56, 0xd7, 0xb1, 0x58, 0x7a],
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

pub mod desc_3 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize];
const FN_0_CALLEES: &[usize] = &[166usize];
const FN_1_CALLEES: &[usize] = &[0usize, 166usize];
const FN_2_CALLEES: &[usize] = &[0usize, 166usize];
const FN_3_CALLEES: &[usize] = &[0usize, 166usize];
const FN_4_CALLEES: &[usize] = &[0usize, 166usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 166usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 166usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 166usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 166usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 166usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 166usize];
const FN_12_CALLEES: &[usize] = &[0usize, 153usize];
const FN_13_CALLEES: &[usize] = &[0usize, 153usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 166usize];
const FN_19_CALLEES: &[usize] = &[0usize, 166usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 166usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 153usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 166usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 166usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 166usize];
const FN_29_CALLEES: &[usize] = &[0usize, 166usize];
const FN_30_CALLEES: &[usize] = &[0usize, 166usize];
const FN_31_CALLEES: &[usize] = &[0usize, 166usize];
const FN_32_CALLEES: &[usize] = &[0usize, 166usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 154usize, 0usize, 166usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 154usize, 1usize, 166usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 166usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 166usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 154usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 154usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 155usize];
const FN_40_CALLEES: &[usize] = &[0usize, 155usize];
const FN_41_CALLEES: &[usize] = &[0usize, 155usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 154usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 166usize, 154usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 153usize, 166usize, 2usize, 167usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 156usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 166usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 166usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 166usize];
const FN_58_CALLEES: &[usize] = &[0usize, 166usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 166usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 166usize];
const FN_64_CALLEES: &[usize] = &[0usize, 166usize];
const FN_65_CALLEES: &[usize] = &[0usize, 166usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 166usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 166usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 166usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 166usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 166usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 166usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 166usize];
const FN_73_CALLEES: &[usize] = &[0usize, 157usize];
const FN_74_CALLEES: &[usize] = &[0usize, 157usize];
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
const FN_84_CALLEES: &[usize] = &[0usize, 157usize, 166usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 157usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 157usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 166usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 166usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 166usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 157usize, 166usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 157usize, 166usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 166usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 166usize];
const FN_96_CALLEES: &[usize] = &[0usize, 166usize];
const FN_97_CALLEES: &[usize] = &[0usize, 166usize];
const FN_98_CALLEES: &[usize] = &[0usize, 166usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 154usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 157usize];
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
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 22usize, 9usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 166usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 166usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 166usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 166usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 166usize, 22usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 166usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 166usize, 0usize, 153usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 166usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 166usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 166usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 166usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 166usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 1usize, 8usize, 0usize, 0usize, 1usize, 168usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 22usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 169usize];
const FN_136_CALLEES: &[usize] = &[0usize, 158usize];
const FN_137_CALLEES: &[usize] = &[0usize, 158usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 166usize];
const FN_143_CALLEES: &[usize] = &[0usize, 166usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 22usize, 8usize, 1usize, 0usize, 168usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 22usize, 1usize, 2usize, 8usize, 1usize, 168usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 166usize, 1usize, 24usize, 22usize, 23usize, 0usize, 8usize, 0usize, 0usize, 168usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 23usize, 2usize, 22usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 166usize, 22usize, 24usize, 2usize, 1usize, 8usize, 0usize, 168usize, 34usize, 1usize, 154usize, 0usize, 0usize, 160usize, 23usize, 161usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 166usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 166usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 166usize];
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
const FN_165_CALLEES: &[usize] = &[0usize, 166usize];
const FN_166_CALLEES: &[usize] = &[0usize, 166usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_170_CALLEES: &[usize] = &[0usize, 166usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 154usize, 155usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 162usize, 0usize, 154usize, 155usize, 53usize, 9usize, 20usize, 170usize, 163usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 168usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 168usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 166usize, 25usize, 164usize, 1usize, 165usize, 166usize, 167usize, 0usize, 19usize, 17usize, 162usize, 155usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 25usize, 164usize, 166usize, 3usize, 168usize, 169usize, 166usize, 1usize, 0usize, 168usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 166usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 166usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 25usize, 56usize, 59usize, 60usize, 168usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 168usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 153usize, 54usize, 55usize, 166usize, 13usize, 3usize, 12usize, 8usize, 155usize, 1usize, 20usize, 2usize, 23usize, 168usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 25usize, 167usize, 155usize, 163usize, 2usize, 168usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 26usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 166usize, 26usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 166usize, 7usize, 1usize, 168usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 166usize, 26usize, 59usize, 13usize, 168usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 166usize, 26usize, 59usize, 60usize, 61usize, 7usize, 168usize, 154usize, 170usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 166usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 166usize, 1usize, 5usize, 69usize, 7usize, 168usize, 154usize, 170usize, 163usize, 167usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 25usize, 164usize, 165usize, 166usize, 167usize];
const FN_200_CALLEES: &[usize] = &[0usize, 166usize, 10usize, 170usize, 171usize, 7usize, 25usize, 5usize, 0usize, 168usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 11usize, 166usize];
const FN_204_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 26usize, 3usize, 1usize, 168usize, 2usize, 11usize, 172usize];
const FN_205_CALLEES: &[usize] = &[0usize, 166usize, 2usize, 0usize, 1usize, 13usize, 4usize, 26usize, 168usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_CALLEES: &[usize] = &[0usize];
const FN_211_CALLEES: &[usize] = &[0usize];
const FN_212_CALLEES: &[usize] = &[0usize];
const FN_213_CALLEES: &[usize] = &[0usize, 168usize, 169usize, 165usize];
const FN_214_CALLEES: &[usize] = &[0usize, 59usize];
const FN_215_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 1usize, 26usize, 59usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize, 1usize, 8usize];
const FN_217_GLOBALS: &[usize] = &[5usize];
const FN_217_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 166usize, 3usize, 2usize, 11usize, 4usize, 168usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 3usize, 54usize, 2usize, 11usize, 4usize, 168usize];
const FN_219_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 11usize, 3usize, 8usize, 166usize, 168usize];
const FN_220_CALLEES: &[usize] = &[0usize, 26usize, 1usize, 13usize, 4usize, 168usize];
const FN_221_CALLEES: &[usize] = &[0usize, 80usize, 13usize, 2usize, 1usize, 3usize, 168usize, 1usize, 11usize, 174usize, 166usize];
const FN_222_CALLEES: &[usize] = &[0usize, 104usize];
const FN_223_CALLEES: &[usize] = &[0usize];
const FN_224_GLOBALS: &[usize] = &[5usize];
const FN_224_CALLEES: &[usize] = &[0usize, 63usize, 171usize, 64usize, 166usize, 78usize];
const FN_225_CALLEES: &[usize] = &[0usize, 171usize];
const FN_226_CALLEES: &[usize] = &[0usize, 166usize, 1usize, 26usize, 59usize, 1usize, 77usize, 0usize, 0usize, 2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 71usize, 166usize, 3usize, 3usize, 7usize];
const FN_228_CALLEES: &[usize] = &[0usize, 71usize, 166usize, 3usize];
const FN_229_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_230_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_231_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_232_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_233_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 166usize];
const FN_234_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 72usize];
const FN_235_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 13usize, 72usize];
const FN_236_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 6usize, 72usize];
const FN_237_CALLEES: &[usize] = &[0usize, 166usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_238_CALLEES: &[usize] = &[0usize, 166usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_239_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 166usize, 3usize, 168usize];
const FN_240_CALLEES: &[usize] = &[0usize, 166usize, 153usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 168usize, 94usize];
const FN_241_CALLEES: &[usize] = &[0usize, 166usize, 72usize, 13usize, 0usize, 3usize, 168usize, 94usize];
const FN_242_CALLEES: &[usize] = &[0usize, 7usize, 166usize, 71usize, 153usize, 9usize, 4usize, 3usize];
const FN_243_CALLEES: &[usize] = &[0usize, 81usize, 97usize];
const FN_244_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 95usize, 175usize, 79usize];
const FN_245_CALLEES: &[usize] = &[0usize, 7usize, 166usize, 71usize, 153usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_246_CALLEES: &[usize] = &[0usize, 81usize, 100usize];
const FN_247_CALLEES: &[usize] = &[0usize, 84usize, 166usize, 96usize, 175usize, 0usize, 95usize, 79usize];
const FN_248_CALLEES: &[usize] = &[0usize, 166usize];
const FN_249_CALLEES: &[usize] = &[0usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_CALLEES: &[usize] = &[0usize, 63usize];
const FN_252_CALLEES: &[usize] = &[0usize, 64usize, 166usize];
const FN_253_CALLEES: &[usize] = &[0usize, 26usize, 166usize];
const FN_254_CALLEES: &[usize] = &[0usize, 25usize, 166usize];
const FN_255_CALLEES: &[usize] = &[0usize, 13usize, 91usize, 3usize, 168usize];
const FN_256_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_257_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_258_CALLEES: &[usize] = &[0usize, 153usize];
const FN_259_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 168usize];
const FN_260_CALLEES: &[usize] = &[0usize, 173usize];
const FN_261_CALLEES: &[usize] = &[0usize, 111usize];
const FN_262_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_262_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_263_CALLEES: &[usize] = &[0usize, 166usize, 153usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 168usize, 1usize];
const FN_264_CALLEES: &[usize] = &[0usize, 71usize, 166usize, 5usize, 7usize, 2usize, 110usize, 5usize, 168usize, 7usize];
const FN_265_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_266_CALLEES: &[usize] = &[0usize, 0usize];
const FN_267_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 3usize, 168usize];
const FN_268_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 166usize, 112usize];
const FN_269_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 166usize, 112usize, 13usize, 4usize, 3usize, 168usize, 1usize];
const FN_270_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 4usize, 3usize, 168usize];
const FN_271_GLOBALS: &[usize] = &[24usize];
const FN_271_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 109usize];
const FN_272_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_272_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_273_CALLEES: &[usize] = &[0usize, 1usize, 168usize, 169usize, 165usize];
const FN_274_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 166usize, 4usize, 4usize, 2usize, 168usize];
const FN_275_CALLEES: &[usize] = &[0usize, 108usize, 13usize, 166usize, 3usize, 173usize, 168usize];
const FN_276_CALLEES: &[usize] = &[0usize, 166usize, 116usize];
const FN_277_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_278_CALLEES: &[usize] = &[0usize, 59usize];
const FN_279_CALLEES: &[usize] = &[0usize, 59usize];
const FN_280_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_281_CALLEES: &[usize] = &[0usize, 2usize, 11usize, 166usize];
const FN_282_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 166usize, 4usize, 4usize, 2usize, 168usize, 1usize, 165usize, 10usize, 111usize, 107usize];
const FN_283_CALLEES: &[usize] = &[0usize, 166usize, 170usize, 116usize, 0usize, 173usize, 4usize, 13usize, 3usize, 168usize];
const FN_284_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_285_GLOBALS: &[usize] = &[24usize, 29usize];
const FN_285_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_286_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 73usize];
const FN_288_GLOBALS: &[usize] = &[24usize];
const FN_288_CALLEES: &[usize] = &[0usize, 59usize, 76usize];
const FN_289_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 170usize, 116usize, 71usize, 109usize];
const FN_290_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 125usize];
const FN_291_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 0usize, 59usize];
const FN_292_GLOBALS: &[usize] = &[24usize];
const FN_292_CALLEES: &[usize] = &[0usize, 59usize];
const FN_293_GLOBALS: &[usize] = &[24usize];
const FN_293_CALLEES: &[usize] = &[0usize, 59usize, 166usize, 0usize, 173usize];
const FN_294_CALLEES: &[usize] = &[0usize, 3usize, 74usize];
const FN_295_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_296_GLOBALS: &[usize] = &[24usize];
const FN_296_CALLEES: &[usize] = &[0usize, 59usize, 75usize];
const FN_297_GLOBALS: &[usize] = &[24usize];
const FN_297_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 2usize, 0usize, 105usize, 61usize, 106usize];
const FN_298_CALLEES: &[usize] = &[0usize, 10usize, 166usize, 176usize];
const FN_299_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_300_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_301_CALLEES: &[usize] = &[0usize, 4usize, 166usize, 173usize, 7usize, 71usize, 4usize, 2usize, 4usize, 2usize, 168usize];
const FN_302_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 166usize, 3usize, 168usize];
const FN_303_GLOBALS: &[usize] = &[24usize];
const FN_303_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 116usize, 170usize, 61usize, 13usize, 3usize, 168usize];
const FN_304_GLOBALS: &[usize] = &[34usize, 35usize, 36usize];
const FN_304_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_305_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 140usize, 2usize, 3usize, 142usize, 119usize, 168usize];
const FN_306_CALLEES: &[usize] = &[0usize, 170usize, 166usize];
const FN_307_CALLEES: &[usize] = &[0usize, 166usize, 160usize];
const FN_308_GLOBALS: &[usize] = &[25usize];
const FN_308_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 3usize, 168usize];
const FN_309_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 166usize, 173usize, 3usize, 168usize];
const FN_310_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_311_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 110usize];
const FN_312_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 13usize, 4usize, 3usize, 168usize, 1usize];
const FN_313_CALLEES: &[usize] = &[0usize, 3usize, 2usize, 166usize, 63usize, 83usize, 176usize, 116usize, 64usize, 118usize, 0usize];
const FN_314_CALLEES: &[usize] = &[0usize, 166usize, 120usize, 0usize, 173usize, 116usize, 71usize];
const FN_315_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 72usize, 173usize, 168usize, 120usize, 0usize, 4usize, 116usize];
const FN_316_GLOBALS: &[usize] = &[24usize];
const FN_316_CALLEES: &[usize] = &[0usize, 113usize, 166usize, 13usize, 0usize, 59usize, 3usize, 112usize, 0usize, 165usize, 4usize, 3usize, 11usize, 4usize, 1usize, 168usize];
const FN_317_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 166usize, 2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 3usize, 4usize, 168usize, 120usize, 0usize, 173usize, 170usize, 116usize, 71usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 1usize, 4usize, 168usize, 120usize, 0usize, 173usize, 116usize, 71usize, 170usize, 14usize];
const FN_320_CALLEES: &[usize] = &[0usize, 166usize, 72usize, 0usize];
const FN_321_CALLEES: &[usize] = &[0usize, 0usize, 166usize];
const FN_322_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 13usize, 72usize, 3usize, 168usize];
const FN_323_CALLEES: &[usize] = &[0usize, 109usize, 121usize, 165usize, 166usize, 0usize, 173usize, 72usize, 0usize, 0usize];
const FN_324_CALLEES: &[usize] = &[0usize, 173usize, 166usize, 71usize, 13usize, 3usize, 27usize, 72usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_325_GLOBALS: &[usize] = &[25usize];
const FN_325_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 166usize, 27usize, 72usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 124usize, 71usize, 109usize, 121usize, 165usize, 134usize, 2usize, 129usize, 121usize, 0usize, 59usize];
const FN_327_CALLEES: &[usize] = &[0usize, 71usize, 112usize, 166usize, 113usize, 3usize, 124usize, 109usize, 15usize, 165usize];
const FN_328_CALLEES: &[usize] = &[0usize, 166usize, 6usize];
const FN_329_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 11usize];
const FN_330_GLOBALS: &[usize] = &[24usize, 31usize, 26usize];
const FN_330_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 3usize, 73usize, 71usize, 0usize, 165usize, 4usize, 61usize, 74usize, 109usize, 1usize, 5usize, 2usize, 168usize];
const FN_331_CALLEES: &[usize] = &[0usize, 144usize, 166usize, 0usize];
const FN_332_CALLEES: &[usize] = &[0usize, 10usize, 146usize];
const FN_333_GLOBALS: &[usize] = &[24usize, 31usize, 26usize];
const FN_333_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 73usize, 61usize, 74usize, 71usize, 109usize, 5usize, 2usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 72usize, 173usize, 168usize, 63usize, 83usize, 176usize, 116usize, 10usize, 64usize, 170usize, 70usize];
const FN_335_CALLEES: &[usize] = &[0usize, 166usize, 166usize, 64usize, 116usize];
const FN_336_CALLEES: &[usize] = &[0usize, 130usize, 146usize];
const FN_337_CALLEES: &[usize] = &[0usize, 9usize, 146usize];
const FN_338_CALLEES: &[usize] = &[0usize, 83usize, 166usize, 176usize, 116usize, 10usize, 64usize, 170usize, 70usize];
const FN_339_CALLEES: &[usize] = &[0usize, 166usize, 64usize, 116usize];
const FN_340_CALLEES: &[usize] = &[0usize, 166usize, 102usize, 63usize, 7usize, 5usize, 168usize, 130usize];
const FN_341_CALLEES: &[usize] = &[0usize, 132usize, 127usize, 166usize, 63usize, 9usize];
const FN_342_CALLEES: &[usize] = &[0usize, 166usize, 72usize, 0usize, 71usize, 109usize, 122usize, 165usize, 138usize, 114usize];
const FN_343_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 71usize, 109usize, 122usize, 165usize, 138usize, 114usize];
const FN_344_CALLEES: &[usize] = &[0usize, 72usize, 166usize, 3usize, 71usize, 109usize, 122usize, 165usize, 115usize, 111usize];
const FN_345_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 71usize, 109usize, 11usize];
const FN_346_GLOBALS: &[usize] = &[24usize];
const FN_346_CALLEES: &[usize] = &[0usize, 113usize, 166usize, 13usize, 0usize, 59usize, 3usize, 112usize, 71usize, 112usize, 2usize, 165usize, 11usize, 4usize, 168usize];
const FN_347_GLOBALS: &[usize] = &[24usize];
const FN_347_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 3usize, 61usize, 168usize];
const FN_348_CALLEES: &[usize] = &[0usize, 71usize, 112usize, 166usize, 121usize, 166usize, 0usize, 59usize, 128usize, 123usize, 136usize, 137usize, 113usize, 13usize, 165usize, 14usize];
const FN_349_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_350_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_351_GLOBALS: &[usize] = &[24usize];
const FN_351_CALLEES: &[usize] = &[0usize, 0usize, 166usize, 0usize, 61usize, 59usize, 0usize];
const FN_352_CALLEES: &[usize] = &[0usize, 0usize, 166usize, 0usize];
const FN_353_CALLEES: &[usize] = &[0usize, 71usize, 112usize, 75usize, 166usize, 121usize, 166usize, 123usize, 136usize, 137usize, 124usize, 113usize, 2usize];
const FN_354_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 71usize, 153usize, 3usize, 168usize];
const FN_355_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 124usize, 71usize, 109usize, 122usize, 165usize, 0usize, 153usize, 3usize, 168usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 123usize, 109usize, 113usize, 72usize, 0usize, 71usize, 122usize, 165usize, 0usize, 173usize, 124usize, 153usize, 3usize, 168usize];
const FN_357_CALLEES: &[usize] = &[0usize, 128usize, 165usize, 166usize, 166usize, 135usize, 64usize, 116usize, 132usize, 2usize, 129usize, 128usize, 130usize, 0usize, 173usize, 6usize];
const FN_358_CALLEES: &[usize] = &[0usize, 112usize, 166usize, 116usize, 126usize, 145usize, 166usize, 113usize, 15usize, 0usize];
const FN_359_CALLEES: &[usize] = &[0usize, 112usize, 166usize, 116usize, 121usize, 165usize, 166usize, 0usize, 59usize, 113usize, 170usize, 126usize, 145usize, 2usize, 15usize, 0usize];
const FN_360_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 116usize, 0usize, 4usize, 170usize, 173usize, 112usize, 71usize, 122usize, 165usize, 123usize, 11usize, 121usize, 59usize, 128usize, 113usize, 2usize];
const FN_361_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 170usize, 116usize, 0usize, 173usize, 71usize, 2usize, 4usize, 13usize, 3usize, 11usize, 4usize, 168usize, 12usize, 143usize, 26usize, 4usize];
const FN_362_GLOBALS: &[usize] = &[35usize, 36usize];
const FN_362_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 5usize, 153usize, 0usize];
const FN_363_CALLEES: &[usize] = &[0usize, 1usize, 165usize];
const FN_364_CALLEES: &[usize] = &[0usize, 72usize, 166usize, 3usize, 71usize, 109usize, 122usize, 165usize, 138usize, 148usize];
const FN_365_GLOBALS: &[usize] = &[34usize];
const FN_365_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 147usize, 166usize, 0usize, 109usize, 1usize, 135usize];
const FN_366_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 26usize, 166usize, 5usize, 168usize];
const FN_367_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 165usize, 10usize, 166usize, 3usize, 168usize];
const FN_368_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 13usize, 4usize, 7usize, 71usize, 4usize, 2usize, 168usize, 3usize];
const FN_369_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 164usize, 165usize, 26usize, 4usize, 72usize, 108usize, 102usize, 4usize, 168usize];
const FN_370_CALLEES: &[usize] = &[0usize, 13usize, 108usize, 166usize, 102usize, 123usize, 26usize, 3usize, 168usize, 4usize, 27usize, 153usize];
const FN_371_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 71usize];
const FN_372_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 17usize];
const FN_373_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 0usize, 3usize, 17usize];
const FN_374_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 2usize, 0usize, 17usize, 153usize, 3usize, 3usize, 4usize, 168usize];
const FN_375_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 18usize, 3usize, 3usize];
const FN_376_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 0usize, 18usize, 3usize, 8usize, 3usize];
const FN_377_GLOBALS: &[usize] = &[24usize];
const FN_377_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 2usize, 0usize, 105usize, 17usize, 3usize, 61usize, 106usize, 168usize];
const FN_378_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 18usize, 3usize, 3usize, 2usize, 0usize, 13usize, 11usize, 4usize, 168usize];
const FN_379_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 0usize, 11usize, 16usize, 149usize, 13usize, 3usize, 3usize, 17usize, 7usize, 5usize, 6usize, 168usize];
const FN_380_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 166usize, 3usize, 168usize];
const FN_381_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 0usize, 173usize, 1usize, 2usize, 16usize, 0usize, 11usize, 151usize, 19usize, 7usize, 112usize, 113usize, 6usize, 5usize];
const FN_382_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 13usize, 3usize, 11usize, 4usize, 168usize];
const FN_383_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 4usize, 4usize, 168usize];
const FN_384_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 166usize, 164usize, 165usize, 2usize, 1usize, 168usize];
const FN_385_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 166usize, 0usize, 173usize, 0usize, 11usize, 16usize, 149usize, 111usize, 27usize, 110usize, 3usize, 4usize, 168usize];
const FN_386_CALLEES: &[usize] = &[0usize, 149usize, 137usize, 166usize, 13usize, 28usize, 72usize, 0usize, 71usize, 109usize, 121usize, 165usize, 166usize, 0usize, 173usize, 5usize, 121usize, 59usize, 131usize, 5usize, 3usize, 4usize, 27usize, 112usize, 4usize, 3usize, 168usize, 1usize, 154usize, 118usize, 138usize];
const FN_387_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 72usize, 0usize, 71usize, 109usize, 122usize, 165usize, 16usize];
const FN_388_CALLEES: &[usize] = &[0usize, 112usize];
const FN_389_CALLEES: &[usize] = &[0usize, 152usize, 166usize, 18usize, 19usize, 158usize, 20usize];
const FN_390_GLOBALS: &[usize] = &[24usize];
const FN_390_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 29usize, 2usize, 59usize, 76usize, 30usize, 168usize, 3usize, 71usize, 109usize, 72usize, 0usize, 122usize, 165usize, 166usize, 128usize, 130usize, 0usize, 173usize, 4usize, 121usize, 27usize, 110usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 108usize, 4usize, 173usize, 168usize];
const FN_392_CALLEES: &[usize] = &[0usize, 111usize];
const FN_393_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 26usize, 4usize, 27usize, 4usize, 168usize, 1usize, 29usize, 14usize, 111usize, 115usize, 142usize, 30usize, 2usize, 0usize, 153usize];
const FN_394_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 118usize, 116usize, 3usize, 168usize, 166usize];
const FN_395_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 116usize, 153usize, 4usize, 168usize];
const FN_396_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 2usize, 0usize];
const FN_397_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 0usize, 59usize, 2usize, 3usize, 114usize, 7usize, 5usize, 111usize, 168usize, 13usize, 3usize, 65usize, 4usize, 11usize, 66usize];
const FN_398_CALLEES: &[usize] = &[0usize, 116usize, 166usize, 72usize, 139usize, 149usize, 5usize, 165usize, 166usize, 121usize, 0usize, 59usize, 109usize, 121usize, 132usize, 5usize, 3usize, 13usize, 7usize, 5usize, 111usize, 168usize, 3usize];
const FN_399_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 117usize, 115usize, 118usize, 3usize, 116usize, 27usize, 150usize, 16usize, 6usize, 168usize];
const FN_400_CALLEES: &[usize] = &[0usize, 29usize, 14usize, 116usize, 26usize, 166usize, 140usize, 30usize, 2usize, 0usize, 4usize, 168usize];
const FN_401_CALLEES: &[usize] = &[0usize, 29usize, 14usize, 26usize, 166usize, 30usize, 2usize, 0usize, 4usize, 168usize];
const FN_402_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 4usize, 26usize, 166usize, 0usize, 4usize, 0usize, 29usize, 31usize, 2usize, 13usize, 30usize, 3usize, 168usize, 143usize];
const FN_403_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 29usize, 2usize, 166usize, 14usize, 0usize, 4usize, 26usize, 30usize, 168usize, 3usize];
const FN_404_CALLEES: &[usize] = &[0usize, 157usize, 29usize, 13usize, 30usize, 166usize, 26usize, 14usize, 31usize, 2usize, 0usize, 168usize, 3usize, 118usize, 143usize];
const FN_405_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 112usize];
const FN_406_CALLEES: &[usize] = &[0usize, 0usize, 145usize, 13usize, 138usize, 144usize, 4usize, 166usize, 3usize, 168usize, 156usize, 29usize, 30usize, 26usize, 2usize, 4usize];
const FN_407_CALLEES: &[usize] = &[0usize, 71usize, 166usize, 2usize, 4usize, 0usize, 109usize, 122usize, 165usize, 122usize, 3usize, 0usize, 173usize, 11usize];
const FN_408_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 3usize, 148usize];
const FN_409_CALLEES: &[usize] = &[0usize, 166usize, 72usize, 0usize];
const FN_410_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 166usize, 2usize, 1usize, 168usize];
const FN_411_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 13usize, 71usize, 27usize, 153usize, 3usize, 72usize, 26usize, 109usize, 121usize, 165usize, 166usize, 0usize, 173usize, 168usize];
const FN_412_CALLEES: &[usize] = &[0usize, 166usize, 125usize, 13usize, 14usize, 3usize, 0usize, 27usize, 153usize, 71usize, 168usize, 1usize, 146usize, 147usize, 159usize, 149usize, 165usize, 112usize, 4usize, 26usize];
const FN_413_CALLEES: &[usize] = &[0usize, 166usize, 126usize, 165usize, 5usize];
const FN_414_CALLEES: &[usize] = &[0usize, 125usize, 166usize, 0usize, 13usize, 72usize, 123usize, 116usize, 117usize, 0usize, 71usize, 109usize, 121usize, 165usize, 166usize, 0usize, 59usize, 1usize, 146usize, 3usize, 168usize, 147usize, 159usize, 149usize];
const FN_415_CALLEES: &[usize] = &[0usize, 166usize, 165usize, 59usize, 160usize, 126usize, 170usize, 116usize, 155usize, 17usize, 141usize, 9usize, 10usize, 8usize];
const FN_416_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 0usize, 59usize, 17usize, 141usize, 165usize, 8usize, 7usize, 5usize];
const FN_417_CALLEES: &[usize] = &[0usize, 166usize, 21usize, 160usize, 8usize, 170usize, 116usize, 9usize];
const FN_418_CALLEES: &[usize] = &[0usize, 166usize, 21usize, 160usize, 8usize, 170usize, 116usize, 9usize, 0usize, 173usize, 125usize, 127usize];
const FN_419_GLOBALS: &[usize] = &[24usize];
const FN_419_CALLEES: &[usize] = &[0usize, 59usize];
const FN_420_GLOBALS: &[usize] = &[29usize, 24usize];
const FN_420_CALLEES: &[usize] = &[0usize, 173usize, 166usize, 71usize, 2usize, 61usize, 4usize];
const FN_421_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 110usize];
const FN_422_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 168usize];
const FN_423_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 116usize, 170usize];
const FN_424_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 116usize, 0usize, 24usize, 170usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 168usize];
const FN_425_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 116usize, 0usize, 21usize, 11usize, 24usize, 0usize, 1usize, 0usize, 102usize];
const FN_426_GLOBALS: &[usize] = &[29usize];
const FN_426_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 166usize, 0usize, 161usize, 170usize, 116usize, 1usize, 24usize, 59usize, 0usize, 4usize, 71usize, 2usize, 3usize, 152usize, 20usize, 0usize, 1usize, 0usize, 151usize, 1usize, 11usize, 21usize, 11usize, 168usize];
const FN_427_GLOBALS: &[usize] = &[24usize];
const FN_427_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 21usize, 61usize, 13usize, 150usize, 170usize, 116usize];
const FN_428_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 170usize, 116usize, 21usize, 1usize, 11usize];
const FN_429_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 0usize, 24usize, 1usize, 13usize, 4usize, 3usize, 168usize, 11usize];
const FN_430_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 13usize, 170usize, 116usize, 1usize, 13usize, 4usize, 3usize, 168usize];
const FN_431_CALLEES: &[usize] = &[0usize, 126usize, 165usize, 166usize, 0usize, 11usize, 8usize, 7usize];
const FN_432_CALLEES: &[usize] = &[0usize, 166usize, 24usize];
const FN_433_CALLEES: &[usize] = &[0usize, 166usize];
const FN_434_CALLEES: &[usize] = &[0usize, 166usize, 116usize, 1usize, 0usize, 59usize, 170usize];
const FN_435_CALLEES: &[usize] = &[0usize, 166usize, 24usize, 170usize, 116usize];
const FN_436_CALLEES: &[usize] = &[0usize, 139usize, 63usize, 13usize, 166usize, 3usize, 108usize, 4usize, 67usize, 168usize];
const FN_437_GLOBALS: &[usize] = &[29usize];
const FN_437_CALLEES: &[usize] = &[0usize, 166usize, 112usize, 5usize, 21usize, 160usize, 8usize, 9usize, 0usize, 162usize];
const FN_438_CALLEES: &[usize] = &[0usize, 105usize, 164usize, 104usize];
const FN_439_GLOBALS: &[usize] = &[32usize, 29usize];
const FN_439_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 166usize, 134usize, 0usize, 173usize, 125usize, 127usize, 126usize, 145usize, 165usize, 125usize, 112usize, 143usize, 170usize, 117usize, 23usize, 5usize, 21usize, 160usize, 8usize, 9usize, 10usize, 22usize];
const FN_440_CALLEES: &[usize] = &[0usize, 107usize, 163usize, 106usize, 166usize];
const FN_441_CALLEES: &[usize] = &[166usize];
const FN_463_CALLEES: &[usize] = &[166usize];
const FN_464_CALLEES: &[usize] = &[166usize];
const FN_467_CALLEES: &[usize] = &[166usize];
const FN_470_CALLEES: &[usize] = &[159usize];
const FN_472_CALLEES: &[usize] = &[166usize];
const FN_475_CALLEES: &[usize] = &[166usize];
const FN_484_CALLEES: &[usize] = &[166usize];
const FN_485_CALLEES: &[usize] = &[166usize];
const FN_488_CALLEES: &[usize] = &[166usize];
const FN_490_CALLEES: &[usize] = &[166usize];
const FN_491_CALLEES: &[usize] = &[166usize];
const FN_493_CALLEES: &[usize] = &[166usize];
const FN_494_CALLEES: &[usize] = &[166usize];
const FN_495_CALLEES: &[usize] = &[173usize];
const FN_497_CALLEES: &[usize] = &[172usize];
const FN_498_CALLEES: &[usize] = &[166usize];
const FN_500_CALLEES: &[usize] = &[166usize];
const FN_504_CALLEES: &[usize] = &[166usize];
const FN_505_CALLEES: &[usize] = &[166usize];
const FN_508_CALLEES: &[usize] = &[166usize];
const FN_509_CALLEES: &[usize] = &[166usize];
const FN_511_CALLEES: &[usize] = &[166usize];
const FN_514_CALLEES: &[usize] = &[0usize, 166usize, 165usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b817d5743d83, step: None, globals: &[], callees: FN_319_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_91042a9fd245, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9bdb6ea79e7a, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8b1879040661, step: None, globals: &[], callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f322e9d48b53, step: None, globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_58259e10b3f4, step: None, globals: &[], callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_269ed3315896, step: None, globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5b6ec500f6f8, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d888033f3f6e, step: None, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_79b6e8c45e4e, step: None, globals: &[], callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4ea2abab7884, step: None, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e29cdabad067, step: None, globals: &[], callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_aae20f87b9e1, step: None, globals: &[], callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4f8d85c16174, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ec469ca82b95, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_90e532a43c49, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_90e532a43c49_step), globals: &[], callees: FN_359_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e5a4fbbfe0d2, step: None, globals: &[], callees: FN_431_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_f11f8b8d5508, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_f11f8b8d5508_step), globals: &[], callees: FN_434_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_7b0537c5e408, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d415e1a0e1ef, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0797209896bd, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5854868cae17, step: None, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea_step), globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ce275cd22a80, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a62a7501dc4c, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_bff74eab5e9d, step: None, globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_99b30a2f8023, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_7b5065e5ca9e, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_45c6a999ec2c, step: None, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9a30be9d1c9f, step: None, globals: &[], callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8632e649eff6, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0a2ec038fe0c, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_808a68e84229, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_2503bf939ca9, step: None, globals: &[], callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_82ad2bf3cf24, step: None, globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8ffac9a73fdf, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_9cbf2fde2971, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_9cbf2fde2971_step), globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_382bd9bf3bc3, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_382bd9bf3bc3_step), globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b91d5387f1ea, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ec27628a724b, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_ec27628a724b_step), globals: &[], callees: FN_425_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_5cae3ca4b192, step: None, globals: &[], callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_15f8c38bc8e0, step: None, globals: &[], callees: FN_433_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_10105dd72a7b, step: None, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e4df56110ade, step: None, globals: &[], callees: FN_428_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d27ebada3f5e, step: None, globals: &[], callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_5aa83fd78840, step: None, globals: &[], callees: FN_430_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7ac76c637f62, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_12070b02595d, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_601ad6c8a246, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b96fbe172a93, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_32ab3a3df080, step: None, globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496_step), globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_332ff1f852b1, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2bee69eae73b, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_24f235dea10b, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8deab181b043, step: None, globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_97a633bf710f, step: None, globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_dfff0766e49b, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_c6754b32feaf, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_479c389a72ee, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_c06952c00bac, step: None, globals: &[], callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_2eb67990b5d1, step: None, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181_step), globals: &[], callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_3fba3dcf2d48, step: None, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_6c8a1c3df591, step: None, globals: &[], callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_653f4790895f, step: None, globals: &[], callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_773fe50b5b26, step: None, globals: &[], callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_053205d29a06, step: None, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_b833a93f6e03, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_6b514a5ef125, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60_step), globals: &[], callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_e5e266eea04b, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_7734a6f3d3fe, step: None, globals: &[], callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0717950c6984, step: None, globals: &[], callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a50d91e910ff, step: None, globals: &[], callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_470_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_491_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_495_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_497_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_500_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_475_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_488_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_493_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ea0ab680c7cd, step: None, globals: &[], callees: FN_379_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e32183a8b946, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_311_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_7bf55ae11c57, step: None, globals: &[], callees: FN_349_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_63d5328cb85d, step: None, globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e3c5746bce6c, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ca2f44c9c36d, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_7acd477f227e, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a17657a17dd9, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_33b36f6d405b, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e011f15ff5cb, step: None, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_463_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_490_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_494_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1520f078f33c, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2dbdaa9f22ef, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_226d7b6fab88, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_63d63a138a99, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ed0cd21837b5, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fbb25452354f, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_001f4118f1df, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18_step), globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f95b1a847a80, step: None, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_10080e617c5e, step: None, globals: &[], callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_f980e7fe3664, step: None, globals: &[], callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_472_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_504_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_505_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d34b5319eb40, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_023ccc3edf91, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_509_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_ccdb77462f68, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_ef343691739d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_95410fcf1b60, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4526cf51de46, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c5cf3b94cb66, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b7ba489a6aae, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8f78088c7159, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a6b6e44380da, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e3c70c83131, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_898733027aaf, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_898733027aaf_step), globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_49acadc9945d, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d7254f2bac24, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e7832223903b, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_9d4377adb44a, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5030769180d2, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_754b80282c2c, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab09ab8e028e, step: None, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2c4dd4deba78, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a633aa78ba0f, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5c11e72c9404, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7e56b8999f70, step: None, globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_30ba28b0780c, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b1fe8061a79c, step: None, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a22b85ae0512, step: None, globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_7a9967c0887e, step: None, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_9935e3da7590, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bee9cbbe507f, step: None, globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_3b06666e1c75, step: None, globals: &[], callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_e88298083e10, step: None, globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_4f56dd360f45, step: None, globals: &[], callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_419c1a3b749d, step: None, globals: &[], callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_d2d6fb73299e, step: None, globals: &[], callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_368ecd2ab853, step: None, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_d0618fd14acc, step: None, globals: &[], callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ecaafb90cd9f, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_108f16cb088f, step: None, globals: &[], callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_43dde9e70384, step: None, globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_541606880b46, step: None, globals: &[], callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed_step), globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_20c03c51a454, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_20c03c51a454_step), globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_498_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0033e871dc28, step: None, globals: &[], callees: FN_401_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_511_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_484_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_508_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_54f14a3913fb, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_514_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_3c16b9b5e27f, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I64_I64_I32_I32_RET_I32,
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
    (1116720u128, [0xd8, 0x5e, 0x2e, 0xe6, 0xa5, 0x29, 0x85, 0x72, 0x9b, 0xe3, 0xd4, 0x79, 0x89, 0xa9, 0x5f, 0x20, 0x89, 0x00, 0xd3, 0x12, 0xc2, 0x68, 0x9e, 0x70, 0x6b, 0xa5, 0x47, 0x4f, 0x2f, 0xdf, 0x9c, 0xf9]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590015085",
    accounting_version: 2u32,
    wasm_sha256: [0xde, 0xc6, 0x74, 0x7f, 0x79, 0x2e, 0x7a, 0x68, 0xfb, 0x57, 0x3b, 0xd9, 0xaa, 0x70, 0xd5, 0x44, 0xcc, 0x7a, 0x92, 0x1d, 0x22, 0x26, 0xca, 0xc6, 0x00, 0x4e, 0x8e, 0x84, 0xc4, 0x92, 0x31, 0x23],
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
    let g34: i32 = 0i32;
    let g35: i32 = 0i32;
    let g36: i32 = 0i32;
    let g37: i32 = 256i32;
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
    vm.heap_ptr = g37;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36];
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
            "__c_33" => self.vm.globals_i32.get(34usize).copied(),
            "__c_34" => self.vm.globals_i32.get(35usize).copied(),
            "__c_35" => self.vm.globals_i32.get(36usize).copied(),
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

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize];
const FN_0_CALLEES: &[usize] = &[166usize];
const FN_1_CALLEES: &[usize] = &[0usize, 166usize];
const FN_2_CALLEES: &[usize] = &[0usize, 166usize];
const FN_3_CALLEES: &[usize] = &[0usize, 166usize];
const FN_4_CALLEES: &[usize] = &[0usize, 166usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 166usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 166usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 166usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 166usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 166usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 166usize];
const FN_12_CALLEES: &[usize] = &[0usize, 153usize];
const FN_13_CALLEES: &[usize] = &[0usize, 153usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 166usize];
const FN_19_CALLEES: &[usize] = &[0usize, 166usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 166usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 153usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 166usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 166usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 166usize];
const FN_29_CALLEES: &[usize] = &[0usize, 166usize];
const FN_30_CALLEES: &[usize] = &[0usize, 166usize];
const FN_31_CALLEES: &[usize] = &[0usize, 166usize];
const FN_32_CALLEES: &[usize] = &[0usize, 166usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 154usize, 0usize, 166usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 154usize, 1usize, 166usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 166usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 166usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 154usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 154usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 155usize];
const FN_40_CALLEES: &[usize] = &[0usize, 155usize];
const FN_41_CALLEES: &[usize] = &[0usize, 155usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 154usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 166usize, 154usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 153usize, 166usize, 2usize, 167usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 156usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 166usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 166usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 166usize];
const FN_58_CALLEES: &[usize] = &[0usize, 166usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 166usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 166usize];
const FN_64_CALLEES: &[usize] = &[0usize, 166usize];
const FN_65_CALLEES: &[usize] = &[0usize, 166usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 166usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 166usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 166usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 166usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 166usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 166usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 166usize];
const FN_73_CALLEES: &[usize] = &[0usize, 157usize];
const FN_74_CALLEES: &[usize] = &[0usize, 157usize];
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
const FN_84_CALLEES: &[usize] = &[0usize, 157usize, 166usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 157usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 157usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 166usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 166usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 166usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 157usize, 166usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 157usize, 166usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 166usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 166usize];
const FN_96_CALLEES: &[usize] = &[0usize, 166usize];
const FN_97_CALLEES: &[usize] = &[0usize, 166usize];
const FN_98_CALLEES: &[usize] = &[0usize, 166usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 154usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 157usize];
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
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 22usize, 9usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 166usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 166usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 166usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 166usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 166usize, 22usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 166usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 166usize, 0usize, 153usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 166usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 166usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 166usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 166usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 166usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 1usize, 8usize, 0usize, 0usize, 1usize, 168usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 22usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 169usize];
const FN_136_CALLEES: &[usize] = &[0usize, 158usize];
const FN_137_CALLEES: &[usize] = &[0usize, 158usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 166usize];
const FN_143_CALLEES: &[usize] = &[0usize, 166usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 22usize, 8usize, 1usize, 0usize, 168usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 22usize, 1usize, 2usize, 8usize, 1usize, 168usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 166usize, 1usize, 24usize, 22usize, 23usize, 0usize, 8usize, 0usize, 0usize, 168usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 23usize, 2usize, 22usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 166usize, 22usize, 24usize, 2usize, 1usize, 8usize, 0usize, 168usize, 34usize, 1usize, 154usize, 0usize, 0usize, 160usize, 23usize, 161usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 166usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 166usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 166usize];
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
const FN_165_CALLEES: &[usize] = &[0usize, 166usize];
const FN_166_CALLEES: &[usize] = &[0usize, 166usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_170_CALLEES: &[usize] = &[0usize, 166usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 154usize, 155usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 162usize, 0usize, 154usize, 155usize, 53usize, 9usize, 20usize, 170usize, 163usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 168usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 168usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 166usize, 25usize, 164usize, 1usize, 165usize, 166usize, 167usize, 0usize, 19usize, 17usize, 162usize, 155usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 25usize, 164usize, 166usize, 3usize, 168usize, 169usize, 166usize, 1usize, 0usize, 168usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 166usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 166usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 25usize, 56usize, 59usize, 60usize, 168usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 168usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 153usize, 54usize, 55usize, 166usize, 13usize, 3usize, 12usize, 8usize, 155usize, 1usize, 20usize, 2usize, 23usize, 168usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 25usize, 167usize, 155usize, 163usize, 2usize, 168usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 26usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 166usize, 26usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 166usize, 7usize, 1usize, 168usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 166usize, 26usize, 59usize, 13usize, 168usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 166usize, 26usize, 59usize, 60usize, 61usize, 7usize, 168usize, 154usize, 170usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 166usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 166usize, 1usize, 5usize, 69usize, 7usize, 168usize, 154usize, 170usize, 163usize, 167usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 25usize, 164usize, 165usize, 166usize, 167usize];
const FN_200_CALLEES: &[usize] = &[0usize, 166usize, 10usize, 170usize, 171usize, 7usize, 25usize, 5usize, 0usize, 168usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 11usize, 166usize];
const FN_204_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 26usize, 3usize, 1usize, 168usize, 2usize, 11usize, 172usize];
const FN_205_CALLEES: &[usize] = &[0usize, 166usize, 2usize, 0usize, 1usize, 13usize, 4usize, 26usize, 168usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_CALLEES: &[usize] = &[0usize];
const FN_211_CALLEES: &[usize] = &[0usize];
const FN_212_CALLEES: &[usize] = &[0usize];
const FN_213_CALLEES: &[usize] = &[0usize, 168usize, 169usize, 165usize];
const FN_214_CALLEES: &[usize] = &[0usize, 59usize];
const FN_215_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 1usize, 26usize, 59usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize, 1usize, 8usize];
const FN_217_GLOBALS: &[usize] = &[5usize];
const FN_217_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 166usize, 3usize, 2usize, 11usize, 4usize, 168usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 3usize, 54usize, 2usize, 11usize, 4usize, 168usize];
const FN_219_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 11usize, 3usize, 8usize, 166usize, 168usize];
const FN_220_CALLEES: &[usize] = &[0usize, 26usize, 1usize, 13usize, 4usize, 168usize];
const FN_221_CALLEES: &[usize] = &[0usize, 80usize, 13usize, 2usize, 1usize, 3usize, 168usize, 1usize, 11usize, 174usize, 166usize];
const FN_222_CALLEES: &[usize] = &[0usize, 104usize];
const FN_223_CALLEES: &[usize] = &[0usize];
const FN_224_GLOBALS: &[usize] = &[5usize];
const FN_224_CALLEES: &[usize] = &[0usize, 63usize, 171usize, 64usize, 166usize, 78usize];
const FN_225_CALLEES: &[usize] = &[0usize, 171usize];
const FN_226_CALLEES: &[usize] = &[0usize, 166usize, 1usize, 26usize, 59usize, 1usize, 77usize, 0usize, 0usize, 2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 71usize, 166usize, 3usize, 3usize, 7usize];
const FN_228_CALLEES: &[usize] = &[0usize, 71usize, 166usize, 3usize];
const FN_229_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_230_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_231_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_232_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_233_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 166usize];
const FN_234_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 72usize];
const FN_235_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 13usize, 72usize];
const FN_236_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 6usize, 72usize];
const FN_237_CALLEES: &[usize] = &[0usize, 166usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_238_CALLEES: &[usize] = &[0usize, 166usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_239_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 166usize, 3usize, 168usize];
const FN_240_CALLEES: &[usize] = &[0usize, 166usize, 153usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 168usize, 94usize];
const FN_241_CALLEES: &[usize] = &[0usize, 166usize, 72usize, 13usize, 0usize, 3usize, 168usize, 94usize];
const FN_242_CALLEES: &[usize] = &[0usize, 7usize, 166usize, 71usize, 153usize, 9usize, 4usize, 3usize];
const FN_243_CALLEES: &[usize] = &[0usize, 81usize, 97usize];
const FN_244_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 95usize, 175usize, 79usize];
const FN_245_CALLEES: &[usize] = &[0usize, 7usize, 166usize, 71usize, 153usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_246_CALLEES: &[usize] = &[0usize, 81usize, 100usize];
const FN_247_CALLEES: &[usize] = &[0usize, 84usize, 166usize, 96usize, 175usize, 0usize, 95usize, 79usize];
const FN_248_CALLEES: &[usize] = &[0usize, 166usize];
const FN_249_CALLEES: &[usize] = &[0usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_CALLEES: &[usize] = &[0usize, 63usize];
const FN_252_CALLEES: &[usize] = &[0usize, 64usize, 166usize];
const FN_253_CALLEES: &[usize] = &[0usize, 26usize, 166usize];
const FN_254_CALLEES: &[usize] = &[0usize, 25usize, 166usize];
const FN_255_CALLEES: &[usize] = &[0usize, 13usize, 91usize, 3usize, 168usize];
const FN_256_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_257_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_258_CALLEES: &[usize] = &[0usize, 153usize];
const FN_259_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 168usize];
const FN_260_CALLEES: &[usize] = &[0usize, 173usize];
const FN_261_CALLEES: &[usize] = &[0usize, 111usize];
const FN_262_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_262_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_263_CALLEES: &[usize] = &[0usize, 166usize, 153usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 168usize, 1usize];
const FN_264_CALLEES: &[usize] = &[0usize, 71usize, 166usize, 5usize, 7usize, 2usize, 110usize, 5usize, 168usize, 7usize];
const FN_265_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_266_CALLEES: &[usize] = &[0usize, 0usize];
const FN_267_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 3usize, 168usize];
const FN_268_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 166usize, 112usize];
const FN_269_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 166usize, 112usize, 13usize, 4usize, 3usize, 168usize, 1usize];
const FN_270_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 4usize, 3usize, 168usize];
const FN_271_GLOBALS: &[usize] = &[24usize];
const FN_271_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 109usize];
const FN_272_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_272_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_273_CALLEES: &[usize] = &[0usize, 1usize, 168usize, 169usize, 165usize];
const FN_274_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 166usize, 4usize, 4usize, 2usize, 168usize];
const FN_275_CALLEES: &[usize] = &[0usize, 108usize, 13usize, 166usize, 3usize, 173usize, 168usize];
const FN_276_CALLEES: &[usize] = &[0usize, 166usize, 116usize];
const FN_277_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_278_CALLEES: &[usize] = &[0usize, 59usize];
const FN_279_CALLEES: &[usize] = &[0usize, 59usize];
const FN_280_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_281_CALLEES: &[usize] = &[0usize, 2usize, 11usize, 166usize];
const FN_282_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 166usize, 4usize, 4usize, 2usize, 168usize, 1usize, 165usize, 10usize, 111usize, 107usize];
const FN_283_CALLEES: &[usize] = &[0usize, 166usize, 170usize, 116usize, 0usize, 173usize, 4usize, 13usize, 3usize, 168usize];
const FN_284_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_285_GLOBALS: &[usize] = &[24usize, 29usize];
const FN_285_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_286_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 73usize];
const FN_288_GLOBALS: &[usize] = &[24usize];
const FN_288_CALLEES: &[usize] = &[0usize, 59usize, 76usize];
const FN_289_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 170usize, 116usize, 71usize, 109usize];
const FN_290_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 125usize];
const FN_291_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 0usize, 59usize];
const FN_292_GLOBALS: &[usize] = &[24usize];
const FN_292_CALLEES: &[usize] = &[0usize, 59usize];
const FN_293_GLOBALS: &[usize] = &[24usize];
const FN_293_CALLEES: &[usize] = &[0usize, 59usize, 166usize, 0usize, 173usize];
const FN_294_CALLEES: &[usize] = &[0usize, 3usize, 74usize];
const FN_295_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_296_GLOBALS: &[usize] = &[24usize];
const FN_296_CALLEES: &[usize] = &[0usize, 59usize, 75usize];
const FN_297_GLOBALS: &[usize] = &[24usize];
const FN_297_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 2usize, 0usize, 105usize, 61usize, 106usize];
const FN_298_CALLEES: &[usize] = &[0usize, 10usize, 166usize, 176usize];
const FN_299_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_300_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_301_CALLEES: &[usize] = &[0usize, 4usize, 166usize, 173usize, 7usize, 71usize, 4usize, 2usize, 4usize, 2usize, 168usize];
const FN_302_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 166usize, 3usize, 168usize];
const FN_303_GLOBALS: &[usize] = &[24usize];
const FN_303_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 116usize, 170usize, 61usize, 13usize, 3usize, 168usize];
const FN_304_GLOBALS: &[usize] = &[34usize, 35usize, 36usize];
const FN_304_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_305_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 140usize, 2usize, 3usize, 142usize, 119usize, 168usize];
const FN_306_CALLEES: &[usize] = &[0usize, 170usize, 166usize];
const FN_307_CALLEES: &[usize] = &[0usize, 166usize, 160usize];
const FN_308_GLOBALS: &[usize] = &[25usize];
const FN_308_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 3usize, 168usize];
const FN_309_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 166usize, 173usize, 3usize, 168usize];
const FN_310_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_311_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 110usize];
const FN_312_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 13usize, 4usize, 3usize, 168usize, 1usize];
const FN_313_CALLEES: &[usize] = &[0usize, 3usize, 2usize, 166usize, 63usize, 83usize, 176usize, 116usize, 64usize, 118usize, 0usize];
const FN_314_CALLEES: &[usize] = &[0usize, 166usize, 120usize, 0usize, 173usize, 116usize, 71usize];
const FN_315_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 72usize, 173usize, 168usize, 120usize, 0usize, 4usize, 116usize];
const FN_316_GLOBALS: &[usize] = &[24usize];
const FN_316_CALLEES: &[usize] = &[0usize, 113usize, 166usize, 13usize, 0usize, 59usize, 3usize, 112usize, 0usize, 165usize, 4usize, 3usize, 11usize, 4usize, 1usize, 168usize];
const FN_317_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 166usize, 2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 3usize, 4usize, 168usize, 120usize, 0usize, 173usize, 170usize, 116usize, 71usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 1usize, 4usize, 168usize, 120usize, 0usize, 173usize, 116usize, 71usize, 170usize, 14usize];
const FN_320_CALLEES: &[usize] = &[0usize, 166usize, 72usize, 0usize];
const FN_321_CALLEES: &[usize] = &[0usize, 0usize, 166usize];
const FN_322_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 13usize, 72usize, 3usize, 168usize];
const FN_323_CALLEES: &[usize] = &[0usize, 109usize, 121usize, 165usize, 166usize, 0usize, 173usize, 72usize, 0usize, 0usize];
const FN_324_CALLEES: &[usize] = &[0usize, 173usize, 166usize, 71usize, 13usize, 3usize, 27usize, 72usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_325_GLOBALS: &[usize] = &[25usize];
const FN_325_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 166usize, 27usize, 72usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 124usize, 71usize, 109usize, 121usize, 165usize, 134usize, 2usize, 129usize, 121usize, 0usize, 59usize];
const FN_327_CALLEES: &[usize] = &[0usize, 71usize, 112usize, 166usize, 113usize, 3usize, 124usize, 109usize, 15usize, 165usize];
const FN_328_CALLEES: &[usize] = &[0usize, 166usize, 6usize];
const FN_329_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 11usize];
const FN_330_GLOBALS: &[usize] = &[24usize, 31usize, 26usize];
const FN_330_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 3usize, 73usize, 71usize, 0usize, 165usize, 4usize, 61usize, 74usize, 109usize, 1usize, 5usize, 2usize, 168usize];
const FN_331_CALLEES: &[usize] = &[0usize, 144usize, 166usize, 0usize];
const FN_332_CALLEES: &[usize] = &[0usize, 10usize, 146usize];
const FN_333_GLOBALS: &[usize] = &[24usize, 31usize, 26usize];
const FN_333_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 73usize, 61usize, 74usize, 71usize, 109usize, 5usize, 2usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 72usize, 173usize, 168usize, 63usize, 83usize, 176usize, 116usize, 10usize, 64usize, 170usize, 70usize];
const FN_335_CALLEES: &[usize] = &[0usize, 166usize, 166usize, 64usize, 116usize];
const FN_336_CALLEES: &[usize] = &[0usize, 130usize, 146usize];
const FN_337_CALLEES: &[usize] = &[0usize, 9usize, 146usize];
const FN_338_CALLEES: &[usize] = &[0usize, 83usize, 166usize, 176usize, 116usize, 10usize, 64usize, 170usize, 70usize];
const FN_339_CALLEES: &[usize] = &[0usize, 166usize, 64usize, 116usize];
const FN_340_CALLEES: &[usize] = &[0usize, 166usize, 102usize, 63usize, 7usize, 5usize, 168usize, 130usize];
const FN_341_CALLEES: &[usize] = &[0usize, 132usize, 127usize, 166usize, 63usize, 9usize];
const FN_342_CALLEES: &[usize] = &[0usize, 166usize, 72usize, 0usize, 71usize, 109usize, 122usize, 165usize, 138usize, 114usize];
const FN_343_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 71usize, 109usize, 122usize, 165usize, 138usize, 114usize];
const FN_344_CALLEES: &[usize] = &[0usize, 72usize, 166usize, 3usize, 71usize, 109usize, 122usize, 165usize, 115usize, 111usize];
const FN_345_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 71usize, 109usize, 11usize];
const FN_346_GLOBALS: &[usize] = &[24usize];
const FN_346_CALLEES: &[usize] = &[0usize, 113usize, 166usize, 13usize, 0usize, 59usize, 3usize, 112usize, 71usize, 112usize, 2usize, 165usize, 11usize, 4usize, 168usize];
const FN_347_GLOBALS: &[usize] = &[24usize];
const FN_347_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 3usize, 61usize, 168usize];
const FN_348_CALLEES: &[usize] = &[0usize, 71usize, 112usize, 166usize, 121usize, 166usize, 0usize, 59usize, 128usize, 123usize, 136usize, 137usize, 113usize, 13usize, 165usize, 14usize];
const FN_349_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_350_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_351_GLOBALS: &[usize] = &[24usize];
const FN_351_CALLEES: &[usize] = &[0usize, 0usize, 166usize, 0usize, 61usize, 59usize, 0usize];
const FN_352_CALLEES: &[usize] = &[0usize, 0usize, 166usize, 0usize];
const FN_353_CALLEES: &[usize] = &[0usize, 71usize, 112usize, 75usize, 166usize, 121usize, 166usize, 123usize, 136usize, 137usize, 124usize, 113usize, 2usize];
const FN_354_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 71usize, 153usize, 3usize, 168usize];
const FN_355_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 124usize, 71usize, 109usize, 122usize, 165usize, 0usize, 153usize, 3usize, 168usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 123usize, 109usize, 113usize, 72usize, 0usize, 71usize, 122usize, 165usize, 0usize, 173usize, 124usize, 153usize, 3usize, 168usize];
const FN_357_CALLEES: &[usize] = &[0usize, 128usize, 165usize, 166usize, 166usize, 135usize, 64usize, 116usize, 132usize, 2usize, 129usize, 128usize, 130usize, 0usize, 173usize, 6usize];
const FN_358_CALLEES: &[usize] = &[0usize, 112usize, 166usize, 116usize, 126usize, 145usize, 166usize, 113usize, 15usize, 0usize];
const FN_359_CALLEES: &[usize] = &[0usize, 112usize, 166usize, 116usize, 121usize, 165usize, 166usize, 0usize, 59usize, 113usize, 170usize, 126usize, 145usize, 2usize, 15usize, 0usize];
const FN_360_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 116usize, 0usize, 4usize, 170usize, 173usize, 112usize, 71usize, 122usize, 165usize, 123usize, 11usize, 121usize, 59usize, 128usize, 113usize, 2usize];
const FN_361_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 170usize, 116usize, 0usize, 173usize, 71usize, 2usize, 4usize, 13usize, 3usize, 11usize, 4usize, 168usize, 12usize, 143usize, 26usize, 4usize];
const FN_362_GLOBALS: &[usize] = &[35usize, 36usize];
const FN_362_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 5usize, 153usize, 0usize];
const FN_363_CALLEES: &[usize] = &[0usize, 1usize, 165usize];
const FN_364_CALLEES: &[usize] = &[0usize, 72usize, 166usize, 3usize, 71usize, 109usize, 122usize, 165usize, 138usize, 148usize];
const FN_365_GLOBALS: &[usize] = &[34usize];
const FN_365_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 147usize, 166usize, 0usize, 109usize, 1usize, 135usize];
const FN_366_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 26usize, 166usize, 5usize, 168usize];
const FN_367_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 165usize, 10usize, 166usize, 3usize, 168usize];
const FN_368_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 13usize, 4usize, 7usize, 71usize, 4usize, 2usize, 168usize, 3usize];
const FN_369_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 164usize, 165usize, 26usize, 4usize, 72usize, 108usize, 102usize, 4usize, 168usize];
const FN_370_CALLEES: &[usize] = &[0usize, 13usize, 108usize, 166usize, 102usize, 123usize, 26usize, 3usize, 168usize, 4usize, 27usize, 153usize];
const FN_371_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 71usize];
const FN_372_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 17usize];
const FN_373_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 0usize, 3usize, 17usize];
const FN_374_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 2usize, 0usize, 17usize, 153usize, 3usize, 3usize, 4usize, 168usize];
const FN_375_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 18usize, 3usize, 3usize];
const FN_376_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 0usize, 18usize, 3usize, 8usize, 3usize];
const FN_377_GLOBALS: &[usize] = &[24usize];
const FN_377_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 2usize, 0usize, 105usize, 17usize, 3usize, 61usize, 106usize, 168usize];
const FN_378_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 18usize, 3usize, 3usize, 2usize, 0usize, 13usize, 11usize, 4usize, 168usize];
const FN_379_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 0usize, 11usize, 16usize, 149usize, 13usize, 3usize, 3usize, 17usize, 7usize, 5usize, 6usize, 168usize];
const FN_380_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 166usize, 3usize, 168usize];
const FN_381_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 0usize, 173usize, 1usize, 2usize, 16usize, 0usize, 11usize, 151usize, 19usize, 7usize, 112usize, 113usize, 6usize, 5usize];
const FN_382_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 13usize, 3usize, 11usize, 4usize, 168usize];
const FN_383_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 4usize, 4usize, 168usize];
const FN_384_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 166usize, 164usize, 165usize, 2usize, 1usize, 168usize];
const FN_385_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 166usize, 0usize, 173usize, 0usize, 11usize, 16usize, 149usize, 111usize, 27usize, 110usize, 3usize, 4usize, 168usize];
const FN_386_CALLEES: &[usize] = &[0usize, 149usize, 137usize, 166usize, 13usize, 28usize, 72usize, 0usize, 71usize, 109usize, 121usize, 165usize, 166usize, 0usize, 173usize, 5usize, 121usize, 59usize, 131usize, 5usize, 3usize, 4usize, 27usize, 112usize, 4usize, 3usize, 168usize, 1usize, 154usize, 118usize, 138usize];
const FN_387_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 72usize, 0usize, 71usize, 109usize, 122usize, 165usize, 16usize];
const FN_388_CALLEES: &[usize] = &[0usize, 112usize];
const FN_389_CALLEES: &[usize] = &[0usize, 152usize, 166usize, 18usize, 19usize, 158usize, 20usize];
const FN_390_GLOBALS: &[usize] = &[24usize];
const FN_390_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 29usize, 2usize, 59usize, 76usize, 30usize, 168usize, 3usize, 71usize, 109usize, 72usize, 0usize, 122usize, 165usize, 166usize, 128usize, 130usize, 0usize, 173usize, 4usize, 121usize, 27usize, 110usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 108usize, 4usize, 173usize, 168usize];
const FN_392_CALLEES: &[usize] = &[0usize, 111usize];
const FN_393_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 3usize, 26usize, 4usize, 27usize, 4usize, 168usize, 1usize, 29usize, 14usize, 111usize, 115usize, 142usize, 30usize, 2usize, 0usize, 153usize];
const FN_394_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 118usize, 116usize, 3usize, 168usize, 166usize];
const FN_395_CALLEES: &[usize] = &[0usize, 154usize, 13usize, 116usize, 153usize, 4usize, 168usize];
const FN_396_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 2usize, 0usize];
const FN_397_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 0usize, 59usize, 2usize, 3usize, 114usize, 7usize, 5usize, 111usize, 168usize, 13usize, 3usize, 65usize, 4usize, 11usize, 66usize];
const FN_398_CALLEES: &[usize] = &[0usize, 116usize, 166usize, 72usize, 139usize, 149usize, 5usize, 165usize, 166usize, 121usize, 0usize, 59usize, 109usize, 121usize, 132usize, 5usize, 3usize, 13usize, 7usize, 5usize, 111usize, 168usize, 3usize];
const FN_399_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 117usize, 115usize, 118usize, 3usize, 116usize, 27usize, 150usize, 16usize, 6usize, 168usize];
const FN_400_CALLEES: &[usize] = &[0usize, 29usize, 14usize, 116usize, 26usize, 166usize, 140usize, 30usize, 2usize, 0usize, 4usize, 168usize];
const FN_401_CALLEES: &[usize] = &[0usize, 29usize, 14usize, 26usize, 166usize, 30usize, 2usize, 0usize, 4usize, 168usize];
const FN_402_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 4usize, 26usize, 166usize, 0usize, 4usize, 0usize, 29usize, 31usize, 2usize, 13usize, 30usize, 3usize, 168usize, 143usize];
const FN_403_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 29usize, 2usize, 166usize, 14usize, 0usize, 4usize, 26usize, 30usize, 168usize, 3usize];
const FN_404_CALLEES: &[usize] = &[0usize, 157usize, 29usize, 13usize, 30usize, 166usize, 26usize, 14usize, 31usize, 2usize, 0usize, 168usize, 3usize, 118usize, 143usize];
const FN_405_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 112usize];
const FN_406_CALLEES: &[usize] = &[0usize, 0usize, 145usize, 13usize, 138usize, 144usize, 4usize, 166usize, 3usize, 168usize, 156usize, 29usize, 30usize, 26usize, 2usize, 4usize];
const FN_407_CALLEES: &[usize] = &[0usize, 71usize, 166usize, 2usize, 4usize, 0usize, 109usize, 122usize, 165usize, 122usize, 3usize, 0usize, 173usize, 11usize];
const FN_408_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 3usize, 148usize];
const FN_409_CALLEES: &[usize] = &[0usize, 166usize, 72usize, 0usize];
const FN_410_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 166usize, 2usize, 1usize, 168usize];
const FN_411_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 13usize, 71usize, 27usize, 153usize, 3usize, 72usize, 26usize, 109usize, 121usize, 165usize, 166usize, 0usize, 173usize, 168usize];
const FN_412_CALLEES: &[usize] = &[0usize, 166usize, 125usize, 13usize, 14usize, 3usize, 0usize, 27usize, 153usize, 71usize, 168usize, 1usize, 146usize, 147usize, 159usize, 149usize, 165usize, 112usize, 4usize, 26usize];
const FN_413_CALLEES: &[usize] = &[0usize, 166usize, 126usize, 165usize, 5usize];
const FN_414_CALLEES: &[usize] = &[0usize, 125usize, 166usize, 0usize, 13usize, 72usize, 123usize, 116usize, 117usize, 0usize, 71usize, 109usize, 121usize, 165usize, 166usize, 0usize, 59usize, 1usize, 146usize, 3usize, 168usize, 147usize, 159usize, 149usize];
const FN_415_CALLEES: &[usize] = &[0usize, 166usize, 165usize, 59usize, 160usize, 126usize, 170usize, 116usize, 155usize, 17usize, 141usize, 9usize, 10usize, 8usize];
const FN_416_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 0usize, 59usize, 17usize, 141usize, 165usize, 8usize, 7usize, 5usize];
const FN_417_CALLEES: &[usize] = &[0usize, 166usize, 21usize, 160usize, 8usize, 170usize, 116usize, 9usize];
const FN_418_CALLEES: &[usize] = &[0usize, 166usize, 21usize, 160usize, 8usize, 170usize, 116usize, 9usize, 0usize, 173usize, 125usize, 127usize];
const FN_419_GLOBALS: &[usize] = &[24usize];
const FN_419_CALLEES: &[usize] = &[0usize, 59usize];
const FN_420_GLOBALS: &[usize] = &[29usize, 24usize];
const FN_420_CALLEES: &[usize] = &[0usize, 173usize, 166usize, 71usize, 2usize, 61usize, 4usize];
const FN_421_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 110usize];
const FN_422_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 168usize];
const FN_423_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 116usize, 170usize];
const FN_424_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 116usize, 0usize, 24usize, 170usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 168usize];
const FN_425_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 116usize, 0usize, 21usize, 11usize, 24usize, 0usize, 1usize, 0usize, 102usize];
const FN_426_GLOBALS: &[usize] = &[29usize];
const FN_426_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 166usize, 0usize, 161usize, 170usize, 116usize, 1usize, 24usize, 59usize, 0usize, 4usize, 71usize, 2usize, 3usize, 152usize, 20usize, 0usize, 1usize, 0usize, 151usize, 1usize, 11usize, 21usize, 11usize, 168usize];
const FN_427_GLOBALS: &[usize] = &[24usize];
const FN_427_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 21usize, 61usize, 13usize, 150usize, 170usize, 116usize];
const FN_428_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 170usize, 116usize, 21usize, 1usize, 11usize];
const FN_429_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 0usize, 24usize, 1usize, 13usize, 4usize, 3usize, 168usize, 11usize];
const FN_430_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 13usize, 170usize, 116usize, 1usize, 13usize, 4usize, 3usize, 168usize];
const FN_431_CALLEES: &[usize] = &[0usize, 126usize, 165usize, 166usize, 0usize, 11usize, 8usize, 7usize];
const FN_432_CALLEES: &[usize] = &[0usize, 166usize, 24usize];
const FN_433_CALLEES: &[usize] = &[0usize, 166usize];
const FN_434_CALLEES: &[usize] = &[0usize, 166usize, 116usize, 1usize, 0usize, 59usize, 170usize];
const FN_435_CALLEES: &[usize] = &[0usize, 166usize, 24usize, 170usize, 116usize];
const FN_436_CALLEES: &[usize] = &[0usize, 139usize, 63usize, 13usize, 166usize, 3usize, 108usize, 4usize, 67usize, 168usize];
const FN_437_GLOBALS: &[usize] = &[29usize];
const FN_437_CALLEES: &[usize] = &[0usize, 166usize, 112usize, 5usize, 21usize, 160usize, 8usize, 9usize, 0usize, 162usize];
const FN_438_CALLEES: &[usize] = &[0usize, 105usize, 164usize, 104usize];
const FN_439_GLOBALS: &[usize] = &[32usize, 29usize];
const FN_439_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 166usize, 134usize, 0usize, 173usize, 125usize, 127usize, 126usize, 145usize, 165usize, 125usize, 112usize, 143usize, 170usize, 117usize, 23usize, 5usize, 21usize, 160usize, 8usize, 9usize, 10usize, 22usize];
const FN_440_CALLEES: &[usize] = &[0usize, 107usize, 163usize, 106usize, 166usize];
const FN_441_CALLEES: &[usize] = &[166usize];
const FN_463_CALLEES: &[usize] = &[166usize];
const FN_464_CALLEES: &[usize] = &[166usize];
const FN_467_CALLEES: &[usize] = &[166usize];
const FN_470_CALLEES: &[usize] = &[159usize];
const FN_472_CALLEES: &[usize] = &[166usize];
const FN_475_CALLEES: &[usize] = &[166usize];
const FN_484_CALLEES: &[usize] = &[166usize];
const FN_485_CALLEES: &[usize] = &[166usize];
const FN_488_CALLEES: &[usize] = &[166usize];
const FN_490_CALLEES: &[usize] = &[166usize];
const FN_491_CALLEES: &[usize] = &[166usize];
const FN_493_CALLEES: &[usize] = &[166usize];
const FN_494_CALLEES: &[usize] = &[166usize];
const FN_495_CALLEES: &[usize] = &[173usize];
const FN_497_CALLEES: &[usize] = &[172usize];
const FN_498_CALLEES: &[usize] = &[166usize];
const FN_500_CALLEES: &[usize] = &[166usize];
const FN_504_CALLEES: &[usize] = &[166usize];
const FN_505_CALLEES: &[usize] = &[166usize];
const FN_508_CALLEES: &[usize] = &[166usize];
const FN_509_CALLEES: &[usize] = &[166usize];
const FN_511_CALLEES: &[usize] = &[166usize];
const FN_514_CALLEES: &[usize] = &[0usize, 166usize, 165usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b817d5743d83, step: None, globals: &[], callees: FN_319_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_91042a9fd245, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9bdb6ea79e7a, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_8b1879040661, step: None, globals: &[], callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f322e9d48b53, step: None, globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_58259e10b3f4, step: None, globals: &[], callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_269ed3315896, step: None, globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5b6ec500f6f8, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d888033f3f6e, step: None, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_79b6e8c45e4e, step: None, globals: &[], callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4ea2abab7884, step: None, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e29cdabad067, step: None, globals: &[], callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_aae20f87b9e1, step: None, globals: &[], callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4f8d85c16174, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ec469ca82b95, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_90e532a43c49, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_90e532a43c49_step), globals: &[], callees: FN_359_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e5a4fbbfe0d2, step: None, globals: &[], callees: FN_431_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_f11f8b8d5508, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_f11f8b8d5508_step), globals: &[], callees: FN_434_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_7b0537c5e408, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d415e1a0e1ef, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0797209896bd, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5854868cae17, step: None, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3e8b403bacea_step), globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ce275cd22a80, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a62a7501dc4c, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_bff74eab5e9d, step: None, globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_99b30a2f8023, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_7b5065e5ca9e, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_45c6a999ec2c, step: None, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9a30be9d1c9f, step: None, globals: &[], callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8632e649eff6, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0a2ec038fe0c, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_808a68e84229, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_2503bf939ca9, step: None, globals: &[], callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_82ad2bf3cf24, step: None, globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8ffac9a73fdf, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_9cbf2fde2971, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_9cbf2fde2971_step), globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_382bd9bf3bc3, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_382bd9bf3bc3_step), globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b91d5387f1ea, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ec27628a724b, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_ec27628a724b_step), globals: &[], callees: FN_425_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_5cae3ca4b192, step: None, globals: &[], callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_15f8c38bc8e0, step: None, globals: &[], callees: FN_433_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_10105dd72a7b, step: None, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e4df56110ade, step: None, globals: &[], callees: FN_428_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d27ebada3f5e, step: None, globals: &[], callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_5aa83fd78840, step: None, globals: &[], callees: FN_430_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7ac76c637f62, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_12070b02595d, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_601ad6c8a246, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b96fbe172a93, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_32ab3a3df080, step: None, globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496_step), globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_332ff1f852b1, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2bee69eae73b, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_24f235dea10b, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8deab181b043, step: None, globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_97a633bf710f, step: None, globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_dfff0766e49b, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_c6754b32feaf, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_479c389a72ee, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_c06952c00bac, step: None, globals: &[], callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_2eb67990b5d1, step: None, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_9fd8b7a44181_step), globals: &[], callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_3fba3dcf2d48, step: None, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_6c8a1c3df591, step: None, globals: &[], callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_653f4790895f, step: None, globals: &[], callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_773fe50b5b26, step: None, globals: &[], callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_053205d29a06, step: None, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_b833a93f6e03, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_6b514a5ef125, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_a4216dd48a60_step), globals: &[], callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_e5e266eea04b, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_7734a6f3d3fe, step: None, globals: &[], callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0717950c6984, step: None, globals: &[], callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a50d91e910ff, step: None, globals: &[], callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_470_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_491_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_495_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_497_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_500_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_475_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_488_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_493_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ea0ab680c7cd, step: None, globals: &[], callees: FN_379_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e32183a8b946, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_311_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_7bf55ae11c57, step: None, globals: &[], callees: FN_349_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_63d5328cb85d, step: None, globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e3c5746bce6c, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ca2f44c9c36d, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_7acd477f227e, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a17657a17dd9, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_33b36f6d405b, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e011f15ff5cb, step: None, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_463_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_490_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_494_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1520f078f33c, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2dbdaa9f22ef, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_226d7b6fab88, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_63d63a138a99, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ed0cd21837b5, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_fbb25452354f, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_001f4118f1df, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_4f53ce3bbf18_step), globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_f95b1a847a80, step: None, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_10080e617c5e, step: None, globals: &[], callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_f980e7fe3664, step: None, globals: &[], callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_472_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_504_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_505_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d34b5319eb40, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_023ccc3edf91, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_509_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_ccdb77462f68, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_ef343691739d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_95410fcf1b60, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4526cf51de46, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c5cf3b94cb66, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b7ba489a6aae, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8f78088c7159, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a6b6e44380da, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e3c70c83131, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_898733027aaf, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_898733027aaf_step), globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_49acadc9945d, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d7254f2bac24, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e7832223903b, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_9d4377adb44a, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5030769180d2, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_754b80282c2c, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab09ab8e028e, step: None, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2c4dd4deba78, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a633aa78ba0f, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5c11e72c9404, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7e56b8999f70, step: None, globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_30ba28b0780c, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b1fe8061a79c, step: None, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a22b85ae0512, step: None, globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_7a9967c0887e, step: None, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_9935e3da7590, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bee9cbbe507f, step: None, globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_3b06666e1c75, step: None, globals: &[], callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_e88298083e10, step: None, globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_4f56dd360f45, step: None, globals: &[], callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_419c1a3b749d, step: None, globals: &[], callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_d2d6fb73299e, step: None, globals: &[], callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_368ecd2ab853, step: None, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_d0618fd14acc, step: None, globals: &[], callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_ecaafb90cd9f, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_108f16cb088f, step: None, globals: &[], callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_43dde9e70384, step: None, globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a686a2b722d3, step: None, globals: &[], callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_172ce3da87ed_step), globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_20c03c51a454, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_20c03c51a454_step), globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_498_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0033e871dc28, step: None, globals: &[], callees: FN_401_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_511_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_484_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_508_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_54f14a3913fb, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_514_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_3c16b9b5e27f, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I64_I64_I32_I32_RET_I32,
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
    (1116720u128, [0x41, 0xc3, 0x4f, 0xee, 0x05, 0x1c, 0x9d, 0x5a, 0x7e, 0xc0, 0x46, 0x1e, 0x1b, 0xf7, 0x01, 0xaa, 0xbd, 0x39, 0x11, 0x86, 0x04, 0x0e, 0x9e, 0xbf, 0xcf, 0x33, 0x0e, 0xdb, 0x05, 0xa1, 0xb2, 0xf9]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590015373",
    accounting_version: 2u32,
    wasm_sha256: [0xd4, 0xd1, 0x71, 0x2b, 0x6e, 0xb9, 0x91, 0xd8, 0xd2, 0x65, 0xb1, 0x95, 0x3f, 0xd9, 0x77, 0xba, 0x59, 0x90, 0x11, 0x66, 0xe5, 0x22, 0xc9, 0x19, 0x7c, 0x7f, 0xa9, 0xba, 0xd6, 0xdb, 0xd9, 0x9b],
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
    let g34: i32 = 0i32;
    let g35: i32 = 0i32;
    let g36: i32 = 0i32;
    let g37: i32 = 256i32;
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
    vm.heap_ptr = g37;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36];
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
            "__c_33" => self.vm.globals_i32.get(34usize).copied(),
            "__c_34" => self.vm.globals_i32.get(35usize).copied(),
            "__c_35" => self.vm.globals_i32.get(36usize).copied(),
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

