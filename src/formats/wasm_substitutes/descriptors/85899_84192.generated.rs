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

//! Generated native Rust WebAssembly substitute descriptors `85899_84192`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize];
const FN_0_CALLEES: &[usize] = &[89usize];
const FN_1_CALLEES: &[usize] = &[0usize, 89usize];
const FN_2_CALLEES: &[usize] = &[0usize, 89usize];
const FN_3_CALLEES: &[usize] = &[0usize, 1usize, 89usize];
const FN_4_CALLEES: &[usize] = &[0usize, 2usize, 89usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 4usize, 89usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 89usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 89usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 0usize, 89usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 12usize, 89usize];
const FN_10_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 89usize];
const FN_11_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 84usize, 3usize, 89usize];
const FN_12_CALLEES: &[usize] = &[0usize, 85usize];
const FN_13_CALLEES: &[usize] = &[0usize, 85usize];
const FN_14_CALLEES: &[usize] = &[0usize, 7usize, 8usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize, 90usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize, 90usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize, 8usize, 89usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize, 8usize, 89usize];
const FN_20_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 3usize, 4usize, 1usize, 5usize, 89usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 6usize, 0usize, 89usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 7usize, 1usize, 5usize, 0usize, 9usize];
const FN_25_GLOBALS: &[usize] = &[9usize];
const FN_25_CALLEES: &[usize] = &[0usize, 85usize];
const FN_26_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 89usize];
const FN_27_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 89usize];
const FN_28_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 89usize];
const FN_29_CALLEES: &[usize] = &[0usize, 2usize, 89usize];
const FN_30_CALLEES: &[usize] = &[0usize, 5usize, 89usize];
const FN_31_CALLEES: &[usize] = &[0usize, 7usize, 89usize];
const FN_32_CALLEES: &[usize] = &[0usize, 2usize, 89usize];
const FN_33_CALLEES: &[usize] = &[0usize, 86usize, 87usize, 1usize, 88usize, 0usize, 5usize, 89usize];
const FN_34_CALLEES: &[usize] = &[0usize, 86usize, 87usize, 0usize, 88usize, 1usize, 5usize, 89usize];
const FN_35_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 89usize, 89usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 89usize, 89usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 90usize, 86usize, 19usize, 88usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 90usize, 86usize, 20usize, 88usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 7usize, 13usize, 91usize];
const FN_40_CALLEES: &[usize] = &[0usize, 7usize, 14usize, 91usize];
const FN_41_CALLEES: &[usize] = &[0usize, 15usize, 91usize];
const FN_42_CALLEES: &[usize] = &[0usize, 87usize, 0usize, 2usize, 88usize];
const FN_43_CALLEES: &[usize] = &[0usize, 87usize, 1usize, 5usize, 89usize, 88usize];
const FN_44_GLOBALS: &[usize] = &[9usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 85usize, 89usize, 2usize, 4usize, 8usize, 9usize, 84usize, 91usize, 2usize, 7usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 92usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 89usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 89usize];
const FN_47_CALLEES: &[usize] = &[0usize, 89usize];
const FN_48_CALLEES: &[usize] = &[0usize, 89usize];
const FN_49_CALLEES: &[usize] = &[0usize, 0usize];
const FN_50_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize, 90usize];
const FN_51_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 89usize];
const FN_52_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 89usize];
const FN_53_CALLEES: &[usize] = &[0usize, 1usize, 89usize];
const FN_54_CALLEES: &[usize] = &[0usize, 15usize];
const FN_55_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_56_GLOBALS: &[usize] = &[12usize];
const FN_56_CALLEES: &[usize] = &[0usize, 19usize, 10usize, 10usize];
const FN_57_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_58_GLOBALS: &[usize] = &[12usize];
const FN_58_CALLEES: &[usize] = &[0usize, 21usize, 10usize, 10usize];
const FN_59_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 13usize, 9usize, 88usize, 93usize, 91usize, 94usize, 1usize, 4usize];
const FN_60_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 13usize, 95usize, 0usize, 96usize, 87usize, 88usize, 2usize, 91usize, 13usize, 9usize, 93usize, 94usize, 20usize, 92usize, 97usize];
const FN_61_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 0usize, 93usize];
const FN_62_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 0usize, 93usize];
const FN_63_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 89usize, 21usize, 98usize, 2usize, 4usize, 99usize, 100usize, 101usize, 102usize, 94usize, 1usize, 10usize, 0usize, 8usize, 19usize, 17usize, 86usize, 95usize, 91usize, 2usize, 12usize, 1usize, 5usize];
const FN_64_CALLEES: &[usize] = &[0usize, 4usize, 0usize, 16usize, 8usize, 0usize, 90usize, 89usize, 14usize, 93usize];
const FN_65_CALLEES: &[usize] = &[0usize, 20usize, 86usize, 15usize, 89usize];
const FN_66_CALLEES: &[usize] = &[0usize, 26usize, 15usize, 89usize];
const FN_67_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 15usize, 14usize, 8usize, 21usize, 94usize, 17usize, 20usize, 86usize, 4usize, 21usize, 93usize];
const FN_68_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 15usize, 14usize, 20usize, 86usize, 93usize];
const FN_69_GLOBALS: &[usize] = &[9usize];
const FN_69_CALLEES: &[usize] = &[0usize, 85usize, 15usize, 16usize, 89usize, 16usize, 14usize, 17usize, 2usize, 10usize, 91usize, 15usize, 20usize, 5usize, 10usize, 10usize, 22usize, 93usize];
const FN_70_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_71_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_72_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 8usize, 3usize, 16usize, 15usize, 14usize, 2usize, 16usize, 5usize, 21usize, 102usize, 94usize, 91usize, 100usize, 97usize, 96usize, 10usize, 4usize, 93usize];
const FN_73_CALLEES: &[usize] = &[0usize, 20usize, 86usize];
const FN_74_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 23usize, 20usize, 86usize, 4usize, 8usize];
const FN_75_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 23usize, 29usize, 0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 89usize, 23usize, 20usize, 86usize, 4usize];
const FN_77_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 23usize, 20usize, 103usize, 89usize, 9usize, 4usize, 8usize, 86usize, 93usize, 7usize, 10usize, 11usize, 13usize];
const FN_78_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 2usize, 89usize, 23usize, 20usize, 103usize, 16usize, 8usize, 86usize, 93usize, 9usize, 14usize];
const FN_79_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 89usize, 23usize, 20usize, 103usize, 21usize, 90usize, 22usize, 86usize, 9usize, 8usize, 5usize, 4usize, 93usize, 87usize, 104usize, 88usize, 92usize, 13usize];
const FN_80_GLOBALS: &[usize] = &[9usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 90usize, 89usize, 19usize, 2usize, 0usize, 17usize];
const FN_81_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 23usize, 20usize, 103usize, 89usize, 4usize, 5usize, 90usize, 30usize, 7usize, 9usize, 8usize, 86usize, 5usize, 4usize, 93usize, 10usize, 87usize, 104usize, 88usize, 92usize, 97usize, 102usize, 96usize, 13usize, 100usize];
const FN_82_CALLEES: &[usize] = &[0usize, 89usize];
const FN_83_CALLEES: &[usize] = &[0usize, 89usize];
const FN_84_CALLEES: &[usize] = &[0usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 3usize, 11usize];
const FN_86_CALLEES: &[usize] = &[0usize, 4usize, 11usize, 89usize];
const FN_87_CALLEES: &[usize] = &[0usize, 6usize, 3usize];
const FN_88_CALLEES: &[usize] = &[0usize, 89usize];
const FN_89_CALLEES: &[usize] = &[0usize, 1usize, 89usize];
const FN_90_CALLEES: &[usize] = &[0usize, 2usize, 89usize];
const FN_91_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 31usize, 89usize];
const FN_92_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 33usize, 89usize, 32usize];
const FN_93_GLOBALS: &[usize] = &[1usize];
const FN_93_CALLEES: &[usize] = &[0usize, 3usize, 11usize, 4usize, 89usize];
const FN_94_GLOBALS: &[usize] = &[1usize];
const FN_94_CALLEES: &[usize] = &[0usize, 39usize, 90usize, 89usize, 6usize, 12usize, 18usize];
const FN_95_GLOBALS: &[usize] = &[1usize];
const FN_95_CALLEES: &[usize] = &[0usize, 4usize, 89usize];
const FN_96_GLOBALS: &[usize] = &[1usize];
const FN_96_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 89usize];
const FN_97_GLOBALS: &[usize] = &[1usize];
const FN_97_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 89usize];
const FN_98_CALLEES: &[usize] = &[0usize, 105usize];
const FN_99_CALLEES: &[usize] = &[0usize, 105usize];
const FN_100_CALLEES: &[usize] = &[0usize, 3usize, 13usize, 11usize, 8usize];
const FN_101_CALLEES: &[usize] = &[0usize, 33usize, 90usize];
const FN_102_CALLEES: &[usize] = &[0usize, 33usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 90usize];
const FN_104_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_105_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_106_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_107_GLOBALS: &[usize] = &[13usize];
const FN_107_CALLEES: &[usize] = &[0usize, 38usize];
const FN_108_GLOBALS: &[usize] = &[9usize];
const FN_108_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_109_GLOBALS: &[usize] = &[16usize, 13usize, 1usize];
const FN_109_CALLEES: &[usize] = &[0usize, 105usize, 89usize, 44usize];
const FN_110_CALLEES: &[usize] = &[0usize, 37usize, 3usize, 11usize, 12usize, 6usize];
const FN_111_CALLEES: &[usize] = &[0usize, 38usize, 3usize, 11usize, 12usize, 6usize];
const FN_112_GLOBALS: &[usize] = &[13usize];
const FN_112_CALLEES: &[usize] = &[0usize, 105usize, 45usize, 11usize, 90usize, 8usize, 33usize, 106usize, 0usize, 3usize];
const FN_113_GLOBALS: &[usize] = &[13usize, 16usize, 15usize];
const FN_113_CALLEES: &[usize] = &[0usize, 105usize, 90usize];
const FN_114_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_114_CALLEES: &[usize] = &[0usize, 40usize, 37usize, 89usize];
const FN_115_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_115_CALLEES: &[usize] = &[0usize, 41usize, 38usize, 89usize];
const FN_116_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_116_CALLEES: &[usize] = &[0usize, 42usize, 39usize, 89usize];
const FN_117_GLOBALS: &[usize] = &[13usize, 2usize, 16usize, 15usize, 1usize];
const FN_117_CALLEES: &[usize] = &[0usize, 105usize, 89usize, 45usize, 26usize, 31usize, 33usize, 106usize, 44usize];
const FN_118_GLOBALS: &[usize] = &[13usize, 2usize, 16usize, 15usize];
const FN_118_CALLEES: &[usize] = &[0usize, 105usize, 89usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_119_CALLEES: &[usize] = &[0usize, 48usize, 90usize, 33usize, 89usize, 37usize, 38usize];
const FN_120_CALLEES: &[usize] = &[0usize, 2usize, 89usize];
const FN_121_CALLEES: &[usize] = &[0usize, 5usize, 89usize];
const FN_122_CALLEES: &[usize] = &[0usize, 7usize, 89usize];
const FN_123_CALLEES: &[usize] = &[0usize, 2usize, 89usize];
const FN_124_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 89usize, 89usize, 32usize, 19usize, 31usize];
const FN_125_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 89usize, 89usize, 86usize, 3usize, 87usize, 0usize, 88usize, 1usize, 5usize, 2usize, 4usize];
const FN_126_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_127_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_128_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_129_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 10usize, 24usize, 86usize, 4usize, 0usize];
const FN_130_GLOBALS: &[usize] = &[18usize];
const FN_130_CALLEES: &[usize] = &[0usize, 51usize, 4usize, 4usize, 89usize];
const FN_131_CALLEES: &[usize] = &[0usize, 4usize, 4usize];
const FN_132_GLOBALS: &[usize] = &[18usize];
const FN_132_CALLEES: &[usize] = &[0usize, 4usize, 2usize, 10usize, 0usize, 86usize, 89usize];
const FN_133_GLOBALS: &[usize] = &[18usize];
const FN_133_CALLEES: &[usize] = &[0usize, 86usize, 89usize];
const FN_134_CALLEES: &[usize] = &[0usize, 94usize, 53usize];
const FN_135_CALLEES: &[usize] = &[0usize, 2usize, 10usize, 0usize, 89usize, 55usize];
const FN_136_CALLEES: &[usize] = &[0usize, 45usize, 55usize, 33usize, 55usize];
const FN_137_CALLEES: &[usize] = &[0usize, 11usize, 4usize, 1usize, 5usize, 55usize, 1usize];
const FN_138_CALLEES: &[usize] = &[0usize, 6usize, 6usize];
const FN_139_GLOBALS: &[usize] = &[9usize];
const FN_139_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 89usize, 24usize, 1usize, 1usize, 5usize, 0usize];
const FN_140_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_140_CALLEES: &[usize] = &[0usize, 89usize, 58usize];
const FN_141_GLOBALS: &[usize] = &[13usize, 1usize, 16usize];
const FN_141_CALLEES: &[usize] = &[0usize, 58usize, 90usize, 89usize, 0usize, 85usize, 37usize, 46usize];
const FN_142_GLOBALS: &[usize] = &[1usize];
const FN_142_CALLEES: &[usize] = &[0usize, 59usize, 90usize, 89usize, 2usize];
const FN_143_GLOBALS: &[usize] = &[1usize];
const FN_143_CALLEES: &[usize] = &[0usize, 59usize, 90usize, 89usize, 3usize];
const FN_144_GLOBALS: &[usize] = &[1usize];
const FN_144_CALLEES: &[usize] = &[0usize, 59usize, 90usize, 89usize, 4usize];
const FN_145_GLOBALS: &[usize] = &[1usize];
const FN_145_CALLEES: &[usize] = &[0usize, 60usize, 90usize, 89usize, 39usize];
const FN_146_GLOBALS: &[usize] = &[1usize];
const FN_146_CALLEES: &[usize] = &[0usize, 60usize, 90usize, 89usize, 40usize];
const FN_147_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 4usize, 17usize, 2usize, 5usize, 8usize, 22usize, 1usize, 1usize, 2usize, 10usize, 1usize, 0usize, 7usize, 15usize, 93usize, 55usize];
const FN_148_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 10usize, 10usize, 24usize, 87usize, 104usize];
const FN_149_CALLEES: &[usize] = &[0usize, 106usize, 57usize, 95usize];
const FN_150_CALLEES: &[usize] = &[0usize, 107usize];
const FN_151_CALLEES: &[usize] = &[0usize, 107usize];
const FN_152_CALLEES: &[usize] = &[0usize, 58usize, 110usize];
const FN_153_CALLEES: &[usize] = &[0usize, 58usize, 111usize];
const FN_154_CALLEES: &[usize] = &[0usize, 58usize, 112usize];
const FN_155_CALLEES: &[usize] = &[0usize, 58usize, 84usize];
const FN_156_GLOBALS: &[usize] = &[18usize];
const FN_156_CALLEES: &[usize] = &[0usize, 52usize, 90usize, 89usize];
const FN_157_CALLEES: &[usize] = &[0usize, 89usize];
const FN_158_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 4usize, 17usize, 8usize, 24usize, 1usize, 2usize, 10usize, 15usize, 0usize, 7usize, 93usize];
const FN_159_CALLEES: &[usize] = &[0usize, 4usize, 17usize, 8usize, 24usize, 1usize, 4usize, 9usize, 10usize, 10usize, 15usize, 93usize, 51usize];
const FN_160_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 89usize, 4usize, 25usize, 8usize, 24usize, 1usize, 22usize, 3usize, 2usize, 10usize, 1usize, 0usize, 93usize, 51usize];
const FN_161_GLOBALS: &[usize] = &[18usize];
const FN_161_CALLEES: &[usize] = &[0usize, 108usize, 65usize, 55usize, 57usize, 113usize, 112usize, 66usize];
const FN_162_CALLEES: &[usize] = &[0usize, 66usize, 68usize];
const FN_163_CALLEES: &[usize] = &[0usize, 106usize, 67usize, 55usize];
const FN_164_CALLEES: &[usize] = &[0usize, 4usize, 22usize, 103usize, 10usize, 10usize, 24usize, 104usize, 87usize];
const FN_165_CALLEES: &[usize] = &[0usize, 57usize, 110usize, 89usize, 113usize, 4usize, 4usize, 24usize, 1usize, 25usize, 10usize, 10usize, 1usize, 5usize, 8usize, 10usize, 1usize, 9usize, 93usize, 51usize, 4usize, 96usize, 88usize, 3usize, 0usize, 2usize, 114usize, 90usize, 5usize, 22usize, 115usize, 116usize, 71usize, 8usize, 9usize];
const FN_166_GLOBALS: &[usize] = &[18usize, 2usize];
const FN_166_CALLEES: &[usize] = &[0usize, 52usize, 89usize, 72usize, 106usize, 55usize];
const FN_167_GLOBALS: &[usize] = &[18usize, 2usize];
const FN_167_CALLEES: &[usize] = &[0usize, 52usize, 89usize, 72usize, 55usize];
const FN_168_CALLEES: &[usize] = &[0usize, 74usize, 90usize, 67usize, 68usize, 89usize];
const FN_169_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 72usize, 55usize];
const FN_170_CALLEES: &[usize] = &[0usize, 25usize, 90usize, 87usize, 24usize];
const FN_171_CALLEES: &[usize] = &[0usize, 2usize];
const FN_172_CALLEES: &[usize] = &[0usize, 2usize];
const FN_173_CALLEES: &[usize] = &[0usize, 0usize, 89usize];
const FN_174_CALLEES: &[usize] = &[0usize, 1usize, 89usize];
const FN_175_CALLEES: &[usize] = &[0usize, 89usize];
const FN_176_CALLEES: &[usize] = &[0usize, 89usize];
const FN_177_CALLEES: &[usize] = &[0usize, 89usize];
const FN_178_CALLEES: &[usize] = &[0usize, 0usize, 89usize, 1usize, 0usize];
const FN_179_CALLEES: &[usize] = &[0usize, 89usize, 1usize];
const FN_180_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_181_CALLEES: &[usize] = &[0usize, 16usize, 14usize];
const FN_182_CALLEES: &[usize] = &[0usize, 1usize];
const FN_183_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_184_CALLEES: &[usize] = &[0usize, 29usize, 16usize];
const FN_185_CALLEES: &[usize] = &[0usize, 27usize, 16usize];
const FN_186_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_187_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_188_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_189_CALLEES: &[usize] = &[0usize, 4usize, 89usize, 9usize, 10usize, 9usize, 11usize, 117usize, 13usize, 8usize, 5usize, 10usize, 26usize, 93usize];
const FN_190_CALLEES: &[usize] = &[0usize, 5usize, 4usize, 0usize, 89usize, 8usize, 118usize];
const FN_191_CALLEES: &[usize] = &[0usize, 9usize, 4usize, 8usize, 10usize, 13usize, 23usize, 2usize, 11usize, 0usize, 4usize, 93usize];
const FN_192_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 4usize, 8usize, 10usize, 15usize, 23usize, 30usize, 16usize, 4usize];
const FN_193_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 23usize, 20usize, 103usize, 4usize];
const FN_194_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 23usize, 20usize, 86usize, 4usize, 89usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 23usize, 20usize, 86usize, 0usize, 89usize, 4usize, 2usize, 90usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 90usize, 4usize, 4usize, 89usize];
const FN_197_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 23usize, 20usize, 86usize, 9usize, 0usize, 89usize, 2usize, 90usize];
const FN_198_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 90usize, 103usize, 30usize, 7usize, 89usize];
const FN_199_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 23usize, 22usize, 103usize, 4usize, 1usize, 8usize, 20usize, 86usize, 16usize, 90usize, 4usize, 4usize, 14usize, 5usize, 93usize, 89usize];
const FN_200_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 23usize, 21usize, 20usize, 86usize, 89usize, 93usize];
const FN_201_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 23usize, 20usize, 86usize, 4usize, 10usize, 10usize, 14usize];
const FN_202_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 23usize, 4usize, 21usize, 22usize, 86usize, 69usize, 89usize, 20usize, 0usize, 1usize, 8usize, 11usize, 2usize, 16usize, 90usize, 14usize, 93usize, 10usize];
const FN_203_CALLEES: &[usize] = &[0usize, 89usize, 119usize];
const FN_204_CALLEES: &[usize] = &[0usize, 86usize, 89usize, 93usize];
const FN_205_CALLEES: &[usize] = &[0usize, 89usize, 93usize, 86usize];
const FN_206_CALLEES: &[usize] = &[0usize, 86usize];
const FN_207_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 23usize, 20usize, 4usize, 86usize, 89usize, 1usize, 5usize, 90usize, 116usize, 0usize, 1usize, 0usize, 6usize, 4usize, 14usize, 4usize, 9usize, 73usize, 14usize, 16usize, 14usize, 93usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 10usize, 8usize, 16usize, 2usize, 74usize, 75usize, 76usize, 5usize, 103usize, 69usize];
const FN_208_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 16usize, 90usize, 1usize, 4usize, 8usize, 23usize, 20usize, 86usize, 4usize, 89usize, 14usize, 9usize, 103usize, 15usize, 93usize, 2usize];
const FN_209_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 23usize, 20usize, 4usize, 86usize, 5usize, 90usize, 6usize, 14usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 9usize, 8usize, 4usize, 89usize, 93usize];
const FN_210_CALLEES: &[usize] = &[0usize, 0usize, 10usize, 1usize, 4usize, 9usize, 23usize, 20usize, 86usize, 4usize, 10usize];
const FN_211_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 89usize, 23usize, 20usize, 86usize, 4usize, 12usize, 72usize, 0usize, 16usize, 90usize, 8usize, 10usize, 9usize, 14usize, 93usize];
const FN_212_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 90usize, 1usize, 4usize, 9usize, 23usize, 20usize, 86usize, 4usize, 7usize, 8usize, 9usize, 14usize, 89usize, 14usize, 93usize, 3usize, 2usize, 8usize, 4usize];
const FN_213_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 90usize, 1usize, 4usize, 9usize, 23usize, 20usize, 86usize, 4usize, 7usize, 8usize, 14usize, 9usize, 89usize, 14usize, 5usize, 4usize, 93usize, 69usize, 8usize, 15usize, 16usize];
const FN_214_CALLEES: &[usize] = &[0usize, 99usize, 89usize];
const FN_215_CALLEES: &[usize] = &[0usize, 120usize, 4usize, 4usize];
const FN_216_CALLEES: &[usize] = &[0usize, 77usize, 119usize, 78usize, 5usize, 8usize, 27usize, 120usize, 4usize, 89usize, 14usize];
const FN_217_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_218_CALLEES: &[usize] = &[0usize, 78usize, 5usize, 8usize, 27usize, 120usize, 4usize, 89usize, 14usize];
const FN_219_CALLEES: &[usize] = &[0usize, 5usize, 8usize, 27usize, 99usize, 86usize, 4usize, 89usize, 8usize, 118usize, 14usize];
const FN_220_CALLEES: &[usize] = &[0usize, 99usize, 86usize, 89usize];
const FN_221_CALLEES: &[usize] = &[0usize, 1usize, 99usize, 23usize, 89usize];
const FN_222_CALLEES: &[usize] = &[0usize, 3usize, 86usize, 6usize, 1usize, 23usize, 0usize, 4usize, 2usize, 0usize];
const FN_223_CALLEES: &[usize] = &[0usize, 99usize, 2usize, 1usize, 0usize, 23usize, 4usize, 8usize, 10usize, 4usize, 101usize, 121usize, 122usize, 123usize, 0usize];
const FN_224_CALLEES: &[usize] = &[0usize, 99usize, 3usize, 0usize, 1usize, 0usize, 2usize, 23usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 1usize, 4usize, 0usize];
const FN_225_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 23usize, 120usize, 10usize, 89usize, 4usize, 90usize, 86usize, 119usize, 122usize, 124usize, 117usize];
const FN_226_CALLEES: &[usize] = &[0usize, 122usize, 70usize, 121usize, 4usize, 16usize, 99usize, 14usize, 93usize, 89usize, 90usize, 0usize];
const FN_227_CALLEES: &[usize] = &[0usize, 99usize, 4usize, 4usize, 70usize, 23usize, 101usize, 103usize, 7usize, 8usize, 90usize, 4usize];
const FN_228_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 23usize, 4usize, 90usize, 4usize];
const FN_229_CALLEES: &[usize] = &[0usize, 99usize, 121usize, 122usize, 123usize, 2usize, 1usize, 1usize, 5usize, 1usize];
const FN_230_CALLEES: &[usize] = &[0usize, 4usize];
const FN_231_CALLEES: &[usize] = &[0usize, 20usize, 89usize, 125usize, 0usize, 11usize, 2usize, 19usize, 99usize, 23usize, 9usize, 93usize];
const FN_232_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 1usize, 5usize, 89usize, 0usize, 4usize];
const FN_233_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 16usize, 8usize, 23usize, 10usize, 119usize, 4usize, 17usize, 14usize, 89usize, 70usize, 93usize, 10usize, 86usize, 120usize, 4usize, 1usize, 99usize, 5usize, 0usize, 27usize, 5usize, 8usize, 118usize, 16usize];
const FN_234_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_235_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_236_CALLEES: &[usize] = &[0usize, 99usize];
const FN_237_CALLEES: &[usize] = &[0usize, 126usize, 80usize, 90usize, 99usize, 121usize, 122usize];
const FN_238_CALLEES: &[usize] = &[0usize, 99usize, 126usize];
const FN_239_CALLEES: &[usize] = &[0usize, 99usize, 126usize];
const FN_240_CALLEES: &[usize] = &[0usize, 120usize, 4usize, 10usize, 10usize, 23usize, 119usize, 86usize, 99usize, 1usize];
const FN_241_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 23usize, 80usize, 90usize, 4usize];
const FN_242_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 23usize, 120usize, 82usize, 90usize, 10usize, 89usize, 4usize, 10usize, 10usize, 119usize, 70usize, 86usize, 91usize, 99usize, 1usize, 103usize];
const FN_243_CALLEES: &[usize] = &[0usize, 86usize, 70usize];
const FN_244_CALLEES: &[usize] = &[0usize, 99usize, 70usize, 90usize, 82usize, 77usize, 23usize, 1usize, 4usize, 16usize, 14usize, 93usize, 89usize, 1usize, 2usize, 121usize, 122usize, 1usize, 128usize, 10usize, 81usize, 86usize, 89usize, 93usize, 81usize, 79usize, 79usize, 0usize, 101usize, 119usize, 103usize, 4usize];
const FN_245_CALLEES: &[usize] = &[0usize, 99usize];
const FN_246_CALLEES: &[usize] = &[0usize, 99usize];
const FN_247_CALLEES: &[usize] = &[0usize, 99usize, 0usize, 0usize, 16usize];
const FN_248_CALLEES: &[usize] = &[0usize, 83usize, 0usize, 0usize, 16usize];
const FN_249_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_250_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 83usize, 0usize, 2usize];
const FN_251_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_252_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 122usize, 99usize, 121usize, 90usize];
const FN_256_CALLEES: &[usize] = &[0usize, 90usize, 103usize, 86usize, 56usize, 1usize, 0usize, 3usize, 2usize, 1usize, 0usize, 30usize, 90usize, 0usize, 3usize, 7usize, 2usize, 0usize, 4usize, 10usize, 0usize, 16usize];
const FN_257_CALLEES: &[usize] = &[0usize, 3usize, 99usize, 0usize, 79usize, 122usize, 1usize, 83usize, 2usize, 0usize, 71usize, 6usize, 81usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_258_CALLEES: &[usize] = &[0usize, 3usize, 99usize, 0usize, 86usize, 1usize, 89usize, 93usize, 122usize, 0usize, 71usize, 83usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_259_CALLEES: &[usize] = &[0usize, 86usize, 89usize, 93usize, 1usize, 0usize, 3usize, 99usize, 71usize, 0usize, 6usize, 122usize, 0usize, 88usize, 1usize, 4usize, 0usize, 0usize, 0usize, 83usize, 2usize, 81usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 84usize, 23usize, 1usize];
const FN_260_CALLEES: &[usize] = &[0usize, 3usize, 99usize, 0usize, 71usize, 1usize, 0usize, 6usize, 90usize, 86usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 23usize, 0usize];
const FN_261_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 23usize, 119usize, 4usize];
const FN_262_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 23usize, 119usize, 4usize];
const FN_263_CALLEES: &[usize] = &[0usize, 90usize, 1usize, 126usize, 1usize, 4usize, 1usize, 0usize, 6usize, 12usize, 0usize, 89usize, 128usize, 0usize];
const FN_264_CALLEES: &[usize] = &[0usize, 99usize, 103usize, 3usize, 0usize, 28usize, 16usize, 1usize, 0usize, 0usize, 1usize, 23usize, 1usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 4usize, 7usize, 6usize, 89usize, 5usize, 2usize, 16usize, 3usize, 14usize, 93usize, 1usize, 4usize, 86usize, 119usize, 0usize, 128usize, 1usize, 0usize, 0usize, 0usize, 0usize, 101usize, 7usize, 19usize, 90usize, 1usize, 85usize, 0usize, 6usize, 1usize, 71usize, 12usize, 2usize, 80usize, 10usize, 1usize, 83usize, 3usize, 5usize, 0usize, 1usize, 10usize];
const FN_265_CALLEES: &[usize] = &[0usize, 1usize, 99usize, 1usize, 3usize, 5usize, 0usize, 6usize, 4usize, 16usize, 89usize, 14usize, 10usize, 70usize, 0usize, 93usize];
const FN_266_CALLEES: &[usize] = &[0usize, 16usize, 14usize, 86usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 70usize, 89usize, 1usize, 0usize, 4usize, 14usize, 93usize, 8usize, 23usize, 2usize, 4usize, 8usize, 119usize, 7usize, 4usize, 16usize];
const FN_267_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 16usize, 8usize, 23usize, 20usize, 86usize, 18usize, 14usize, 19usize, 93usize];
const FN_268_CALLEES: &[usize] = &[0usize, 86usize, 90usize, 78usize, 4usize, 16usize, 8usize, 23usize, 1usize, 1usize, 16usize, 4usize, 93usize];
const FN_269_CALLEES: &[usize] = &[0usize, 99usize, 23usize, 89usize, 70usize, 90usize, 1usize];
const FN_270_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 23usize, 119usize, 4usize];
const FN_271_CALLEES: &[usize] = &[0usize, 99usize, 4usize, 1usize, 12usize, 0usize, 0usize];
const FN_272_CALLEES: &[usize] = &[0usize, 68usize];
const FN_273_CALLEES: &[usize] = &[89usize];
const FN_287_CALLEES: &[usize] = &[4usize];
const FN_319_CALLEES: &[usize] = &[89usize];
const FN_334_CALLEES: &[usize] = &[89usize];
const FN_335_CALLEES: &[usize] = &[89usize];
const FN_336_CALLEES: &[usize] = &[89usize];
const FN_337_CALLEES: &[usize] = &[89usize];
const FN_340_CALLEES: &[usize] = &[89usize];
const FN_350_CALLEES: &[usize] = &[4usize];
const FN_357_CALLEES: &[usize] = &[89usize];
const FN_360_CALLEES: &[usize] = &[108usize, 109usize];
const FN_366_CALLEES: &[usize] = &[89usize];
const FN_376_CALLEES: &[usize] = &[89usize];
const FN_378_CALLEES: &[usize] = &[4usize];
const FN_384_CALLEES: &[usize] = &[89usize];
const FN_385_CALLEES: &[usize] = &[89usize];
const FN_386_CALLEES: &[usize] = &[89usize];
const FN_387_CALLEES: &[usize] = &[89usize];
const FN_388_CALLEES: &[usize] = &[89usize];
const FN_389_CALLEES: &[usize] = &[99usize, 86usize, 127usize];
const FN_390_CALLEES: &[usize] = &[126usize];
const FN_391_CALLEES: &[usize] = &[89usize];
const FN_393_CALLEES: &[usize] = &[89usize];
const FN_394_CALLEES: &[usize] = &[89usize];
const FN_395_CALLEES: &[usize] = &[0usize, 89usize, 88usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_77db9a92ff7a, step: None, globals: &[], callees: FN_260_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d1dfbfd0ecd5, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25_step), globals: &[], callees: FN_263_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5529f10f2358, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_5529f10f2358_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_6641b1920395, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0_step), globals: &[], callees: FN_265_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_177_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_4bc3dec8d896, step: None, globals: &[], callees: FN_264_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e0834b204aaf, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f0416da1b6ea, step: None, globals: &[], callees: FN_224_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8_step), globals: &[], callees: FN_222_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_65ed39f8da35, step: None, globals: &[], callees: FN_256_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2_step), globals: &[], callees: FN_254_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9_step), globals: &[], callees: FN_253_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797_step), globals: &[], callees: FN_252_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149_step), globals: &[], callees: FN_217_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cfb1f76c67ae, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f248b1fe646a, step: None, globals: &[], callees: FN_242_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_102d2af1469a, step: None, globals: &[], callees: FN_216_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_fd90bfcb4b9a, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419_step), globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_558dddc37a4a, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_cd849161725e, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_cd849161725e_step), globals: &[], callees: FN_244_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c41548ff9f0a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9_step), globals: &[], callees: FN_266_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d71132b8d2ab, step: None, globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2575dab4464c, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001_step), globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_bf20c03f463a, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9552ca735322, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_b6d4ada8fbbe, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1c77fda7c66b, step: None, globals: &[], callees: FN_228_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c_step), globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a_step), globals: &[], callees: FN_250_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_4bde2032203a, step: None, globals: &[], callees: FN_188_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057_step), globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_aed1277777ab, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65771b00fae0, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c06aa065d7fb, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e20e58a9b56e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff_step), globals: FN_112_GLOBALS, callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_376a2c9a1981, step: None, globals: FN_113_GLOBALS, callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5c247a65eb22, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2157b05d0cf5, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a88477485f0e, step: None, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d3479f39fe98, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_35f6dd36a552, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_acba832c74f2, step: None, globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a_step), globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_364b1dbaee10, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_544a7d6baff6, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_017a9975513b, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635_step), globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697_step), globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869_step), globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81_step), globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8b65e7f8efcf, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_05d695297584, step: None, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e43f43288c7a, step: None, globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0cc895eb398f, step: None, globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cc9f3ba29873, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445_step), globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_81aaf577d58e, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5433d13c4846, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_6816ad7743d7, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_110ac9dd893f, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_1f000cdf9108, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6f918b3a80a2, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2cdce2d07fd3, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3b12fc430d05, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e14bccc43fda, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2bb9498651a4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_09fe1e6a6bcf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0f1d4d9c6614, step: None, globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_01e089db3564, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4ee73c7c3de5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a0ddc7cfae8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cbd30f314254, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1d94e8ff43de, step: None, globals: &[], callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_391_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_875f59036c9b, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2769c1b37d92, step: None, globals: &[], callees: FN_270_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_d496764a35f5, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_097fdb4aa362, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535_step), globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec_step), globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e33a42c42d92, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_4ac91d9c5a03, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_28b83e2c20f4, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_388_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e696b6c06c6f, step: None, globals: &[], callees: FN_193_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_14c9154da46c, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_394_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a78a7a894ab1, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a_step), globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2dfdce0dec87, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_08da0b621310, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4fb2f5731acb, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2df7788a6161, step: None, globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_874dd732753d, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_538c9d59abd0, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8a66666b8c44, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_544186fccd95, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_992fae33d9ea, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_483a6e4d9e24, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee7e74da04d2, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cf3c25165537, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_83b08e2eee60, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_6fd671a6ac2c, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2f2daf28f1f3, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_48759f4dffc7, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5b7e50fb8b59, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9bf89b6bf414, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3dea3a5e3b79, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5d068ec32d21, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b2cc7dbce0a7, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_03890dcff509, step: None, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff_step), globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3794284d0240, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e96ea9dc193f, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_384_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4a23e0a4e879, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f3b2432207b6, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_628a91205acb, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368_step), globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65d9fe9a59f8, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6b4a44e24877, step: None, globals: FN_56_GLOBALS, callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69644f3d49cb, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6ba7aca443fe, step: None, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0beae9795c32, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ccbf178e4e30, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d511783b9e7e, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_04249f4a045a, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_eebab286deb8, step: None, globals: &[], callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb00f38725f0, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_320175889d27, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3a1d7e4c52ec, step: None, globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_dd8cba544858, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e818defb9d7c, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_99ed01acf87b, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b00d8845b39a, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43be9eb84c8c, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23_step), globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b_step), globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_670a7cc0317f, step: None, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3ac861ef9474, step: None, globals: &[], callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf84e007e359, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6a2528be13, step: None, globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f_step), globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699_step), globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317_step), globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f0c4f145627, step: None, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1fa6376f396a, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c_step), globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e_step), globals: FN_144_GLOBALS, callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_145_GLOBALS, callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cbcfba845ae5, step: None, globals: FN_156_GLOBALS, callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84_step), globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_137a76fa0ea3, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_935263223d9f, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_744d74fe2b32, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3a0a15a3913f, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_384c1748e79f, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_90e10156fd55, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_17defaf40a1d, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_04acf9e6771d, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_05a03e4d82db, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_55c2957ccbd2, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4c073ba0967, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27_step), globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_35556499b013, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d6afb4ea3629, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c2585e44e9b1, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8b0f21141b6f, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_176f5cca0f71, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b0d149022f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1bd693fbca57, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2e094e29f669, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f89cc13f486e, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b5f67b4d34f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_650d2dcfa171, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0109d1e70e2e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0f5ba994fe97, step: None, globals: &[], callees: FN_232_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ea0e2f37f9be, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_db654497aa66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3273f57b5dbb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_39d533c81bb8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_30250a46708a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_16cfe89e68ec, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_88306156d19e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_911072cb2118, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_73858123711b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_393_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7f921a2e0bae, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471_step), globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c7facfd4f1b, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f79c1b16319d, step: None, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a_step), globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f8ad94c0c56e, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a2cbc6a6adf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7b290094a1d0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a63145a4e81, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_387_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6ded545170db, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f_step), globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22_step), globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_395_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_83092::ChunkFns::f_05019eae51f1, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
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
    (2229905u128, [0x3e, 0x9c, 0x67, 0x6c, 0xb6, 0x6a, 0x22, 0x95, 0xc3, 0x6d, 0xe0, 0xb0, 0x3d, 0xa2, 0xf3, 0x1a, 0xc8, 0x97, 0xcf, 0x10, 0x75, 0xf7, 0x3b, 0x65, 0x01, 0xfe, 0xf7, 0xcf, 0xe9, 0x88, 0xfd, 0xe3]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_84192/f1681@l8589984220",
    accounting_version: 2u32,
    wasm_sha256: [0x16, 0x46, 0x14, 0x81, 0xaa, 0x5d, 0x4b, 0x7c, 0x54, 0x28, 0xd9, 0xf6, 0x77, 0xa7, 0xae, 0x55, 0x17, 0x47, 0x81, 0x89, 0x04, 0x54, 0x16, 0x75, 0xdb, 0xbe, 0xf4, 0xdc, 0x82, 0x3f, 0xb4, 0xf9],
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
    let g21: i32 = 256i32;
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
    vm.heap_ptr = g21;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20];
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
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 3usize, host);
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

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize];
const FN_0_CALLEES: &[usize] = &[93usize];
const FN_1_CALLEES: &[usize] = &[0usize, 93usize];
const FN_2_CALLEES: &[usize] = &[0usize, 93usize];
const FN_3_CALLEES: &[usize] = &[0usize, 1usize, 93usize];
const FN_4_CALLEES: &[usize] = &[0usize, 2usize, 93usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 4usize, 93usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 93usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 93usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 0usize, 93usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 12usize, 93usize];
const FN_10_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 93usize];
const FN_11_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 110usize, 3usize, 93usize];
const FN_12_CALLEES: &[usize] = &[0usize, 111usize];
const FN_13_CALLEES: &[usize] = &[0usize, 111usize];
const FN_14_CALLEES: &[usize] = &[0usize, 7usize, 8usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize, 94usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize, 94usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize, 8usize, 93usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize, 8usize, 93usize];
const FN_20_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 3usize, 4usize, 1usize, 5usize, 93usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 6usize, 0usize, 93usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 7usize, 1usize, 5usize, 0usize, 9usize];
const FN_25_GLOBALS: &[usize] = &[9usize];
const FN_25_CALLEES: &[usize] = &[0usize, 111usize];
const FN_26_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 93usize];
const FN_27_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 93usize];
const FN_28_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 93usize];
const FN_29_CALLEES: &[usize] = &[0usize, 2usize, 93usize];
const FN_30_CALLEES: &[usize] = &[0usize, 5usize, 93usize];
const FN_31_CALLEES: &[usize] = &[0usize, 7usize, 93usize];
const FN_32_CALLEES: &[usize] = &[0usize, 2usize, 93usize];
const FN_33_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 1usize, 114usize, 0usize, 5usize, 93usize];
const FN_34_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 0usize, 114usize, 1usize, 5usize, 93usize];
const FN_35_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 115usize, 93usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 115usize, 93usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 19usize, 114usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 20usize, 114usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 7usize, 13usize, 117usize];
const FN_40_CALLEES: &[usize] = &[0usize, 7usize, 14usize, 117usize];
const FN_41_CALLEES: &[usize] = &[0usize, 15usize, 117usize];
const FN_42_CALLEES: &[usize] = &[0usize, 113usize, 0usize, 2usize, 114usize];
const FN_43_CALLEES: &[usize] = &[0usize, 113usize, 1usize, 5usize, 93usize, 114usize];
const FN_44_GLOBALS: &[usize] = &[9usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 111usize, 93usize, 2usize, 4usize, 8usize, 9usize, 110usize, 95usize, 2usize, 7usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 118usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 93usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 93usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize, 94usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize, 94usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize, 94usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize, 94usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize, 94usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize, 94usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize, 94usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize, 94usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize, 94usize];
const FN_56_CALLEES: &[usize] = &[0usize, 93usize];
const FN_57_CALLEES: &[usize] = &[0usize, 93usize];
const FN_58_CALLEES: &[usize] = &[0usize, 0usize];
const FN_59_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize, 94usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 93usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 93usize];
const FN_62_CALLEES: &[usize] = &[0usize, 1usize, 93usize];
const FN_63_CALLEES: &[usize] = &[0usize, 15usize];
const FN_64_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_65_GLOBALS: &[usize] = &[12usize];
const FN_65_CALLEES: &[usize] = &[0usize, 19usize, 10usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_67_GLOBALS: &[usize] = &[12usize];
const FN_67_CALLEES: &[usize] = &[0usize, 21usize, 10usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 13usize, 9usize, 114usize, 119usize, 117usize, 120usize, 1usize, 4usize];
const FN_69_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 13usize, 121usize, 0usize, 122usize, 113usize, 114usize, 2usize, 117usize, 13usize, 9usize, 119usize, 120usize, 20usize, 96usize, 123usize];
const FN_70_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 0usize, 97usize];
const FN_71_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 0usize, 97usize];
const FN_72_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 93usize, 22usize, 124usize, 2usize, 4usize, 125usize, 126usize, 127usize, 128usize, 98usize, 1usize, 10usize, 0usize, 8usize, 19usize, 17usize, 112usize, 121usize, 117usize, 2usize, 12usize, 1usize, 5usize];
const FN_73_CALLEES: &[usize] = &[0usize, 4usize, 0usize, 16usize, 8usize, 0usize, 94usize, 93usize, 14usize, 97usize];
const FN_74_CALLEES: &[usize] = &[0usize, 20usize, 112usize, 15usize, 93usize];
const FN_75_CALLEES: &[usize] = &[0usize, 26usize, 15usize, 93usize];
const FN_76_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 15usize, 14usize, 8usize, 22usize, 98usize, 17usize, 20usize, 112usize, 4usize, 21usize, 97usize];
const FN_77_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 15usize, 14usize, 20usize, 112usize, 97usize];
const FN_78_GLOBALS: &[usize] = &[9usize];
const FN_78_CALLEES: &[usize] = &[0usize, 111usize, 15usize, 16usize, 93usize, 16usize, 14usize, 17usize, 2usize, 10usize, 117usize, 15usize, 20usize, 5usize, 10usize, 10usize, 23usize, 97usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 8usize, 3usize, 16usize, 15usize, 14usize, 2usize, 16usize, 5usize, 22usize, 128usize, 98usize, 117usize, 126usize, 123usize, 122usize, 10usize, 4usize, 97usize];
const FN_82_CALLEES: &[usize] = &[0usize, 20usize, 112usize];
const FN_83_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 20usize, 112usize, 4usize, 8usize];
const FN_84_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 29usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 93usize, 24usize, 20usize, 112usize, 4usize];
const FN_86_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 20usize, 129usize, 93usize, 9usize, 4usize, 8usize, 112usize, 97usize, 7usize, 10usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 2usize, 93usize, 24usize, 20usize, 129usize, 16usize, 8usize, 112usize, 97usize, 9usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 93usize, 24usize, 20usize, 129usize, 21usize, 94usize, 22usize, 112usize, 9usize, 8usize, 5usize, 4usize, 97usize, 113usize, 130usize, 114usize, 96usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[9usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 94usize, 93usize, 19usize, 2usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 20usize, 129usize, 93usize, 4usize, 5usize, 94usize, 30usize, 7usize, 9usize, 8usize, 112usize, 5usize, 4usize, 97usize, 10usize, 113usize, 130usize, 114usize, 96usize, 123usize, 128usize, 122usize, 13usize, 126usize];
const FN_91_CALLEES: &[usize] = &[0usize, 93usize];
const FN_92_CALLEES: &[usize] = &[0usize, 93usize];
const FN_93_CALLEES: &[usize] = &[0usize, 0usize];
const FN_94_CALLEES: &[usize] = &[0usize, 3usize, 11usize];
const FN_95_CALLEES: &[usize] = &[0usize, 4usize, 11usize, 93usize];
const FN_96_CALLEES: &[usize] = &[0usize, 6usize, 3usize];
const FN_97_CALLEES: &[usize] = &[0usize, 93usize];
const FN_98_CALLEES: &[usize] = &[0usize, 1usize, 93usize];
const FN_99_CALLEES: &[usize] = &[0usize, 2usize, 93usize];
const FN_100_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 31usize, 93usize];
const FN_101_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_101_CALLEES: &[usize] = &[0usize, 33usize, 93usize, 32usize];
const FN_102_GLOBALS: &[usize] = &[1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 3usize, 11usize, 4usize, 93usize];
const FN_103_GLOBALS: &[usize] = &[1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 39usize, 94usize, 93usize, 6usize, 12usize, 18usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 4usize, 93usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 93usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 93usize];
const FN_107_CALLEES: &[usize] = &[0usize, 131usize];
const FN_108_CALLEES: &[usize] = &[0usize, 131usize];
const FN_109_CALLEES: &[usize] = &[0usize, 3usize, 13usize, 11usize, 8usize];
const FN_110_CALLEES: &[usize] = &[0usize, 42usize, 94usize];
const FN_111_CALLEES: &[usize] = &[0usize, 42usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize, 94usize];
const FN_113_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_114_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_116_GLOBALS: &[usize] = &[13usize];
const FN_116_CALLEES: &[usize] = &[0usize, 47usize];
const FN_117_GLOBALS: &[usize] = &[9usize];
const FN_117_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_118_GLOBALS: &[usize] = &[16usize, 13usize, 1usize];
const FN_118_CALLEES: &[usize] = &[0usize, 131usize, 93usize, 44usize];
const FN_119_CALLEES: &[usize] = &[0usize, 46usize, 3usize, 11usize, 12usize, 6usize];
const FN_120_CALLEES: &[usize] = &[0usize, 47usize, 3usize, 11usize, 12usize, 6usize];
const FN_121_GLOBALS: &[usize] = &[13usize];
const FN_121_CALLEES: &[usize] = &[0usize, 131usize, 45usize, 11usize, 94usize, 8usize, 33usize, 132usize, 0usize, 3usize];
const FN_122_GLOBALS: &[usize] = &[13usize, 16usize, 15usize];
const FN_122_CALLEES: &[usize] = &[0usize, 131usize, 94usize];
const FN_123_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_123_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 93usize];
const FN_124_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 93usize];
const FN_125_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 93usize];
const FN_126_GLOBALS: &[usize] = &[13usize, 2usize, 16usize, 15usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 131usize, 93usize, 45usize, 26usize, 31usize, 33usize, 132usize, 44usize];
const FN_127_GLOBALS: &[usize] = &[13usize, 2usize, 16usize, 15usize];
const FN_127_CALLEES: &[usize] = &[0usize, 131usize, 93usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_128_CALLEES: &[usize] = &[0usize, 57usize, 94usize, 33usize, 93usize, 46usize, 47usize];
const FN_129_CALLEES: &[usize] = &[0usize, 2usize, 93usize];
const FN_130_CALLEES: &[usize] = &[0usize, 5usize, 93usize];
const FN_131_CALLEES: &[usize] = &[0usize, 7usize, 93usize];
const FN_132_CALLEES: &[usize] = &[0usize, 2usize, 93usize];
const FN_133_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_133_CALLEES: &[usize] = &[0usize, 115usize, 93usize, 32usize, 19usize, 31usize];
const FN_134_GLOBALS: &[usize] = &[13usize, 1usize];
const FN_134_CALLEES: &[usize] = &[0usize, 115usize, 93usize, 112usize, 3usize, 113usize, 0usize, 114usize, 1usize, 5usize, 2usize, 4usize];
const FN_135_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_136_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_138_GLOBALS: &[usize] = &[16usize];
const FN_138_CALLEES: &[usize] = &[0usize, 131usize];
const FN_139_CALLEES: &[usize] = &[0usize, 46usize, 94usize];
const FN_140_CALLEES: &[usize] = &[0usize, 53usize, 94usize];
const FN_141_CALLEES: &[usize] = &[0usize, 54usize, 94usize];
const FN_142_CALLEES: &[usize] = &[0usize, 55usize, 94usize];
const FN_143_CALLEES: &[usize] = &[0usize, 56usize, 94usize];
const FN_144_CALLEES: &[usize] = &[0usize, 52usize, 94usize, 57usize];
const FN_145_CALLEES: &[usize] = &[0usize, 57usize, 94usize];
const FN_146_CALLEES: &[usize] = &[0usize, 58usize, 94usize];
const FN_147_CALLEES: &[usize] = &[0usize, 62usize, 94usize];
const FN_148_CALLEES: &[usize] = &[0usize, 63usize, 94usize];
const FN_149_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 10usize, 25usize, 112usize, 4usize, 0usize];
const FN_150_GLOBALS: &[usize] = &[18usize];
const FN_150_CALLEES: &[usize] = &[0usize, 53usize, 4usize, 4usize, 93usize];
const FN_151_CALLEES: &[usize] = &[0usize, 4usize, 4usize];
const FN_152_GLOBALS: &[usize] = &[18usize];
const FN_152_CALLEES: &[usize] = &[0usize, 4usize, 2usize, 10usize, 0usize, 112usize, 93usize];
const FN_153_GLOBALS: &[usize] = &[18usize];
const FN_153_CALLEES: &[usize] = &[0usize, 112usize, 93usize];
const FN_154_CALLEES: &[usize] = &[0usize, 98usize, 55usize];
const FN_155_CALLEES: &[usize] = &[0usize, 2usize, 10usize, 0usize, 93usize, 73usize];
const FN_156_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_157_CALLEES: &[usize] = &[0usize, 11usize, 4usize, 1usize, 5usize, 73usize, 1usize];
const FN_158_CALLEES: &[usize] = &[0usize, 6usize, 6usize];
const FN_159_GLOBALS: &[usize] = &[9usize];
const FN_159_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 93usize, 25usize, 1usize, 1usize, 5usize, 0usize];
const FN_160_GLOBALS: &[usize] = &[9usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 93usize, 60usize];
const FN_161_GLOBALS: &[usize] = &[13usize, 1usize, 16usize];
const FN_161_CALLEES: &[usize] = &[0usize, 60usize, 94usize, 93usize, 0usize, 111usize, 37usize, 46usize];
const FN_162_GLOBALS: &[usize] = &[1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 61usize, 94usize, 93usize, 2usize];
const FN_163_GLOBALS: &[usize] = &[1usize];
const FN_163_CALLEES: &[usize] = &[0usize, 61usize, 94usize, 93usize, 3usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 94usize, 93usize, 4usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 62usize, 94usize, 93usize, 39usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 62usize, 94usize, 93usize, 40usize];
const FN_167_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 4usize, 17usize, 2usize, 5usize, 8usize, 23usize, 1usize, 1usize, 2usize, 10usize, 1usize, 0usize, 7usize, 15usize, 97usize, 73usize];
const FN_168_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 10usize, 10usize, 25usize, 113usize, 130usize];
const FN_169_CALLEES: &[usize] = &[0usize, 132usize, 75usize, 99usize];
const FN_170_CALLEES: &[usize] = &[0usize, 133usize];
const FN_171_CALLEES: &[usize] = &[0usize, 133usize];
const FN_172_CALLEES: &[usize] = &[0usize, 76usize, 136usize];
const FN_173_CALLEES: &[usize] = &[0usize, 76usize, 137usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize, 138usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize, 110usize];
const FN_176_GLOBALS: &[usize] = &[18usize];
const FN_176_CALLEES: &[usize] = &[0usize, 54usize, 94usize, 93usize];
const FN_177_CALLEES: &[usize] = &[0usize, 93usize];
const FN_178_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 4usize, 17usize, 8usize, 25usize, 1usize, 2usize, 10usize, 15usize, 0usize, 7usize, 97usize];
const FN_179_CALLEES: &[usize] = &[0usize, 4usize, 17usize, 8usize, 25usize, 1usize, 4usize, 9usize, 10usize, 10usize, 15usize, 97usize, 53usize];
const FN_180_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 93usize, 4usize, 26usize, 8usize, 25usize, 1usize, 23usize, 3usize, 2usize, 10usize, 1usize, 0usize, 97usize, 53usize];
const FN_181_GLOBALS: &[usize] = &[18usize];
const FN_181_CALLEES: &[usize] = &[0usize, 134usize, 83usize, 73usize, 75usize, 139usize, 138usize, 84usize];
const FN_182_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_183_CALLEES: &[usize] = &[0usize, 132usize, 85usize, 73usize];
const FN_184_CALLEES: &[usize] = &[0usize, 4usize, 23usize, 129usize, 10usize, 10usize, 25usize, 130usize, 113usize];
const FN_185_CALLEES: &[usize] = &[0usize, 75usize, 136usize, 93usize, 139usize, 4usize, 4usize, 25usize, 1usize, 26usize, 10usize, 10usize, 1usize, 5usize, 8usize, 10usize, 1usize, 9usize, 97usize, 53usize, 4usize, 100usize, 114usize, 3usize, 0usize, 2usize, 140usize, 116usize, 5usize, 23usize, 141usize, 142usize, 89usize, 8usize, 9usize];
const FN_186_GLOBALS: &[usize] = &[18usize, 2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 54usize, 93usize, 90usize, 132usize, 73usize];
const FN_187_GLOBALS: &[usize] = &[18usize, 2usize];
const FN_187_CALLEES: &[usize] = &[0usize, 54usize, 93usize, 90usize, 73usize];
const FN_188_CALLEES: &[usize] = &[0usize, 92usize, 94usize, 69usize, 86usize, 93usize];
const FN_189_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize];
const FN_191_CALLEES: &[usize] = &[0usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize, 54usize, 94usize];
const FN_195_CALLEES: &[usize] = &[0usize, 91usize, 94usize];
const FN_196_CALLEES: &[usize] = &[0usize, 92usize, 94usize];
const FN_197_CALLEES: &[usize] = &[0usize, 92usize, 94usize];
const FN_198_CALLEES: &[usize] = &[0usize, 93usize, 94usize];
const FN_199_CALLEES: &[usize] = &[0usize, 25usize, 94usize, 90usize, 24usize];
const FN_200_CALLEES: &[usize] = &[0usize, 2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 2usize];
const FN_202_CALLEES: &[usize] = &[0usize, 0usize, 93usize];
const FN_203_CALLEES: &[usize] = &[0usize, 1usize, 93usize];
const FN_204_CALLEES: &[usize] = &[0usize, 93usize];
const FN_205_CALLEES: &[usize] = &[0usize, 93usize];
const FN_206_CALLEES: &[usize] = &[0usize, 93usize];
const FN_207_CALLEES: &[usize] = &[0usize, 0usize, 93usize, 1usize, 0usize];
const FN_208_CALLEES: &[usize] = &[0usize, 93usize, 1usize];
const FN_209_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_210_CALLEES: &[usize] = &[0usize, 16usize, 14usize];
const FN_211_CALLEES: &[usize] = &[0usize, 1usize];
const FN_212_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_213_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_214_CALLEES: &[usize] = &[0usize, 27usize, 16usize];
const FN_215_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_216_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_218_CALLEES: &[usize] = &[0usize, 4usize, 93usize, 9usize, 10usize, 9usize, 11usize, 143usize, 13usize, 8usize, 5usize, 10usize, 27usize, 97usize];
const FN_219_CALLEES: &[usize] = &[0usize, 5usize, 4usize, 0usize, 93usize, 8usize, 144usize];
const FN_220_CALLEES: &[usize] = &[0usize, 9usize, 4usize, 8usize, 10usize, 13usize, 24usize, 2usize, 11usize, 0usize, 4usize, 97usize];
const FN_221_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 4usize, 8usize, 10usize, 15usize, 24usize, 39usize, 16usize, 4usize];
const FN_222_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 129usize, 4usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 112usize, 4usize, 93usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 112usize, 0usize, 93usize, 4usize, 2usize, 94usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 94usize, 4usize, 4usize, 93usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 112usize, 9usize, 0usize, 93usize, 2usize, 94usize];
const FN_227_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 94usize, 129usize, 30usize, 7usize, 93usize];
const FN_228_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 24usize, 22usize, 129usize, 4usize, 1usize, 8usize, 20usize, 112usize, 16usize, 94usize, 4usize, 4usize, 14usize, 5usize, 97usize, 93usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 21usize, 20usize, 112usize, 115usize, 119usize];
const FN_230_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 112usize, 4usize, 10usize, 10usize, 14usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 4usize, 21usize, 22usize, 112usize, 72usize, 93usize, 20usize, 0usize, 1usize, 8usize, 11usize, 2usize, 16usize, 94usize, 14usize, 97usize, 10usize];
const FN_232_CALLEES: &[usize] = &[0usize, 93usize, 145usize];
const FN_233_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize];
const FN_234_CALLEES: &[usize] = &[0usize, 115usize, 119usize, 112usize];
const FN_235_CALLEES: &[usize] = &[0usize, 112usize];
const FN_236_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 4usize, 112usize, 93usize, 1usize, 5usize, 94usize, 142usize, 0usize, 1usize, 0usize, 6usize, 4usize, 14usize, 4usize, 9usize, 76usize, 14usize, 16usize, 14usize, 97usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 10usize, 8usize, 16usize, 2usize, 77usize, 78usize, 79usize, 5usize, 129usize, 72usize];
const FN_237_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 16usize, 94usize, 1usize, 4usize, 8usize, 24usize, 20usize, 112usize, 4usize, 93usize, 14usize, 9usize, 129usize, 15usize, 97usize, 2usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 4usize, 112usize, 5usize, 94usize, 6usize, 14usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 9usize, 8usize, 4usize, 115usize, 119usize];
const FN_239_CALLEES: &[usize] = &[0usize, 0usize, 10usize, 1usize, 4usize, 9usize, 24usize, 20usize, 112usize, 4usize, 10usize];
const FN_240_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 93usize, 24usize, 20usize, 112usize, 4usize, 12usize, 75usize, 0usize, 16usize, 94usize, 8usize, 10usize, 9usize, 14usize, 97usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 94usize, 1usize, 4usize, 9usize, 24usize, 20usize, 112usize, 4usize, 7usize, 8usize, 9usize, 14usize, 93usize, 14usize, 97usize, 3usize, 2usize, 8usize, 21usize];
const FN_242_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 94usize, 1usize, 4usize, 9usize, 24usize, 20usize, 112usize, 4usize, 7usize, 8usize, 14usize, 9usize, 93usize, 14usize, 5usize, 4usize, 97usize, 72usize, 8usize, 15usize, 16usize];
const FN_243_CALLEES: &[usize] = &[0usize, 125usize, 93usize];
const FN_244_CALLEES: &[usize] = &[0usize, 146usize, 4usize, 4usize];
const FN_245_CALLEES: &[usize] = &[0usize, 80usize, 145usize, 104usize, 5usize, 8usize, 28usize, 146usize, 4usize, 93usize, 14usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_247_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 146usize, 4usize, 93usize, 14usize];
const FN_248_CALLEES: &[usize] = &[0usize, 5usize, 8usize, 28usize, 125usize, 112usize, 4usize, 93usize, 8usize, 144usize, 14usize];
const FN_249_CALLEES: &[usize] = &[0usize, 125usize, 112usize, 93usize];
const FN_250_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 24usize, 93usize];
const FN_251_CALLEES: &[usize] = &[0usize, 3usize, 112usize, 6usize, 1usize, 24usize, 0usize, 4usize, 2usize, 0usize];
const FN_252_CALLEES: &[usize] = &[0usize, 125usize, 2usize, 1usize, 0usize, 24usize, 4usize, 8usize, 10usize, 4usize, 127usize, 147usize, 148usize, 149usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 125usize, 3usize, 0usize, 1usize, 0usize, 2usize, 24usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 1usize, 4usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 146usize, 10usize, 93usize, 4usize, 94usize, 112usize, 145usize, 148usize, 150usize, 143usize];
const FN_255_CALLEES: &[usize] = &[0usize, 148usize, 73usize, 147usize, 4usize, 16usize, 125usize, 14usize, 97usize, 93usize, 94usize, 0usize];
const FN_256_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 4usize, 73usize, 24usize, 127usize, 129usize, 7usize, 8usize, 94usize, 4usize];
const FN_257_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 4usize, 94usize, 4usize];
const FN_258_CALLEES: &[usize] = &[0usize, 125usize, 147usize, 148usize, 149usize, 2usize, 1usize, 1usize, 5usize, 1usize];
const FN_259_CALLEES: &[usize] = &[0usize, 4usize];
const FN_260_CALLEES: &[usize] = &[0usize, 20usize, 93usize, 151usize, 0usize, 11usize, 2usize, 19usize, 125usize, 24usize, 9usize, 97usize];
const FN_261_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 1usize, 5usize, 93usize, 0usize, 4usize];
const FN_262_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 16usize, 8usize, 24usize, 10usize, 145usize, 4usize, 17usize, 14usize, 93usize, 73usize, 97usize, 10usize, 112usize, 146usize, 4usize, 1usize, 125usize, 5usize, 0usize, 6usize, 28usize, 5usize, 8usize, 144usize, 129usize, 91usize, 1usize, 29usize, 94usize, 30usize, 2usize, 16usize];
const FN_263_CALLEES: &[usize] = &[0usize, 147usize, 148usize];
const FN_264_CALLEES: &[usize] = &[0usize, 147usize, 148usize];
const FN_265_CALLEES: &[usize] = &[0usize, 125usize];
const FN_266_CALLEES: &[usize] = &[0usize, 152usize, 83usize, 94usize, 125usize, 147usize, 148usize];
const FN_267_CALLEES: &[usize] = &[0usize, 125usize, 152usize];
const FN_268_CALLEES: &[usize] = &[0usize, 125usize, 152usize];
const FN_269_CALLEES: &[usize] = &[0usize, 146usize, 4usize, 10usize, 10usize, 24usize, 145usize, 112usize, 125usize, 1usize];
const FN_270_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 106usize, 94usize, 4usize];
const FN_271_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 146usize, 4usize, 108usize, 94usize, 10usize, 93usize, 4usize, 10usize, 10usize, 145usize, 73usize, 112usize, 117usize, 125usize, 1usize, 129usize];
const FN_272_CALLEES: &[usize] = &[0usize, 112usize, 73usize];
const FN_273_CALLEES: &[usize] = &[0usize, 125usize, 73usize, 116usize, 85usize, 103usize, 24usize, 1usize, 4usize, 16usize, 14usize, 97usize, 93usize, 1usize, 2usize, 147usize, 148usize, 1usize, 154usize, 10usize, 107usize, 112usize, 115usize, 119usize, 84usize, 82usize, 105usize, 0usize, 127usize, 145usize, 129usize, 4usize];
const FN_274_CALLEES: &[usize] = &[0usize, 125usize];
const FN_275_CALLEES: &[usize] = &[0usize, 125usize];
const FN_276_CALLEES: &[usize] = &[0usize, 125usize, 0usize, 0usize, 16usize];
const FN_277_CALLEES: &[usize] = &[0usize, 86usize, 0usize, 0usize, 16usize];
const FN_278_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 86usize, 0usize, 2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_283_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_284_CALLEES: &[usize] = &[0usize, 148usize, 125usize, 147usize, 94usize];
const FN_285_CALLEES: &[usize] = &[0usize, 116usize, 129usize, 112usize, 74usize, 1usize, 0usize, 3usize, 2usize, 1usize, 0usize, 30usize, 94usize, 0usize, 3usize, 7usize, 2usize, 0usize, 4usize, 10usize, 0usize, 16usize];
const FN_286_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 105usize, 148usize, 1usize, 86usize, 2usize, 0usize, 74usize, 6usize, 84usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 112usize, 1usize, 115usize, 119usize, 148usize, 0usize, 74usize, 86usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_288_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize, 1usize, 0usize, 3usize, 125usize, 74usize, 0usize, 6usize, 148usize, 0usize, 114usize, 1usize, 4usize, 0usize, 0usize, 0usize, 86usize, 2usize, 84usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 87usize, 24usize, 1usize];
const FN_289_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 74usize, 1usize, 0usize, 6usize, 94usize, 112usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 24usize, 0usize];
const FN_290_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_291_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_292_CALLEES: &[usize] = &[0usize, 94usize, 1usize, 152usize, 1usize, 4usize, 1usize, 0usize, 6usize, 12usize, 0usize, 93usize, 154usize, 0usize];
const FN_293_CALLEES: &[usize] = &[0usize, 125usize, 129usize, 3usize, 0usize, 28usize, 16usize, 1usize, 0usize, 0usize, 1usize, 24usize, 1usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 4usize, 7usize, 6usize, 93usize, 5usize, 2usize, 16usize, 3usize, 14usize, 97usize, 1usize, 0usize, 4usize, 112usize, 145usize, 0usize, 154usize, 1usize, 0usize, 0usize, 0usize, 0usize, 127usize, 7usize, 19usize, 94usize, 1usize, 88usize, 0usize, 6usize, 1usize, 74usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 5usize, 0usize, 1usize, 10usize];
const FN_294_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 1usize, 3usize, 5usize, 0usize, 6usize, 4usize, 16usize, 93usize, 14usize, 10usize, 73usize, 0usize, 97usize];
const FN_295_CALLEES: &[usize] = &[0usize, 16usize, 14usize, 112usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 73usize, 93usize, 1usize, 0usize, 4usize, 14usize, 97usize, 8usize, 24usize, 2usize, 4usize, 8usize, 145usize, 7usize, 4usize, 16usize];
const FN_296_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 16usize, 8usize, 24usize, 20usize, 112usize, 18usize, 14usize, 19usize, 97usize];
const FN_297_CALLEES: &[usize] = &[0usize, 89usize, 94usize, 81usize, 4usize, 16usize, 8usize, 24usize, 1usize, 1usize, 16usize, 4usize, 97usize];
const FN_298_CALLEES: &[usize] = &[0usize, 125usize, 24usize, 93usize, 73usize, 94usize, 1usize];
const FN_299_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_300_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 1usize, 12usize, 0usize, 0usize];
const FN_301_CALLEES: &[usize] = &[0usize, 16usize, 10usize, 1usize, 4usize, 9usize, 24usize, 20usize, 112usize, 4usize, 9usize, 4usize, 94usize, 6usize, 5usize, 4usize, 10usize, 10usize, 0usize, 93usize, 0usize, 14usize, 1usize, 97usize];
const FN_302_CALLEES: &[usize] = &[0usize, 125usize, 1usize, 24usize, 93usize, 145usize, 73usize, 4usize, 16usize, 14usize, 97usize];
const FN_303_CALLEES: &[usize] = &[0usize, 93usize, 4usize, 8usize, 10usize, 4usize, 22usize, 147usize, 148usize, 143usize, 127usize];
const FN_304_CALLEES: &[usize] = &[0usize, 71usize];
const FN_305_CALLEES: &[usize] = &[93usize];
const FN_319_CALLEES: &[usize] = &[4usize];
const FN_351_CALLEES: &[usize] = &[93usize];
const FN_366_CALLEES: &[usize] = &[93usize];
const FN_367_CALLEES: &[usize] = &[93usize];
const FN_368_CALLEES: &[usize] = &[93usize];
const FN_369_CALLEES: &[usize] = &[93usize];
const FN_372_CALLEES: &[usize] = &[93usize];
const FN_382_CALLEES: &[usize] = &[4usize];
const FN_389_CALLEES: &[usize] = &[93usize];
const FN_392_CALLEES: &[usize] = &[134usize, 135usize];
const FN_398_CALLEES: &[usize] = &[93usize];
const FN_408_CALLEES: &[usize] = &[93usize];
const FN_410_CALLEES: &[usize] = &[4usize];
const FN_416_CALLEES: &[usize] = &[93usize];
const FN_417_CALLEES: &[usize] = &[93usize];
const FN_418_CALLEES: &[usize] = &[93usize];
const FN_419_CALLEES: &[usize] = &[93usize];
const FN_420_CALLEES: &[usize] = &[93usize];
const FN_424_CALLEES: &[usize] = &[125usize, 112usize, 153usize];
const FN_425_CALLEES: &[usize] = &[152usize];
const FN_426_CALLEES: &[usize] = &[93usize];
const FN_428_CALLEES: &[usize] = &[93usize];
const FN_429_CALLEES: &[usize] = &[93usize];
const FN_430_CALLEES: &[usize] = &[0usize, 93usize, 92usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_77db9a92ff7a, step: None, globals: &[], callees: FN_289_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d1dfbfd0ecd5, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25_step), globals: &[], callees: FN_292_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5529f10f2358, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_5529f10f2358_step), globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_6641b1920395, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0_step), globals: &[], callees: FN_294_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_206_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_3f11a748481b, step: None, globals: &[], callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e0834b204aaf, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f0416da1b6ea, step: None, globals: &[], callees: FN_253_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8_step), globals: &[], callees: FN_251_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_65ed39f8da35, step: None, globals: &[], callees: FN_285_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2_step), globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9_step), globals: &[], callees: FN_282_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797_step), globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149_step), globals: &[], callees: FN_246_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cfb1f76c67ae, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_b27bc469d0b4, step: None, globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_102d2af1469a, step: None, globals: &[], callees: FN_245_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_fd90bfcb4b9a, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419_step), globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_558dddc37a4a, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_cd849161725e, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_cd849161725e_step), globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c41548ff9f0a, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9_step), globals: &[], callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d71132b8d2ab, step: None, globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2575dab4464c, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001_step), globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_bf20c03f463a, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9552ca735322, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_b6d4ada8fbbe, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1c77fda7c66b, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3_step), globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c_step), globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a_step), globals: &[], callees: FN_279_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_4bde2032203a, step: None, globals: &[], callees: FN_217_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057_step), globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_aed1277777ab, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65771b00fae0, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c06aa065d7fb, step: None, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e20e58a9b56e, step: None, globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff_step), globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_376a2c9a1981, step: None, globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5c247a65eb22, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2157b05d0cf5, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a88477485f0e, step: None, globals: &[], callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d3479f39fe98, step: None, globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_35f6dd36a552, step: None, globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_e633140ffeba, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_acba832c74f2, step: None, globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_364b1dbaee10, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_544a7d6baff6, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_017a9975513b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f_step), globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635_step), globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697_step), globals: FN_181_GLOBALS, callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8b65e7f8efcf, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_05d695297584, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e43f43288c7a, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0cc895eb398f, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cc9f3ba29873, step: None, globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445_step), globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_154f40bc80cb, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_81aaf577d58e, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5433d13c4846, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_6816ad7743d7, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_110ac9dd893f, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_1f000cdf9108, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6f918b3a80a2, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2cdce2d07fd3, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3b12fc430d05, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e14bccc43fda, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2bb9498651a4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_09fe1e6a6bcf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0f1d4d9c6614, step: None, globals: &[], callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_01e089db3564, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4ee73c7c3de5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a0ddc7cfae8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cbd30f314254, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1d94e8ff43de, step: None, globals: &[], callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_426_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_875f59036c9b, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2769c1b37d92, step: None, globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_d496764a35f5, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962_step), globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_097fdb4aa362, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec_step), globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e33a42c42d92, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_4ac91d9c5a03, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_28b83e2c20f4, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab_step), globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e696b6c06c6f, step: None, globals: &[], callees: FN_222_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_14c9154da46c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_429_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a78a7a894ab1, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2dfdce0dec87, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_08da0b621310, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4fb2f5731acb, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2df7788a6161, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_874dd732753d, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_538c9d59abd0, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8a66666b8c44, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_544186fccd95, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_992fae33d9ea, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_483a6e4d9e24, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee7e74da04d2, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cf3c25165537, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_83b08e2eee60, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_6fd671a6ac2c, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2f2daf28f1f3, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_48759f4dffc7, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_7402e46ed610, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9bf89b6bf414, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3dea3a5e3b79, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7b8a4b8d2d83, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5d068ec32d21, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b2cc7dbce0a7, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_03890dcff509, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff_step), globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3794284d0240, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e96ea9dc193f, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_416_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4a23e0a4e879, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f3b2432207b6, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_628a91205acb, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368_step), globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65d9fe9a59f8, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6b4a44e24877, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69644f3d49cb, step: None, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6ba7aca443fe, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0beae9795c32, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ccbf178e4e30, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d511783b9e7e, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_04249f4a045a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_eebab286deb8, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb00f38725f0, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_320175889d27, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3a1d7e4c52ec, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_dd8cba544858, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e818defb9d7c, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_99ed01acf87b, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b00d8845b39a, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43be9eb84c8c, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23_step), globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b_step), globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_670a7cc0317f, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f7ade99a13ff, step: None, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_1aa85230c927, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3ac861ef9474, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf84e007e359, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6a2528be13, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f_step), globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f0c4f145627, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1fa6376f396a, step: None, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c_step), globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cbcfba845ae5, step: None, globals: FN_176_GLOBALS, callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84_step), globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_137a76fa0ea3, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_935263223d9f, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_744d74fe2b32, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3a0a15a3913f, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_384c1748e79f, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_90e10156fd55, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_17defaf40a1d, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_4f411659fcee, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_05a03e4d82db, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_55c2957ccbd2, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4c073ba0967, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27_step), globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_35556499b013, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d6afb4ea3629, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c2585e44e9b1, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8b0f21141b6f, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_176f5cca0f71, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d31648c695b2, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b0d149022f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1bd693fbca57, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2e094e29f669, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f89cc13f486e, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b5f67b4d34f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_650d2dcfa171, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0109d1e70e2e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0f5ba994fe97, step: None, globals: &[], callees: FN_261_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_db654497aa66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3273f57b5dbb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_39d533c81bb8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_30250a46708a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_16cfe89e68ec, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_88306156d19e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_911072cb2118, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_73858123711b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_428_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7f921a2e0bae, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c7facfd4f1b, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f79c1b16319d, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f8ad94c0c56e, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a2cbc6a6adf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7b290094a1d0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a63145a4e81, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_419_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6ded545170db, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f_step), globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22_step), globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_430_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_83092::ChunkFns::f_05019eae51f1, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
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
    (2229905u128, [0x90, 0x09, 0x50, 0xa2, 0xee, 0xa2, 0x2e, 0xdb, 0x48, 0xfe, 0x27, 0x36, 0x11, 0x48, 0x90, 0x4f, 0x6c, 0xee, 0x82, 0xe4, 0xab, 0xc4, 0x9b, 0xb5, 0x3c, 0x62, 0x51, 0x98, 0xdb, 0x76, 0x2c, 0x8f]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_84192/f1681@l8589987637",
    accounting_version: 2u32,
    wasm_sha256: [0x3a, 0x4d, 0x4d, 0xe1, 0x39, 0x68, 0x54, 0xa1, 0x60, 0x6c, 0xd1, 0x29, 0x3a, 0xe8, 0xfd, 0xa3, 0x4d, 0x13, 0xae, 0x42, 0x56, 0x5c, 0x48, 0xff, 0xe7, 0xaa, 0x65, 0xf5, 0xaa, 0x7a, 0x6c, 0x42],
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
    let g21: i32 = 256i32;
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
    vm.heap_ptr = g21;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20];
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
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 3usize, host);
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

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[91usize];
const FN_1_CALLEES: &[usize] = &[0usize, 91usize];
const FN_2_CALLEES: &[usize] = &[0usize, 91usize];
const FN_3_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_4_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 4usize, 91usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 91usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 91usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 0usize, 91usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 12usize, 91usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 91usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 110usize, 3usize, 91usize];
const FN_12_CALLEES: &[usize] = &[0usize, 111usize];
const FN_13_CALLEES: &[usize] = &[0usize, 111usize];
const FN_14_CALLEES: &[usize] = &[0usize, 7usize, 8usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize, 8usize, 91usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize, 8usize, 91usize];
const FN_20_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 3usize, 4usize, 1usize, 5usize, 91usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 6usize, 0usize, 91usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 7usize, 1usize, 5usize, 0usize, 9usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 111usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 91usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 91usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 91usize];
const FN_29_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_30_CALLEES: &[usize] = &[0usize, 5usize, 91usize];
const FN_31_CALLEES: &[usize] = &[0usize, 7usize, 91usize];
const FN_32_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_33_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 1usize, 114usize, 0usize, 5usize, 91usize];
const FN_34_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 0usize, 114usize, 1usize, 5usize, 91usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 19usize, 114usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 20usize, 114usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 7usize, 13usize, 117usize];
const FN_40_CALLEES: &[usize] = &[0usize, 7usize, 14usize, 117usize];
const FN_41_CALLEES: &[usize] = &[0usize, 15usize, 117usize];
const FN_42_CALLEES: &[usize] = &[0usize, 113usize, 0usize, 2usize, 114usize];
const FN_43_CALLEES: &[usize] = &[0usize, 113usize, 1usize, 5usize, 91usize, 114usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 111usize, 91usize, 2usize, 4usize, 8usize, 9usize, 110usize, 93usize, 2usize, 7usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 118usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 91usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 91usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize, 92usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize, 92usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize, 92usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize, 92usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize, 92usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize, 92usize];
const FN_56_CALLEES: &[usize] = &[0usize, 91usize];
const FN_57_CALLEES: &[usize] = &[0usize, 91usize];
const FN_58_CALLEES: &[usize] = &[0usize, 0usize];
const FN_59_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 91usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 91usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_62_CALLEES: &[usize] = &[0usize, 14usize];
const FN_63_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_64_GLOBALS: &[usize] = &[15usize];
const FN_64_CALLEES: &[usize] = &[0usize, 18usize, 10usize, 10usize];
const FN_65_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_66_GLOBALS: &[usize] = &[15usize];
const FN_66_CALLEES: &[usize] = &[0usize, 20usize, 10usize, 10usize];
const FN_67_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 13usize, 9usize, 114usize, 119usize, 117usize, 120usize, 1usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 13usize, 121usize, 0usize, 122usize, 113usize, 114usize, 2usize, 117usize, 13usize, 9usize, 119usize, 120usize, 20usize, 94usize, 123usize];
const FN_69_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 0usize, 95usize];
const FN_70_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 91usize, 22usize, 124usize, 2usize, 4usize, 125usize, 126usize, 127usize, 128usize, 96usize, 1usize, 10usize, 0usize, 8usize, 19usize, 17usize, 112usize, 121usize, 117usize, 2usize, 12usize, 1usize, 5usize];
const FN_72_CALLEES: &[usize] = &[0usize, 4usize, 0usize, 16usize, 8usize, 0usize, 92usize, 91usize, 14usize, 95usize];
const FN_73_CALLEES: &[usize] = &[0usize, 19usize, 112usize, 14usize, 91usize];
const FN_74_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 91usize];
const FN_75_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 14usize, 14usize, 8usize, 22usize, 96usize, 16usize, 19usize, 112usize, 4usize, 20usize, 95usize];
const FN_76_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 14usize, 14usize, 19usize, 112usize, 95usize];
const FN_77_GLOBALS: &[usize] = &[8usize];
const FN_77_CALLEES: &[usize] = &[0usize, 111usize, 14usize, 15usize, 91usize, 16usize, 14usize, 17usize, 2usize, 10usize, 117usize, 15usize, 20usize, 5usize, 10usize, 10usize, 23usize, 95usize];
const FN_78_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 8usize, 3usize, 16usize, 14usize, 14usize, 2usize, 16usize, 5usize, 22usize, 128usize, 96usize, 117usize, 126usize, 123usize, 122usize, 10usize, 4usize, 95usize];
const FN_81_CALLEES: &[usize] = &[0usize, 19usize, 112usize];
const FN_82_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 28usize, 0usize];
const FN_84_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 91usize, 24usize, 19usize, 112usize, 4usize];
const FN_85_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 129usize, 91usize, 9usize, 4usize, 8usize, 112usize, 95usize, 7usize, 10usize, 11usize, 13usize];
const FN_86_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 2usize, 91usize, 24usize, 19usize, 129usize, 16usize, 8usize, 112usize, 95usize, 9usize, 14usize];
const FN_87_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 91usize, 24usize, 19usize, 129usize, 20usize, 92usize, 21usize, 112usize, 9usize, 8usize, 5usize, 4usize, 95usize, 113usize, 130usize, 114usize, 94usize, 13usize];
const FN_88_GLOBALS: &[usize] = &[8usize];
const FN_88_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 91usize, 19usize, 2usize, 0usize, 17usize];
const FN_89_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 129usize, 91usize, 4usize, 5usize, 92usize, 29usize, 7usize, 9usize, 8usize, 112usize, 5usize, 4usize, 95usize, 10usize, 113usize, 130usize, 114usize, 94usize, 123usize, 128usize, 122usize, 13usize, 126usize];
const FN_90_CALLEES: &[usize] = &[0usize, 91usize];
const FN_91_CALLEES: &[usize] = &[0usize, 91usize];
const FN_92_CALLEES: &[usize] = &[0usize, 0usize];
const FN_93_CALLEES: &[usize] = &[0usize, 3usize, 11usize];
const FN_94_CALLEES: &[usize] = &[0usize, 4usize, 11usize, 91usize];
const FN_95_CALLEES: &[usize] = &[0usize, 6usize, 3usize];
const FN_96_CALLEES: &[usize] = &[0usize, 91usize];
const FN_97_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_98_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_99_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 30usize, 91usize];
const FN_100_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 32usize, 91usize, 31usize];
const FN_101_GLOBALS: &[usize] = &[1usize];
const FN_101_CALLEES: &[usize] = &[0usize, 3usize, 11usize, 4usize, 91usize];
const FN_102_GLOBALS: &[usize] = &[1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 38usize, 92usize, 91usize, 6usize, 12usize, 18usize];
const FN_103_GLOBALS: &[usize] = &[1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 4usize, 91usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 91usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 91usize];
const FN_106_CALLEES: &[usize] = &[0usize, 131usize];
const FN_107_CALLEES: &[usize] = &[0usize, 131usize];
const FN_108_CALLEES: &[usize] = &[0usize, 3usize, 13usize, 11usize, 8usize];
const FN_109_CALLEES: &[usize] = &[0usize, 42usize, 92usize];
const FN_110_CALLEES: &[usize] = &[0usize, 42usize];
const FN_111_CALLEES: &[usize] = &[0usize, 42usize, 92usize];
const FN_112_CALLEES: &[usize] = &[0usize, 31usize, 6usize, 30usize];
const FN_113_CALLEES: &[usize] = &[0usize, 31usize, 7usize, 30usize];
const FN_114_CALLEES: &[usize] = &[0usize, 31usize, 8usize, 30usize];
const FN_115_GLOBALS: &[usize] = &[16usize];
const FN_115_CALLEES: &[usize] = &[0usize, 47usize];
const FN_116_GLOBALS: &[usize] = &[8usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 31usize, 7usize];
const FN_117_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_117_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 43usize];
const FN_118_CALLEES: &[usize] = &[0usize, 46usize, 3usize, 11usize, 12usize, 6usize];
const FN_119_CALLEES: &[usize] = &[0usize, 47usize, 3usize, 11usize, 12usize, 6usize];
const FN_120_GLOBALS: &[usize] = &[16usize];
const FN_120_CALLEES: &[usize] = &[0usize, 131usize, 44usize, 11usize, 92usize, 8usize, 32usize, 132usize, 0usize, 3usize];
const FN_121_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_121_CALLEES: &[usize] = &[0usize, 131usize, 92usize];
const FN_122_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_122_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 91usize];
const FN_123_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_123_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 91usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 91usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 44usize, 26usize, 30usize, 32usize, 132usize, 43usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_126_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 44usize, 26usize, 30usize, 32usize, 43usize];
const FN_127_CALLEES: &[usize] = &[0usize, 57usize, 92usize, 32usize, 91usize, 46usize, 47usize];
const FN_128_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_129_CALLEES: &[usize] = &[0usize, 5usize, 91usize];
const FN_130_CALLEES: &[usize] = &[0usize, 7usize, 91usize];
const FN_131_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_132_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 31usize, 19usize, 30usize];
const FN_133_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_133_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 112usize, 3usize, 113usize, 0usize, 114usize, 1usize, 5usize, 2usize, 4usize];
const FN_134_CALLEES: &[usize] = &[0usize, 31usize, 9usize];
const FN_135_CALLEES: &[usize] = &[0usize, 31usize, 10usize];
const FN_136_CALLEES: &[usize] = &[0usize, 31usize, 11usize];
const FN_137_GLOBALS: &[usize] = &[19usize];
const FN_137_CALLEES: &[usize] = &[0usize, 131usize];
const FN_138_CALLEES: &[usize] = &[0usize, 45usize, 92usize];
const FN_139_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_140_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_141_CALLEES: &[usize] = &[0usize, 55usize, 92usize];
const FN_142_CALLEES: &[usize] = &[0usize, 56usize, 92usize];
const FN_143_CALLEES: &[usize] = &[0usize, 52usize, 92usize, 57usize];
const FN_144_CALLEES: &[usize] = &[0usize, 57usize, 92usize];
const FN_145_CALLEES: &[usize] = &[0usize, 58usize, 92usize];
const FN_146_CALLEES: &[usize] = &[0usize, 62usize, 92usize];
const FN_147_CALLEES: &[usize] = &[0usize, 63usize, 92usize];
const FN_148_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 10usize, 25usize, 112usize, 4usize, 0usize];
const FN_149_GLOBALS: &[usize] = &[21usize];
const FN_149_CALLEES: &[usize] = &[0usize, 52usize, 4usize, 4usize, 91usize];
const FN_150_CALLEES: &[usize] = &[0usize, 4usize, 4usize];
const FN_151_GLOBALS: &[usize] = &[21usize];
const FN_151_CALLEES: &[usize] = &[0usize, 4usize, 2usize, 10usize, 0usize, 112usize, 91usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 112usize, 91usize];
const FN_153_CALLEES: &[usize] = &[0usize, 96usize, 54usize];
const FN_154_CALLEES: &[usize] = &[0usize, 2usize, 10usize, 0usize, 91usize, 73usize];
const FN_155_CALLEES: &[usize] = &[0usize, 44usize, 56usize, 32usize, 73usize];
const FN_156_CALLEES: &[usize] = &[0usize, 11usize, 4usize, 1usize, 5usize, 73usize, 1usize];
const FN_157_CALLEES: &[usize] = &[0usize, 6usize, 6usize];
const FN_158_GLOBALS: &[usize] = &[8usize];
const FN_158_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 91usize, 25usize, 1usize, 1usize, 5usize, 0usize];
const FN_159_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_159_CALLEES: &[usize] = &[0usize, 91usize, 59usize];
const FN_160_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_160_CALLEES: &[usize] = &[0usize, 59usize, 92usize, 91usize, 0usize, 111usize, 36usize, 45usize];
const FN_161_GLOBALS: &[usize] = &[1usize];
const FN_161_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 2usize];
const FN_162_GLOBALS: &[usize] = &[1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 3usize];
const FN_163_GLOBALS: &[usize] = &[1usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 4usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 91usize, 38usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 91usize, 39usize];
const FN_166_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 4usize, 17usize, 2usize, 5usize, 8usize, 23usize, 1usize, 1usize, 2usize, 10usize, 1usize, 0usize, 7usize, 15usize, 95usize, 73usize];
const FN_167_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 10usize, 10usize, 25usize, 113usize, 130usize];
const FN_168_CALLEES: &[usize] = &[0usize, 132usize, 75usize, 97usize];
const FN_169_CALLEES: &[usize] = &[0usize, 133usize];
const FN_170_CALLEES: &[usize] = &[0usize, 133usize];
const FN_171_CALLEES: &[usize] = &[0usize, 76usize, 136usize];
const FN_172_CALLEES: &[usize] = &[0usize, 76usize, 137usize];
const FN_173_CALLEES: &[usize] = &[0usize, 76usize, 138usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize, 110usize];
const FN_175_GLOBALS: &[usize] = &[21usize];
const FN_175_CALLEES: &[usize] = &[0usize, 53usize, 92usize, 91usize];
const FN_176_CALLEES: &[usize] = &[0usize, 91usize];
const FN_177_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 4usize, 17usize, 8usize, 25usize, 1usize, 2usize, 10usize, 15usize, 0usize, 7usize, 95usize];
const FN_178_CALLEES: &[usize] = &[0usize, 4usize, 17usize, 8usize, 25usize, 1usize, 4usize, 9usize, 10usize, 10usize, 15usize, 95usize, 52usize];
const FN_179_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 91usize, 4usize, 26usize, 8usize, 25usize, 1usize, 23usize, 3usize, 2usize, 10usize, 1usize, 0usize, 95usize, 52usize];
const FN_180_GLOBALS: &[usize] = &[21usize];
const FN_180_CALLEES: &[usize] = &[0usize, 134usize, 83usize, 73usize, 75usize, 139usize, 138usize, 84usize];
const FN_181_CALLEES: &[usize] = &[0usize, 67usize, 86usize];
const FN_182_CALLEES: &[usize] = &[0usize, 132usize, 85usize, 73usize];
const FN_183_CALLEES: &[usize] = &[0usize, 4usize, 23usize, 129usize, 10usize, 10usize, 25usize, 130usize, 113usize];
const FN_184_CALLEES: &[usize] = &[0usize, 75usize, 136usize, 91usize, 139usize, 4usize, 4usize, 25usize, 1usize, 26usize, 10usize, 10usize, 1usize, 5usize, 8usize, 10usize, 1usize, 9usize, 95usize, 52usize, 4usize, 98usize, 114usize, 3usize, 0usize, 2usize, 140usize, 116usize, 5usize, 23usize, 141usize, 142usize, 89usize, 8usize, 9usize];
const FN_185_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_185_CALLEES: &[usize] = &[0usize, 53usize, 91usize, 90usize, 132usize, 73usize];
const FN_186_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 53usize, 91usize, 90usize, 73usize];
const FN_187_CALLEES: &[usize] = &[0usize, 92usize, 92usize, 68usize, 86usize, 91usize];
const FN_188_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 90usize, 73usize];
const FN_189_CALLEES: &[usize] = &[0usize];
const FN_190_CALLEES: &[usize] = &[0usize];
const FN_191_CALLEES: &[usize] = &[0usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_194_CALLEES: &[usize] = &[0usize, 91usize, 92usize];
const FN_195_CALLEES: &[usize] = &[0usize, 92usize, 92usize];
const FN_196_CALLEES: &[usize] = &[0usize, 92usize, 92usize];
const FN_197_CALLEES: &[usize] = &[0usize, 93usize, 92usize];
const FN_198_CALLEES: &[usize] = &[0usize, 24usize, 92usize, 88usize, 23usize];
const FN_199_CALLEES: &[usize] = &[0usize, 2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 0usize, 91usize];
const FN_202_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_203_CALLEES: &[usize] = &[0usize, 91usize];
const FN_204_CALLEES: &[usize] = &[0usize, 91usize];
const FN_205_CALLEES: &[usize] = &[0usize, 91usize];
const FN_206_CALLEES: &[usize] = &[0usize, 0usize, 91usize, 1usize, 0usize];
const FN_207_CALLEES: &[usize] = &[0usize, 91usize, 1usize];
const FN_208_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_209_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_210_CALLEES: &[usize] = &[0usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_212_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_213_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_214_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_215_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 91usize, 9usize, 10usize, 9usize, 11usize, 143usize, 13usize, 8usize, 5usize, 10usize, 27usize, 95usize];
const FN_218_CALLEES: &[usize] = &[0usize, 5usize, 4usize, 0usize, 91usize, 8usize, 144usize];
const FN_219_CALLEES: &[usize] = &[0usize, 9usize, 4usize, 8usize, 10usize, 13usize, 24usize, 2usize, 11usize, 0usize, 4usize, 95usize];
const FN_220_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 4usize, 8usize, 10usize, 14usize, 24usize, 39usize, 16usize, 4usize];
const FN_221_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 129usize, 4usize];
const FN_222_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 91usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 0usize, 91usize, 4usize, 2usize, 92usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize, 4usize, 4usize, 91usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 9usize, 0usize, 91usize, 2usize, 92usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 92usize, 129usize, 29usize, 7usize, 91usize];
const FN_227_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 24usize, 21usize, 129usize, 4usize, 1usize, 8usize, 19usize, 112usize, 16usize, 92usize, 4usize, 4usize, 14usize, 5usize, 95usize, 91usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 19usize, 112usize, 115usize, 119usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 10usize, 10usize, 14usize];
const FN_230_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 4usize, 20usize, 21usize, 112usize, 71usize, 91usize, 19usize, 0usize, 1usize, 8usize, 11usize, 2usize, 16usize, 92usize, 14usize, 95usize, 10usize];
const FN_231_CALLEES: &[usize] = &[0usize, 91usize, 145usize];
const FN_232_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize];
const FN_233_CALLEES: &[usize] = &[0usize, 115usize, 119usize, 112usize];
const FN_234_CALLEES: &[usize] = &[0usize, 112usize];
const FN_235_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 4usize, 112usize, 91usize, 1usize, 5usize, 92usize, 142usize, 0usize, 1usize, 0usize, 6usize, 4usize, 4usize, 9usize, 75usize, 14usize, 16usize, 14usize, 95usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 10usize, 8usize, 16usize, 2usize, 76usize, 77usize, 78usize, 5usize, 129usize, 71usize];
const FN_236_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 16usize, 92usize, 1usize, 4usize, 8usize, 24usize, 19usize, 112usize, 4usize, 91usize, 14usize, 9usize, 129usize, 15usize, 95usize, 2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 4usize, 112usize, 5usize, 92usize, 6usize, 14usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 9usize, 8usize, 4usize, 115usize, 119usize];
const FN_238_CALLEES: &[usize] = &[0usize, 0usize, 10usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 10usize];
const FN_239_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 91usize, 24usize, 19usize, 112usize, 4usize, 12usize, 74usize, 0usize, 16usize, 92usize, 8usize, 10usize, 9usize, 14usize, 95usize];
const FN_240_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 92usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 7usize, 8usize, 9usize, 14usize, 91usize, 14usize, 95usize, 3usize, 2usize, 8usize, 21usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 92usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 7usize, 8usize, 14usize, 9usize, 91usize, 14usize, 5usize, 4usize, 95usize, 71usize, 8usize, 15usize, 16usize];
const FN_242_CALLEES: &[usize] = &[0usize, 146usize, 4usize, 4usize];
const FN_243_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 146usize, 4usize, 91usize, 14usize];
const FN_244_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_245_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 146usize, 4usize, 91usize, 14usize];
const FN_246_CALLEES: &[usize] = &[0usize, 5usize, 8usize, 28usize, 125usize, 112usize, 4usize, 91usize, 8usize, 144usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 125usize, 112usize, 91usize];
const FN_248_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 24usize, 91usize];
const FN_249_CALLEES: &[usize] = &[0usize, 3usize, 112usize, 6usize, 1usize, 24usize, 0usize, 4usize, 2usize, 0usize];
const FN_250_CALLEES: &[usize] = &[0usize, 125usize, 2usize, 1usize, 0usize, 24usize, 4usize, 8usize, 10usize, 4usize, 127usize, 147usize, 148usize, 149usize, 0usize];
const FN_251_CALLEES: &[usize] = &[0usize, 125usize, 3usize, 0usize, 1usize, 0usize, 2usize, 24usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 1usize, 4usize, 0usize];
const FN_252_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 146usize, 10usize, 91usize, 4usize, 92usize, 112usize, 145usize, 148usize, 150usize, 143usize];
const FN_253_CALLEES: &[usize] = &[0usize, 148usize, 72usize, 147usize, 4usize, 16usize, 125usize, 14usize, 95usize, 91usize, 92usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 4usize, 72usize, 24usize, 127usize, 129usize, 7usize, 8usize, 92usize, 4usize];
const FN_255_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 4usize, 92usize, 4usize];
const FN_256_CALLEES: &[usize] = &[0usize, 125usize, 147usize, 148usize, 149usize, 2usize, 1usize, 1usize, 5usize, 1usize];
const FN_257_CALLEES: &[usize] = &[0usize, 4usize];
const FN_258_CALLEES: &[usize] = &[0usize, 20usize, 91usize, 151usize, 0usize, 11usize, 2usize, 19usize, 125usize, 24usize, 9usize, 95usize];
const FN_259_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 1usize, 5usize, 91usize, 0usize, 4usize];
const FN_260_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 16usize, 8usize, 24usize, 10usize, 145usize, 92usize, 4usize, 17usize, 14usize, 91usize, 72usize, 95usize, 10usize, 112usize, 146usize, 4usize, 1usize, 125usize, 5usize, 0usize, 1usize, 129usize, 28usize, 6usize, 7usize, 152usize, 5usize, 8usize, 144usize, 89usize, 29usize, 30usize, 2usize, 16usize];
const FN_261_CALLEES: &[usize] = &[0usize, 147usize, 148usize];
const FN_262_CALLEES: &[usize] = &[0usize, 147usize, 148usize];
const FN_263_CALLEES: &[usize] = &[0usize, 125usize];
const FN_264_CALLEES: &[usize] = &[0usize, 153usize, 125usize, 4usize, 4usize, 24usize, 81usize, 92usize, 147usize, 148usize];
const FN_265_CALLEES: &[usize] = &[0usize, 125usize, 153usize];
const FN_266_CALLEES: &[usize] = &[0usize, 125usize, 153usize];
const FN_267_CALLEES: &[usize] = &[0usize, 146usize, 4usize, 10usize, 10usize, 24usize, 145usize, 112usize, 125usize, 1usize];
const FN_268_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 106usize, 92usize, 4usize];
const FN_269_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 146usize, 4usize, 108usize, 92usize, 10usize, 91usize, 4usize, 10usize, 10usize, 145usize, 72usize, 112usize, 117usize, 125usize, 1usize, 129usize];
const FN_270_CALLEES: &[usize] = &[0usize, 112usize, 72usize];
const FN_271_CALLEES: &[usize] = &[0usize, 125usize, 72usize, 116usize, 83usize, 103usize, 24usize, 1usize, 4usize, 16usize, 14usize, 95usize, 91usize, 1usize, 2usize, 147usize, 148usize, 1usize, 154usize, 10usize, 107usize, 112usize, 115usize, 119usize, 82usize, 80usize, 105usize, 0usize, 127usize, 145usize, 129usize, 4usize];
const FN_272_CALLEES: &[usize] = &[0usize, 125usize];
const FN_273_CALLEES: &[usize] = &[0usize, 125usize];
const FN_274_CALLEES: &[usize] = &[0usize, 125usize, 0usize, 0usize, 16usize];
const FN_275_CALLEES: &[usize] = &[0usize, 84usize, 0usize, 0usize, 16usize];
const FN_276_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 84usize, 0usize, 2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_282_CALLEES: &[usize] = &[0usize, 148usize, 125usize, 147usize, 92usize];
const FN_283_CALLEES: &[usize] = &[0usize, 116usize, 129usize, 112usize, 74usize, 1usize, 0usize, 3usize, 2usize, 1usize, 0usize, 29usize, 92usize, 0usize, 3usize, 7usize, 2usize, 0usize, 4usize, 10usize, 0usize, 16usize];
const FN_284_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 105usize, 0usize, 148usize, 1usize, 84usize, 2usize, 0usize, 73usize, 6usize, 82usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_285_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 112usize, 1usize, 115usize, 119usize, 148usize, 0usize, 73usize, 84usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_286_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize, 1usize, 0usize, 3usize, 125usize, 73usize, 0usize, 6usize, 148usize, 0usize, 114usize, 1usize, 4usize, 0usize, 0usize, 0usize, 84usize, 2usize, 82usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 85usize, 24usize, 1usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 73usize, 1usize, 0usize, 6usize, 92usize, 112usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 24usize, 0usize];
const FN_288_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_289_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_290_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 153usize, 1usize, 4usize, 1usize, 0usize, 6usize, 12usize, 0usize, 91usize, 154usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 125usize, 129usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 1usize, 24usize, 1usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 4usize, 7usize, 6usize, 91usize, 5usize, 2usize, 16usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 112usize, 145usize, 0usize, 154usize, 1usize, 0usize, 0usize, 0usize, 0usize, 127usize, 7usize, 19usize, 92usize, 1usize, 86usize, 0usize, 6usize, 1usize, 73usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 5usize, 0usize, 1usize, 10usize];
const FN_292_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 1usize, 3usize, 5usize, 0usize, 6usize, 4usize, 16usize, 91usize, 14usize, 10usize, 72usize, 0usize, 95usize];
const FN_293_CALLEES: &[usize] = &[0usize, 16usize, 14usize, 112usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 72usize, 91usize, 1usize, 0usize, 4usize, 14usize, 95usize, 8usize, 24usize, 2usize, 4usize, 8usize, 145usize, 7usize, 4usize, 16usize];
const FN_294_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 16usize, 8usize, 24usize, 19usize, 112usize, 18usize, 14usize, 19usize, 95usize];
const FN_295_CALLEES: &[usize] = &[0usize, 87usize, 92usize, 79usize, 4usize, 16usize, 8usize, 24usize, 1usize, 1usize, 16usize, 4usize, 95usize];
const FN_296_CALLEES: &[usize] = &[0usize, 125usize, 24usize, 91usize, 72usize, 92usize, 1usize];
const FN_297_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_298_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 1usize, 12usize, 0usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 16usize, 10usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 9usize, 4usize, 92usize, 6usize, 5usize, 4usize, 10usize, 10usize, 0usize, 91usize, 0usize, 14usize, 1usize, 95usize];
const FN_300_CALLEES: &[usize] = &[0usize, 125usize, 1usize, 24usize, 91usize, 145usize, 72usize, 4usize, 16usize, 14usize, 95usize];
const FN_301_CALLEES: &[usize] = &[0usize, 91usize, 4usize, 8usize, 10usize, 4usize, 22usize, 147usize, 148usize, 143usize, 127usize];
const FN_302_CALLEES: &[usize] = &[0usize, 70usize];
const FN_303_CALLEES: &[usize] = &[91usize];
const FN_317_CALLEES: &[usize] = &[4usize];
const FN_349_CALLEES: &[usize] = &[91usize];
const FN_364_CALLEES: &[usize] = &[91usize];
const FN_365_CALLEES: &[usize] = &[91usize];
const FN_366_CALLEES: &[usize] = &[91usize];
const FN_367_CALLEES: &[usize] = &[91usize];
const FN_370_CALLEES: &[usize] = &[91usize];
const FN_380_CALLEES: &[usize] = &[4usize];
const FN_387_CALLEES: &[usize] = &[91usize];
const FN_390_CALLEES: &[usize] = &[134usize, 135usize];
const FN_396_CALLEES: &[usize] = &[91usize];
const FN_406_CALLEES: &[usize] = &[91usize];
const FN_408_CALLEES: &[usize] = &[4usize];
const FN_414_CALLEES: &[usize] = &[91usize];
const FN_415_CALLEES: &[usize] = &[91usize];
const FN_416_CALLEES: &[usize] = &[91usize];
const FN_417_CALLEES: &[usize] = &[91usize];
const FN_418_CALLEES: &[usize] = &[91usize];
const FN_419_CALLEES: &[usize] = &[153usize];
const FN_420_CALLEES: &[usize] = &[125usize, 112usize, 152usize];
const FN_424_CALLEES: &[usize] = &[91usize];
const FN_426_CALLEES: &[usize] = &[91usize];
const FN_427_CALLEES: &[usize] = &[91usize];
const FN_428_CALLEES: &[usize] = &[0usize, 91usize, 90usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_77db9a92ff7a, step: None, globals: &[], callees: FN_287_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d1dfbfd0ecd5, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25_step), globals: &[], callees: FN_290_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_287f257ed76c, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_287f257ed76c_step), globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_b3ffe5ce6c8f, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0_step), globals: &[], callees: FN_292_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_205_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_3f11a748481b, step: None, globals: &[], callees: FN_291_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e0834b204aaf, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f0416da1b6ea, step: None, globals: &[], callees: FN_251_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8_step), globals: &[], callees: FN_249_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_65ed39f8da35, step: None, globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2_step), globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9_step), globals: &[], callees: FN_280_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797_step), globals: &[], callees: FN_279_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149_step), globals: &[], callees: FN_244_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cfb1f76c67ae, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_b27bc469d0b4, step: None, globals: &[], callees: FN_269_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e091749f15a8, step: None, globals: &[], callees: FN_243_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_fd90bfcb4b9a, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419_step), globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_558dddc37a4a, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_040a982d1fab, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_040a982d1fab_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c41548ff9f0a, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9_step), globals: &[], callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d71132b8d2ab, step: None, globals: &[], callees: FN_298_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2575dab4464c, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_bf20c03f463a, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9552ca735322, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_b6d4ada8fbbe, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1c77fda7c66b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3_step), globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c_step), globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a_step), globals: &[], callees: FN_277_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_4bde2032203a, step: None, globals: &[], callees: FN_216_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057_step), globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_aed1277777ab, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65771b00fae0, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c06aa065d7fb, step: None, globals: &[], callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e20e58a9b56e, step: None, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff_step), globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_376a2c9a1981, step: None, globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5c247a65eb22, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2157b05d0cf5, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a88477485f0e, step: None, globals: &[], callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d3479f39fe98, step: None, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_35f6dd36a552, step: None, globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_e633140ffeba, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_acba832c74f2, step: None, globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a_step), globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_364b1dbaee10, step: None, globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_544a7d6baff6, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_017a9975513b, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f_step), globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635_step), globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697_step), globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8b65e7f8efcf, step: None, globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_05d695297584, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e43f43288c7a, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0cc895eb398f, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cc9f3ba29873, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_154f40bc80cb, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_81aaf577d58e, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_4e9d26accd13, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_6816ad7743d7, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_110ac9dd893f, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_1f000cdf9108, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_8a167f8d9f8a, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2cdce2d07fd3, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3b12fc430d05, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e14bccc43fda, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2bb9498651a4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_09fe1e6a6bcf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0f1d4d9c6614, step: None, globals: &[], callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_01e089db3564, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4ee73c7c3de5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a0ddc7cfae8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cbd30f314254, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1d94e8ff43de, step: None, globals: &[], callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_875f59036c9b, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2769c1b37d92, step: None, globals: &[], callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_d496764a35f5, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_097fdb4aa362, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535_step), globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e33a42c42d92, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_4ac91d9c5a03, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_28b83e2c20f4, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab_step), globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_418_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e696b6c06c6f, step: None, globals: &[], callees: FN_221_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_14c9154da46c, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a78a7a894ab1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2dfdce0dec87, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_08da0b621310, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4fb2f5731acb, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2df7788a6161, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_874dd732753d, step: None, globals: &[], callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_538c9d59abd0, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8a66666b8c44, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_544186fccd95, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_992fae33d9ea, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_483a6e4d9e24, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee7e74da04d2, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cf3c25165537, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_83b08e2eee60, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e2f4a4ef16a6, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2f2daf28f1f3, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_48759f4dffc7, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_7402e46ed610, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9bf89b6bf414, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3dea3a5e3b79, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7b8a4b8d2d83, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5d068ec32d21, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b2cc7dbce0a7, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_03890dcff509, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff_step), globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3794284d0240, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e96ea9dc193f, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_414_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f3b2432207b6, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_628a91205acb, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65d9fe9a59f8, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6b4a44e24877, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69644f3d49cb, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6ba7aca443fe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0beae9795c32, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ccbf178e4e30, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d511783b9e7e, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_04249f4a045a, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_eebab286deb8, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb00f38725f0, step: None, globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_320175889d27, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3a1d7e4c52ec, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_dd8cba544858, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e818defb9d7c, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_99ed01acf87b, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b00d8845b39a, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43be9eb84c8c, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23_step), globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b_step), globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_670a7cc0317f, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f7ade99a13ff, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_1aa85230c927, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3ac861ef9474, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf84e007e359, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6a2528be13, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f_step), globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699_step), globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f0c4f145627, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1fa6376f396a, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c_step), globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cbcfba845ae5, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84_step), globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_137a76fa0ea3, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_935263223d9f, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7009760eafe7, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3a0a15a3913f, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_384c1748e79f, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_90e10156fd55, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_341437f1b216, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_05a03e4d82db, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_55c2957ccbd2, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4c073ba0967, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27_step), globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_35556499b013, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d6afb4ea3629, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c2585e44e9b1, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8b0f21141b6f, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_176f5cca0f71, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d31648c695b2, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b0d149022f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1bd693fbca57, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2e094e29f669, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f89cc13f486e, step: None, globals: &[], callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b5f67b4d34f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_650d2dcfa171, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0109d1e70e2e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0f5ba994fe97, step: None, globals: &[], callees: FN_259_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_db654497aa66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3273f57b5dbb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_39d533c81bb8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_30250a46708a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_16cfe89e68ec, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_88306156d19e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_911072cb2118, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_73858123711b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_426_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7f921a2e0bae, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471_step), globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c7facfd4f1b, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f79c1b16319d, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a_step), globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f8ad94c0c56e, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a2cbc6a6adf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7b290094a1d0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a63145a4e81, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_417_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6ded545170db, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f_step), globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22_step), globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_428_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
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
    (2229905u128, [0x73, 0x76, 0xdd, 0xd8, 0x2e, 0x8f, 0xcc, 0x27, 0x3c, 0xb6, 0x94, 0xdb, 0xa8, 0x39, 0x98, 0xe5, 0x52, 0xd4, 0x6b, 0x82, 0x6c, 0xd5, 0xd0, 0x2e, 0x2d, 0xb1, 0x6f, 0x03, 0x03, 0x05, 0x6d, 0xd9]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_84192/f1681@l8589988341",
    accounting_version: 2u32,
    wasm_sha256: [0xf5, 0xb2, 0x46, 0x84, 0xeb, 0xfb, 0x44, 0x43, 0xe3, 0x4d, 0x77, 0xe6, 0x69, 0xc5, 0x9b, 0x4a, 0x0c, 0x15, 0x67, 0x42, 0xde, 0x9c, 0xa5, 0xed, 0xd0, 0x30, 0x44, 0x19, 0x1e, 0xe6, 0x12, 0x96],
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
    let g24: i32 = 256i32;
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
    vm.heap_ptr = g24;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23];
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
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 3usize, host);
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

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[91usize];
const FN_1_CALLEES: &[usize] = &[0usize, 91usize];
const FN_2_CALLEES: &[usize] = &[0usize, 91usize];
const FN_3_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_4_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 4usize, 91usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 91usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 91usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 0usize, 91usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 12usize, 91usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 91usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 110usize, 3usize, 91usize];
const FN_12_CALLEES: &[usize] = &[0usize, 111usize];
const FN_13_CALLEES: &[usize] = &[0usize, 111usize];
const FN_14_CALLEES: &[usize] = &[0usize, 7usize, 8usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize, 8usize, 91usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize, 8usize, 91usize];
const FN_20_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 3usize, 4usize, 1usize, 5usize, 91usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 6usize, 0usize, 91usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 7usize, 1usize, 5usize, 0usize, 9usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 111usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 91usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 91usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 91usize];
const FN_29_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_30_CALLEES: &[usize] = &[0usize, 5usize, 91usize];
const FN_31_CALLEES: &[usize] = &[0usize, 7usize, 91usize];
const FN_32_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_33_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 1usize, 114usize, 0usize, 5usize, 91usize];
const FN_34_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 0usize, 114usize, 1usize, 5usize, 91usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 19usize, 114usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 20usize, 114usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 7usize, 13usize, 117usize];
const FN_40_CALLEES: &[usize] = &[0usize, 7usize, 14usize, 117usize];
const FN_41_CALLEES: &[usize] = &[0usize, 15usize, 117usize];
const FN_42_CALLEES: &[usize] = &[0usize, 113usize, 0usize, 2usize, 114usize];
const FN_43_CALLEES: &[usize] = &[0usize, 113usize, 1usize, 5usize, 91usize, 114usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 111usize, 91usize, 2usize, 4usize, 8usize, 9usize, 110usize, 93usize, 2usize, 7usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 118usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 91usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 91usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize, 92usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize, 92usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize, 92usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize, 92usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize, 92usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize, 92usize];
const FN_56_CALLEES: &[usize] = &[0usize, 91usize];
const FN_57_CALLEES: &[usize] = &[0usize, 91usize];
const FN_58_CALLEES: &[usize] = &[0usize, 0usize];
const FN_59_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 91usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 91usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_62_CALLEES: &[usize] = &[0usize, 14usize];
const FN_63_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_64_GLOBALS: &[usize] = &[15usize];
const FN_64_CALLEES: &[usize] = &[0usize, 18usize, 10usize, 10usize];
const FN_65_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_66_GLOBALS: &[usize] = &[15usize];
const FN_66_CALLEES: &[usize] = &[0usize, 20usize, 10usize, 10usize];
const FN_67_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 13usize, 9usize, 114usize, 119usize, 117usize, 120usize, 1usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 13usize, 121usize, 0usize, 122usize, 113usize, 114usize, 2usize, 117usize, 13usize, 9usize, 119usize, 120usize, 20usize, 94usize, 123usize];
const FN_69_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 0usize, 95usize];
const FN_70_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 91usize, 22usize, 124usize, 2usize, 4usize, 125usize, 126usize, 127usize, 128usize, 96usize, 1usize, 10usize, 0usize, 8usize, 19usize, 17usize, 112usize, 121usize, 117usize, 2usize, 12usize, 1usize, 5usize];
const FN_72_CALLEES: &[usize] = &[0usize, 4usize, 0usize, 16usize, 8usize, 0usize, 92usize, 91usize, 14usize, 95usize];
const FN_73_CALLEES: &[usize] = &[0usize, 19usize, 112usize, 14usize, 91usize];
const FN_74_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 91usize];
const FN_75_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 14usize, 14usize, 8usize, 22usize, 96usize, 16usize, 19usize, 112usize, 4usize, 20usize, 95usize];
const FN_76_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 14usize, 14usize, 19usize, 112usize, 95usize];
const FN_77_GLOBALS: &[usize] = &[8usize];
const FN_77_CALLEES: &[usize] = &[0usize, 111usize, 14usize, 15usize, 91usize, 16usize, 14usize, 17usize, 2usize, 10usize, 117usize, 15usize, 20usize, 5usize, 10usize, 10usize, 23usize, 95usize];
const FN_78_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 8usize, 3usize, 16usize, 14usize, 14usize, 2usize, 16usize, 5usize, 22usize, 128usize, 96usize, 117usize, 126usize, 123usize, 122usize, 10usize, 4usize, 95usize];
const FN_81_CALLEES: &[usize] = &[0usize, 19usize, 112usize];
const FN_82_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 28usize, 0usize];
const FN_84_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 91usize, 24usize, 19usize, 112usize, 4usize];
const FN_85_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 129usize, 91usize, 9usize, 4usize, 8usize, 112usize, 95usize, 7usize, 10usize, 11usize, 13usize];
const FN_86_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 2usize, 91usize, 24usize, 19usize, 129usize, 16usize, 8usize, 112usize, 95usize, 9usize, 14usize];
const FN_87_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 91usize, 24usize, 19usize, 129usize, 20usize, 92usize, 21usize, 112usize, 9usize, 8usize, 5usize, 4usize, 95usize, 113usize, 130usize, 114usize, 94usize, 13usize];
const FN_88_GLOBALS: &[usize] = &[8usize];
const FN_88_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 91usize, 19usize, 2usize, 0usize, 17usize];
const FN_89_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 129usize, 91usize, 4usize, 5usize, 92usize, 29usize, 7usize, 9usize, 8usize, 112usize, 5usize, 4usize, 95usize, 10usize, 113usize, 130usize, 114usize, 94usize, 123usize, 128usize, 122usize, 13usize, 126usize];
const FN_90_CALLEES: &[usize] = &[0usize, 91usize];
const FN_91_CALLEES: &[usize] = &[0usize, 91usize];
const FN_92_CALLEES: &[usize] = &[0usize, 0usize];
const FN_93_CALLEES: &[usize] = &[0usize, 3usize, 11usize];
const FN_94_CALLEES: &[usize] = &[0usize, 4usize, 11usize, 91usize];
const FN_95_CALLEES: &[usize] = &[0usize, 6usize, 3usize];
const FN_96_CALLEES: &[usize] = &[0usize, 91usize];
const FN_97_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_98_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_99_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 30usize, 91usize];
const FN_100_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 32usize, 91usize, 31usize];
const FN_101_GLOBALS: &[usize] = &[1usize];
const FN_101_CALLEES: &[usize] = &[0usize, 3usize, 11usize, 4usize, 91usize];
const FN_102_GLOBALS: &[usize] = &[1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 38usize, 92usize, 91usize, 6usize, 12usize, 18usize];
const FN_103_GLOBALS: &[usize] = &[1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 4usize, 91usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 91usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 91usize];
const FN_106_CALLEES: &[usize] = &[0usize, 131usize];
const FN_107_CALLEES: &[usize] = &[0usize, 131usize];
const FN_108_CALLEES: &[usize] = &[0usize, 3usize, 13usize, 11usize, 8usize];
const FN_109_CALLEES: &[usize] = &[0usize, 42usize, 92usize];
const FN_110_CALLEES: &[usize] = &[0usize, 42usize];
const FN_111_CALLEES: &[usize] = &[0usize, 42usize, 92usize];
const FN_112_CALLEES: &[usize] = &[0usize, 31usize, 6usize, 30usize];
const FN_113_CALLEES: &[usize] = &[0usize, 31usize, 7usize, 30usize];
const FN_114_CALLEES: &[usize] = &[0usize, 31usize, 8usize, 30usize];
const FN_115_GLOBALS: &[usize] = &[16usize];
const FN_115_CALLEES: &[usize] = &[0usize, 47usize];
const FN_116_GLOBALS: &[usize] = &[8usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 31usize, 7usize];
const FN_117_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_117_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 43usize];
const FN_118_CALLEES: &[usize] = &[0usize, 46usize, 3usize, 11usize, 12usize, 6usize];
const FN_119_CALLEES: &[usize] = &[0usize, 47usize, 3usize, 11usize, 12usize, 6usize];
const FN_120_GLOBALS: &[usize] = &[16usize];
const FN_120_CALLEES: &[usize] = &[0usize, 131usize, 44usize, 11usize, 92usize, 8usize, 32usize, 132usize, 0usize, 3usize];
const FN_121_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_121_CALLEES: &[usize] = &[0usize, 131usize, 92usize];
const FN_122_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_122_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 91usize];
const FN_123_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_123_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 91usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 91usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 44usize, 26usize, 30usize, 32usize, 132usize, 43usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_126_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 44usize, 26usize, 30usize, 32usize, 43usize];
const FN_127_CALLEES: &[usize] = &[0usize, 57usize, 92usize, 32usize, 91usize, 46usize, 47usize];
const FN_128_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_129_CALLEES: &[usize] = &[0usize, 5usize, 91usize];
const FN_130_CALLEES: &[usize] = &[0usize, 7usize, 91usize];
const FN_131_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_132_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 31usize, 19usize, 30usize];
const FN_133_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_133_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 112usize, 3usize, 113usize, 0usize, 114usize, 1usize, 5usize, 2usize, 4usize];
const FN_134_CALLEES: &[usize] = &[0usize, 31usize, 9usize];
const FN_135_CALLEES: &[usize] = &[0usize, 31usize, 10usize];
const FN_136_CALLEES: &[usize] = &[0usize, 31usize, 11usize];
const FN_137_GLOBALS: &[usize] = &[19usize];
const FN_137_CALLEES: &[usize] = &[0usize, 131usize];
const FN_138_CALLEES: &[usize] = &[0usize, 45usize, 92usize];
const FN_139_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_140_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_141_CALLEES: &[usize] = &[0usize, 55usize, 92usize];
const FN_142_CALLEES: &[usize] = &[0usize, 56usize, 92usize];
const FN_143_CALLEES: &[usize] = &[0usize, 52usize, 92usize, 57usize];
const FN_144_CALLEES: &[usize] = &[0usize, 57usize, 92usize];
const FN_145_CALLEES: &[usize] = &[0usize, 58usize, 92usize];
const FN_146_CALLEES: &[usize] = &[0usize, 62usize, 92usize];
const FN_147_CALLEES: &[usize] = &[0usize, 63usize, 92usize];
const FN_148_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 10usize, 25usize, 112usize, 4usize, 0usize];
const FN_149_GLOBALS: &[usize] = &[21usize];
const FN_149_CALLEES: &[usize] = &[0usize, 52usize, 4usize, 4usize, 91usize];
const FN_150_CALLEES: &[usize] = &[0usize, 4usize, 4usize];
const FN_151_GLOBALS: &[usize] = &[21usize];
const FN_151_CALLEES: &[usize] = &[0usize, 4usize, 2usize, 10usize, 0usize, 112usize, 91usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 112usize, 91usize];
const FN_153_CALLEES: &[usize] = &[0usize, 96usize, 54usize];
const FN_154_CALLEES: &[usize] = &[0usize, 2usize, 10usize, 0usize, 91usize, 73usize];
const FN_155_CALLEES: &[usize] = &[0usize, 44usize, 56usize, 32usize, 73usize];
const FN_156_CALLEES: &[usize] = &[0usize, 11usize, 4usize, 1usize, 5usize, 73usize, 1usize];
const FN_157_CALLEES: &[usize] = &[0usize, 6usize, 6usize];
const FN_158_GLOBALS: &[usize] = &[8usize];
const FN_158_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 91usize, 25usize, 1usize, 1usize, 5usize, 0usize];
const FN_159_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_159_CALLEES: &[usize] = &[0usize, 91usize, 59usize];
const FN_160_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_160_CALLEES: &[usize] = &[0usize, 59usize, 92usize, 91usize, 0usize, 111usize, 36usize, 45usize];
const FN_161_GLOBALS: &[usize] = &[1usize];
const FN_161_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 2usize];
const FN_162_GLOBALS: &[usize] = &[1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 3usize];
const FN_163_GLOBALS: &[usize] = &[1usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 4usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 91usize, 38usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 91usize, 39usize];
const FN_166_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 4usize, 17usize, 2usize, 5usize, 8usize, 23usize, 1usize, 1usize, 2usize, 10usize, 1usize, 0usize, 7usize, 15usize, 95usize, 73usize];
const FN_167_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 10usize, 10usize, 25usize, 113usize, 130usize];
const FN_168_CALLEES: &[usize] = &[0usize, 132usize, 75usize, 97usize];
const FN_169_CALLEES: &[usize] = &[0usize, 133usize];
const FN_170_CALLEES: &[usize] = &[0usize, 133usize];
const FN_171_CALLEES: &[usize] = &[0usize, 76usize, 136usize];
const FN_172_CALLEES: &[usize] = &[0usize, 76usize, 137usize];
const FN_173_CALLEES: &[usize] = &[0usize, 76usize, 138usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize, 110usize];
const FN_175_GLOBALS: &[usize] = &[21usize];
const FN_175_CALLEES: &[usize] = &[0usize, 53usize, 92usize, 91usize];
const FN_176_CALLEES: &[usize] = &[0usize, 91usize];
const FN_177_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 4usize, 17usize, 8usize, 25usize, 1usize, 2usize, 10usize, 15usize, 0usize, 7usize, 95usize];
const FN_178_CALLEES: &[usize] = &[0usize, 4usize, 17usize, 8usize, 25usize, 1usize, 4usize, 9usize, 10usize, 10usize, 15usize, 95usize, 52usize];
const FN_179_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 91usize, 4usize, 26usize, 8usize, 25usize, 1usize, 23usize, 3usize, 2usize, 10usize, 1usize, 0usize, 95usize, 52usize];
const FN_180_GLOBALS: &[usize] = &[21usize];
const FN_180_CALLEES: &[usize] = &[0usize, 134usize, 83usize, 73usize, 75usize, 139usize, 138usize, 84usize];
const FN_181_CALLEES: &[usize] = &[0usize, 67usize, 86usize];
const FN_182_CALLEES: &[usize] = &[0usize, 132usize, 85usize, 73usize];
const FN_183_CALLEES: &[usize] = &[0usize, 4usize, 23usize, 129usize, 10usize, 10usize, 25usize, 130usize, 113usize];
const FN_184_CALLEES: &[usize] = &[0usize, 75usize, 136usize, 91usize, 139usize, 4usize, 4usize, 25usize, 1usize, 26usize, 10usize, 10usize, 1usize, 5usize, 8usize, 10usize, 1usize, 9usize, 95usize, 52usize, 4usize, 98usize, 114usize, 3usize, 0usize, 2usize, 140usize, 116usize, 5usize, 23usize, 141usize, 142usize, 89usize, 8usize, 9usize];
const FN_185_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_185_CALLEES: &[usize] = &[0usize, 53usize, 91usize, 90usize, 132usize, 73usize];
const FN_186_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 53usize, 91usize, 90usize, 73usize];
const FN_187_CALLEES: &[usize] = &[0usize, 92usize, 92usize, 68usize, 86usize, 91usize];
const FN_188_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 90usize, 73usize];
const FN_189_CALLEES: &[usize] = &[0usize];
const FN_190_CALLEES: &[usize] = &[0usize];
const FN_191_CALLEES: &[usize] = &[0usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_194_CALLEES: &[usize] = &[0usize, 91usize, 92usize];
const FN_195_CALLEES: &[usize] = &[0usize, 92usize, 92usize];
const FN_196_CALLEES: &[usize] = &[0usize, 92usize, 92usize];
const FN_197_CALLEES: &[usize] = &[0usize, 93usize, 92usize];
const FN_198_CALLEES: &[usize] = &[0usize, 24usize, 92usize, 88usize, 23usize];
const FN_199_CALLEES: &[usize] = &[0usize, 2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 0usize, 91usize];
const FN_202_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_203_CALLEES: &[usize] = &[0usize, 91usize];
const FN_204_CALLEES: &[usize] = &[0usize, 91usize];
const FN_205_CALLEES: &[usize] = &[0usize, 91usize];
const FN_206_CALLEES: &[usize] = &[0usize, 0usize, 91usize, 1usize, 0usize];
const FN_207_CALLEES: &[usize] = &[0usize, 91usize, 1usize];
const FN_208_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_209_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_210_CALLEES: &[usize] = &[0usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_212_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_213_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_214_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_215_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 91usize, 9usize, 10usize, 9usize, 11usize, 143usize, 13usize, 8usize, 5usize, 10usize, 27usize, 95usize];
const FN_218_CALLEES: &[usize] = &[0usize, 5usize, 4usize, 0usize, 91usize, 8usize, 144usize];
const FN_219_CALLEES: &[usize] = &[0usize, 9usize, 4usize, 8usize, 10usize, 13usize, 24usize, 2usize, 11usize, 0usize, 4usize, 95usize];
const FN_220_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 4usize, 8usize, 10usize, 14usize, 24usize, 39usize, 16usize, 4usize];
const FN_221_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 129usize, 4usize];
const FN_222_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 91usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 0usize, 91usize, 4usize, 2usize, 92usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize, 4usize, 4usize, 91usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 9usize, 0usize, 91usize, 2usize, 92usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 92usize, 129usize, 29usize, 7usize, 91usize];
const FN_227_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 24usize, 21usize, 129usize, 4usize, 1usize, 8usize, 19usize, 112usize, 16usize, 92usize, 4usize, 4usize, 14usize, 5usize, 95usize, 91usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 19usize, 112usize, 115usize, 119usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 10usize, 10usize, 14usize];
const FN_230_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 4usize, 20usize, 21usize, 112usize, 71usize, 91usize, 19usize, 0usize, 1usize, 8usize, 11usize, 2usize, 16usize, 92usize, 14usize, 95usize, 10usize];
const FN_231_CALLEES: &[usize] = &[0usize, 91usize, 145usize];
const FN_232_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize];
const FN_233_CALLEES: &[usize] = &[0usize, 115usize, 119usize, 112usize];
const FN_234_CALLEES: &[usize] = &[0usize, 112usize];
const FN_235_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 4usize, 112usize, 91usize, 1usize, 5usize, 92usize, 142usize, 0usize, 1usize, 0usize, 6usize, 4usize, 4usize, 9usize, 75usize, 14usize, 16usize, 14usize, 95usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 10usize, 8usize, 16usize, 2usize, 76usize, 77usize, 78usize, 5usize, 129usize, 71usize];
const FN_236_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 16usize, 92usize, 1usize, 4usize, 8usize, 24usize, 19usize, 112usize, 4usize, 91usize, 14usize, 9usize, 129usize, 15usize, 95usize, 2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 4usize, 112usize, 5usize, 92usize, 6usize, 14usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 9usize, 8usize, 4usize, 115usize, 119usize];
const FN_238_CALLEES: &[usize] = &[0usize, 0usize, 10usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 10usize];
const FN_239_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 91usize, 24usize, 19usize, 112usize, 4usize, 12usize, 74usize, 0usize, 16usize, 92usize, 8usize, 10usize, 9usize, 14usize, 95usize];
const FN_240_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 92usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 7usize, 8usize, 9usize, 14usize, 91usize, 14usize, 95usize, 3usize, 2usize, 8usize, 21usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 92usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 7usize, 8usize, 14usize, 9usize, 91usize, 14usize, 5usize, 4usize, 95usize, 71usize, 8usize, 15usize, 16usize];
const FN_242_CALLEES: &[usize] = &[0usize, 146usize, 4usize, 4usize];
const FN_243_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 146usize, 4usize, 91usize, 14usize];
const FN_244_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_245_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 146usize, 4usize, 91usize, 14usize];
const FN_246_CALLEES: &[usize] = &[0usize, 5usize, 8usize, 28usize, 125usize, 112usize, 4usize, 91usize, 8usize, 144usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 125usize, 112usize, 91usize];
const FN_248_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 24usize, 91usize];
const FN_249_CALLEES: &[usize] = &[0usize, 3usize, 112usize, 6usize, 1usize, 24usize, 0usize, 4usize, 2usize, 0usize];
const FN_250_CALLEES: &[usize] = &[0usize, 125usize, 2usize, 1usize, 0usize, 24usize, 4usize, 8usize, 10usize, 4usize, 127usize, 147usize, 148usize, 149usize, 0usize];
const FN_251_CALLEES: &[usize] = &[0usize, 125usize, 3usize, 0usize, 1usize, 0usize, 2usize, 24usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 1usize, 4usize, 0usize];
const FN_252_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 146usize, 10usize, 91usize, 4usize, 92usize, 112usize, 145usize, 148usize, 150usize, 143usize];
const FN_253_CALLEES: &[usize] = &[0usize, 148usize, 72usize, 147usize, 4usize, 16usize, 125usize, 14usize, 95usize, 91usize, 92usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 4usize, 72usize, 24usize, 127usize, 129usize, 7usize, 8usize, 92usize, 4usize];
const FN_255_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 4usize, 92usize, 4usize];
const FN_256_CALLEES: &[usize] = &[0usize, 125usize, 147usize, 148usize, 149usize, 2usize, 1usize, 1usize, 5usize, 1usize];
const FN_257_CALLEES: &[usize] = &[0usize, 4usize];
const FN_258_CALLEES: &[usize] = &[0usize, 20usize, 91usize, 151usize, 0usize, 11usize, 2usize, 19usize, 125usize, 24usize, 9usize, 95usize];
const FN_259_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 1usize, 5usize, 91usize, 0usize, 4usize];
const FN_260_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 16usize, 8usize, 24usize, 10usize, 145usize, 92usize, 4usize, 17usize, 14usize, 91usize, 72usize, 95usize, 10usize, 112usize, 146usize, 4usize, 1usize, 125usize, 5usize, 0usize, 1usize, 129usize, 28usize, 6usize, 7usize, 152usize, 5usize, 8usize, 144usize, 89usize, 29usize, 30usize, 2usize, 16usize];
const FN_261_CALLEES: &[usize] = &[0usize, 147usize, 148usize];
const FN_262_CALLEES: &[usize] = &[0usize, 147usize, 148usize];
const FN_263_CALLEES: &[usize] = &[0usize, 125usize];
const FN_264_CALLEES: &[usize] = &[0usize, 153usize, 125usize, 4usize, 4usize, 24usize, 81usize, 92usize, 147usize, 148usize];
const FN_265_CALLEES: &[usize] = &[0usize, 125usize, 153usize];
const FN_266_CALLEES: &[usize] = &[0usize, 125usize, 153usize];
const FN_267_CALLEES: &[usize] = &[0usize, 146usize, 4usize, 10usize, 10usize, 24usize, 145usize, 112usize, 125usize, 1usize];
const FN_268_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 106usize, 92usize, 4usize];
const FN_269_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 146usize, 4usize, 108usize, 92usize, 10usize, 91usize, 4usize, 10usize, 10usize, 145usize, 72usize, 112usize, 117usize, 125usize, 1usize, 129usize];
const FN_270_CALLEES: &[usize] = &[0usize, 112usize, 72usize];
const FN_271_CALLEES: &[usize] = &[0usize, 125usize, 72usize, 116usize, 83usize, 103usize, 24usize, 1usize, 4usize, 16usize, 14usize, 95usize, 91usize, 1usize, 2usize, 147usize, 148usize, 1usize, 154usize, 10usize, 107usize, 112usize, 115usize, 119usize, 82usize, 80usize, 105usize, 0usize, 127usize, 145usize, 129usize, 4usize];
const FN_272_CALLEES: &[usize] = &[0usize, 125usize];
const FN_273_CALLEES: &[usize] = &[0usize, 125usize];
const FN_274_CALLEES: &[usize] = &[0usize, 125usize, 0usize, 0usize, 16usize];
const FN_275_CALLEES: &[usize] = &[0usize, 84usize, 0usize, 0usize, 16usize];
const FN_276_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 84usize, 0usize, 2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_282_CALLEES: &[usize] = &[0usize, 148usize, 125usize, 147usize, 92usize];
const FN_283_CALLEES: &[usize] = &[0usize, 116usize, 129usize, 112usize, 74usize, 1usize, 0usize, 3usize, 2usize, 1usize, 0usize, 29usize, 92usize, 0usize, 3usize, 7usize, 2usize, 0usize, 4usize, 10usize, 0usize, 16usize];
const FN_284_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 105usize, 0usize, 148usize, 1usize, 84usize, 2usize, 0usize, 73usize, 6usize, 82usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_285_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 112usize, 1usize, 115usize, 119usize, 148usize, 0usize, 73usize, 84usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_286_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize, 1usize, 0usize, 3usize, 125usize, 73usize, 0usize, 6usize, 148usize, 0usize, 114usize, 1usize, 4usize, 0usize, 0usize, 0usize, 84usize, 2usize, 82usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 85usize, 24usize, 1usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 73usize, 1usize, 0usize, 6usize, 92usize, 112usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 24usize, 0usize];
const FN_288_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_289_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_290_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 153usize, 1usize, 4usize, 1usize, 0usize, 6usize, 12usize, 0usize, 91usize, 154usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 125usize, 129usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 1usize, 24usize, 1usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 4usize, 7usize, 6usize, 91usize, 5usize, 2usize, 16usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 112usize, 145usize, 0usize, 154usize, 1usize, 0usize, 0usize, 0usize, 0usize, 127usize, 7usize, 19usize, 92usize, 1usize, 86usize, 0usize, 6usize, 1usize, 73usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 5usize, 0usize, 1usize, 10usize];
const FN_292_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 1usize, 3usize, 5usize, 0usize, 6usize, 4usize, 16usize, 91usize, 14usize, 10usize, 72usize, 0usize, 95usize];
const FN_293_CALLEES: &[usize] = &[0usize, 16usize, 14usize, 112usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 72usize, 91usize, 1usize, 0usize, 4usize, 14usize, 95usize, 8usize, 24usize, 2usize, 4usize, 8usize, 145usize, 7usize, 4usize, 16usize];
const FN_294_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 16usize, 8usize, 24usize, 19usize, 112usize, 18usize, 14usize, 19usize, 95usize];
const FN_295_CALLEES: &[usize] = &[0usize, 87usize, 92usize, 79usize, 4usize, 16usize, 8usize, 24usize, 1usize, 1usize, 16usize, 4usize, 95usize];
const FN_296_CALLEES: &[usize] = &[0usize, 125usize, 24usize, 91usize, 72usize, 92usize, 1usize];
const FN_297_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_298_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 1usize, 12usize, 0usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 16usize, 10usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 9usize, 4usize, 92usize, 6usize, 5usize, 4usize, 10usize, 10usize, 0usize, 91usize, 0usize, 14usize, 1usize, 95usize];
const FN_300_CALLEES: &[usize] = &[0usize, 125usize, 1usize, 24usize, 91usize, 145usize, 72usize, 4usize, 16usize, 14usize, 95usize];
const FN_301_CALLEES: &[usize] = &[0usize, 91usize, 4usize, 8usize, 10usize, 4usize, 22usize, 147usize, 148usize, 143usize, 127usize];
const FN_302_CALLEES: &[usize] = &[0usize, 70usize];
const FN_303_CALLEES: &[usize] = &[91usize];
const FN_317_CALLEES: &[usize] = &[4usize];
const FN_349_CALLEES: &[usize] = &[91usize];
const FN_364_CALLEES: &[usize] = &[91usize];
const FN_365_CALLEES: &[usize] = &[91usize];
const FN_366_CALLEES: &[usize] = &[91usize];
const FN_367_CALLEES: &[usize] = &[91usize];
const FN_370_CALLEES: &[usize] = &[91usize];
const FN_380_CALLEES: &[usize] = &[4usize];
const FN_387_CALLEES: &[usize] = &[91usize];
const FN_390_CALLEES: &[usize] = &[134usize, 135usize];
const FN_396_CALLEES: &[usize] = &[91usize];
const FN_406_CALLEES: &[usize] = &[91usize];
const FN_408_CALLEES: &[usize] = &[4usize];
const FN_414_CALLEES: &[usize] = &[91usize];
const FN_415_CALLEES: &[usize] = &[91usize];
const FN_416_CALLEES: &[usize] = &[91usize];
const FN_417_CALLEES: &[usize] = &[91usize];
const FN_418_CALLEES: &[usize] = &[91usize];
const FN_419_CALLEES: &[usize] = &[153usize];
const FN_420_CALLEES: &[usize] = &[125usize, 112usize, 152usize];
const FN_424_CALLEES: &[usize] = &[91usize];
const FN_426_CALLEES: &[usize] = &[91usize];
const FN_427_CALLEES: &[usize] = &[91usize];
const FN_428_CALLEES: &[usize] = &[0usize, 91usize, 90usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_77db9a92ff7a, step: None, globals: &[], callees: FN_287_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d1dfbfd0ecd5, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25_step), globals: &[], callees: FN_290_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_287f257ed76c, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_287f257ed76c_step), globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_b3ffe5ce6c8f, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0_step), globals: &[], callees: FN_292_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_205_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_3f11a748481b, step: None, globals: &[], callees: FN_291_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e0834b204aaf, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f0416da1b6ea, step: None, globals: &[], callees: FN_251_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8_step), globals: &[], callees: FN_249_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_65ed39f8da35, step: None, globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2_step), globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9_step), globals: &[], callees: FN_280_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797_step), globals: &[], callees: FN_279_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149_step), globals: &[], callees: FN_244_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cfb1f76c67ae, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_b27bc469d0b4, step: None, globals: &[], callees: FN_269_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e091749f15a8, step: None, globals: &[], callees: FN_243_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_fd90bfcb4b9a, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419_step), globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_558dddc37a4a, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_040a982d1fab, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_040a982d1fab_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c41548ff9f0a, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9_step), globals: &[], callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_94f39cbba021, step: None, globals: &[], callees: FN_298_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2575dab4464c, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_bf20c03f463a, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9552ca735322, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_b6d4ada8fbbe, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1c77fda7c66b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3_step), globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c_step), globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a_step), globals: &[], callees: FN_277_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_4bde2032203a, step: None, globals: &[], callees: FN_216_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057_step), globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_aed1277777ab, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65771b00fae0, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c06aa065d7fb, step: None, globals: &[], callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e20e58a9b56e, step: None, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff_step), globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_376a2c9a1981, step: None, globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5c247a65eb22, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2157b05d0cf5, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a88477485f0e, step: None, globals: &[], callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d3479f39fe98, step: None, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_35f6dd36a552, step: None, globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_e633140ffeba, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_acba832c74f2, step: None, globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a_step), globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_364b1dbaee10, step: None, globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_544a7d6baff6, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_017a9975513b, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f_step), globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635_step), globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697_step), globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8b65e7f8efcf, step: None, globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_05d695297584, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e43f43288c7a, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0cc895eb398f, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cc9f3ba29873, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_154f40bc80cb, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_81aaf577d58e, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_4e9d26accd13, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_6816ad7743d7, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_110ac9dd893f, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_1f000cdf9108, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_8a167f8d9f8a, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2cdce2d07fd3, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3b12fc430d05, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e14bccc43fda, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2bb9498651a4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_09fe1e6a6bcf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0f1d4d9c6614, step: None, globals: &[], callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_01e089db3564, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4ee73c7c3de5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a0ddc7cfae8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cbd30f314254, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1d94e8ff43de, step: None, globals: &[], callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_875f59036c9b, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2769c1b37d92, step: None, globals: &[], callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_d496764a35f5, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_097fdb4aa362, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535_step), globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e33a42c42d92, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_4ac91d9c5a03, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_28b83e2c20f4, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab_step), globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_418_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e696b6c06c6f, step: None, globals: &[], callees: FN_221_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_14c9154da46c, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a78a7a894ab1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2dfdce0dec87, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_08da0b621310, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4fb2f5731acb, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2df7788a6161, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_874dd732753d, step: None, globals: &[], callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_538c9d59abd0, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8a66666b8c44, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_544186fccd95, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_992fae33d9ea, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_483a6e4d9e24, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee7e74da04d2, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cf3c25165537, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_83b08e2eee60, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e2f4a4ef16a6, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2f2daf28f1f3, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_48759f4dffc7, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_7402e46ed610, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9bf89b6bf414, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3dea3a5e3b79, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7b8a4b8d2d83, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5d068ec32d21, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b2cc7dbce0a7, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_03890dcff509, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff_step), globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3794284d0240, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e96ea9dc193f, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_414_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f3b2432207b6, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_628a91205acb, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65d9fe9a59f8, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6b4a44e24877, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69644f3d49cb, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6ba7aca443fe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0beae9795c32, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ccbf178e4e30, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d511783b9e7e, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_04249f4a045a, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_eebab286deb8, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb00f38725f0, step: None, globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_320175889d27, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3a1d7e4c52ec, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_dd8cba544858, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e818defb9d7c, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_99ed01acf87b, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b00d8845b39a, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43be9eb84c8c, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23_step), globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b_step), globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_670a7cc0317f, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f7ade99a13ff, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_1aa85230c927, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3ac861ef9474, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf84e007e359, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6a2528be13, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f_step), globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699_step), globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f0c4f145627, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1fa6376f396a, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c_step), globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cbcfba845ae5, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84_step), globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_137a76fa0ea3, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_935263223d9f, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7009760eafe7, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3a0a15a3913f, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_384c1748e79f, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_90e10156fd55, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_341437f1b216, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_05a03e4d82db, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_55c2957ccbd2, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4c073ba0967, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27_step), globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_35556499b013, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d6afb4ea3629, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c2585e44e9b1, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8b0f21141b6f, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_176f5cca0f71, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d31648c695b2, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b0d149022f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1bd693fbca57, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2e094e29f669, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f89cc13f486e, step: None, globals: &[], callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b5f67b4d34f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_650d2dcfa171, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0109d1e70e2e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0f5ba994fe97, step: None, globals: &[], callees: FN_259_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_db654497aa66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3273f57b5dbb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_39d533c81bb8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_30250a46708a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_16cfe89e68ec, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_88306156d19e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_911072cb2118, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_73858123711b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_426_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7f921a2e0bae, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471_step), globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c7facfd4f1b, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f79c1b16319d, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a_step), globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f8ad94c0c56e, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a2cbc6a6adf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7b290094a1d0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a63145a4e81, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_417_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6ded545170db, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f_step), globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22_step), globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_428_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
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
    (2229905u128, [0x5e, 0x94, 0xa6, 0x54, 0xba, 0xdc, 0xd6, 0x64, 0x9a, 0x51, 0x5d, 0xb4, 0x07, 0x41, 0xb8, 0xf5, 0x31, 0xad, 0x09, 0x72, 0x0c, 0x3b, 0x86, 0x1c, 0x0d, 0xa1, 0xc5, 0x89, 0xf8, 0x21, 0x82, 0x29]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_84192/f1681@l8589988384",
    accounting_version: 2u32,
    wasm_sha256: [0xcd, 0xdc, 0x5e, 0x6e, 0xdc, 0x78, 0xb4, 0x98, 0x8d, 0x4b, 0x73, 0x09, 0x37, 0x57, 0xfc, 0x0c, 0x2c, 0xf0, 0x6e, 0x57, 0x75, 0xca, 0x29, 0x2a, 0x7b, 0x43, 0x47, 0xbf, 0xfa, 0x63, 0x16, 0x08],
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
    let g24: i32 = 256i32;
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
    vm.heap_ptr = g24;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23];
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
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 3usize, host);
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

