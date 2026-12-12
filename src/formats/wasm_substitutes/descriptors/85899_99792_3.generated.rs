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

//! Generated native Rust WebAssembly substitute descriptors `85899_99792_3`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 2usize, 1usize];
const FN_0_CALLEES: &[usize] = &[170usize];
const FN_1_GLOBALS: &[usize] = &[3usize, 2usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize];
const FN_1_CALLEES: &[usize] = &[170usize];
const FN_2_GLOBALS: &[usize] = &[2usize];
const FN_2_CALLEES: &[usize] = &[0usize, 170usize];
const FN_3_GLOBALS: &[usize] = &[2usize];
const FN_3_CALLEES: &[usize] = &[0usize, 170usize];
const FN_4_GLOBALS: &[usize] = &[2usize];
const FN_4_CALLEES: &[usize] = &[0usize, 170usize];
const FN_5_GLOBALS: &[usize] = &[2usize];
const FN_5_CALLEES: &[usize] = &[0usize, 170usize];
const FN_6_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_6_CALLEES: &[usize] = &[0usize, 170usize];
const FN_7_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_7_CALLEES: &[usize] = &[0usize, 8usize, 170usize];
const FN_8_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_8_CALLEES: &[usize] = &[0usize, 9usize, 170usize];
const FN_9_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_9_CALLEES: &[usize] = &[0usize, 0usize, 170usize];
const FN_10_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_10_CALLEES: &[usize] = &[0usize, 10usize, 170usize];
const FN_11_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_11_CALLEES: &[usize] = &[0usize, 1usize, 170usize];
const FN_12_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_12_CALLEES: &[usize] = &[0usize, 5usize, 170usize];
const FN_13_GLOBALS: &[usize] = &[2usize];
const FN_13_CALLEES: &[usize] = &[0usize, 153usize];
const FN_14_GLOBALS: &[usize] = &[2usize];
const FN_14_CALLEES: &[usize] = &[0usize, 153usize];
const FN_15_GLOBALS: &[usize] = &[2usize];
const FN_15_CALLEES: &[usize] = &[0usize];
const FN_16_GLOBALS: &[usize] = &[2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_GLOBALS: &[usize] = &[2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_GLOBALS: &[usize] = &[2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 2usize];
const FN_19_GLOBALS: &[usize] = &[2usize];
const FN_19_CALLEES: &[usize] = &[0usize, 170usize];
const FN_20_GLOBALS: &[usize] = &[2usize];
const FN_20_CALLEES: &[usize] = &[0usize, 170usize];
const FN_21_GLOBALS: &[usize] = &[2usize];
const FN_21_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 170usize];
const FN_22_GLOBALS: &[usize] = &[2usize];
const FN_22_CALLEES: &[usize] = &[0usize, 1usize, 170usize];
const FN_23_GLOBALS: &[usize] = &[2usize];
const FN_23_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_24_GLOBALS: &[usize] = &[2usize];
const FN_24_CALLEES: &[usize] = &[0usize, 5usize];
const FN_25_GLOBALS: &[usize] = &[2usize];
const FN_25_CALLEES: &[usize] = &[0usize, 1usize];
const FN_26_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_26_CALLEES: &[usize] = &[0usize, 153usize];
const FN_27_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_27_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 170usize];
const FN_28_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_28_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 170usize];
const FN_29_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_29_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 170usize];
const FN_30_GLOBALS: &[usize] = &[2usize];
const FN_30_CALLEES: &[usize] = &[0usize, 170usize];
const FN_31_GLOBALS: &[usize] = &[2usize];
const FN_31_CALLEES: &[usize] = &[0usize, 170usize];
const FN_32_GLOBALS: &[usize] = &[2usize];
const FN_32_CALLEES: &[usize] = &[0usize, 170usize];
const FN_33_GLOBALS: &[usize] = &[2usize];
const FN_33_CALLEES: &[usize] = &[0usize, 170usize];
const FN_34_GLOBALS: &[usize] = &[2usize];
const FN_34_CALLEES: &[usize] = &[0usize, 1usize, 154usize, 0usize, 170usize];
const FN_35_GLOBALS: &[usize] = &[2usize];
const FN_35_CALLEES: &[usize] = &[0usize, 0usize, 154usize, 1usize, 170usize];
const FN_36_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_36_CALLEES: &[usize] = &[0usize, 170usize, 19usize];
const FN_37_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_37_CALLEES: &[usize] = &[0usize, 170usize, 20usize];
const FN_38_GLOBALS: &[usize] = &[2usize];
const FN_38_CALLEES: &[usize] = &[0usize, 19usize, 154usize, 20usize, 17usize];
const FN_39_GLOBALS: &[usize] = &[2usize];
const FN_39_CALLEES: &[usize] = &[0usize, 20usize, 154usize, 19usize, 17usize];
const FN_40_GLOBALS: &[usize] = &[2usize];
const FN_40_CALLEES: &[usize] = &[0usize, 155usize];
const FN_41_GLOBALS: &[usize] = &[2usize];
const FN_41_CALLEES: &[usize] = &[0usize, 155usize];
const FN_42_GLOBALS: &[usize] = &[2usize];
const FN_42_CALLEES: &[usize] = &[0usize, 155usize];
const FN_43_GLOBALS: &[usize] = &[2usize];
const FN_43_CALLEES: &[usize] = &[0usize, 0usize, 154usize];
const FN_44_GLOBALS: &[usize] = &[2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 1usize, 170usize, 154usize];
const FN_45_GLOBALS: &[usize] = &[2usize, 11usize, 5usize];
const FN_45_CALLEES: &[usize] = &[0usize, 153usize, 170usize, 2usize, 171usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 156usize];
const FN_46_GLOBALS: &[usize] = &[2usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 170usize];
const FN_47_GLOBALS: &[usize] = &[2usize];
const FN_47_CALLEES: &[usize] = &[0usize, 26usize, 170usize];
const FN_48_GLOBALS: &[usize] = &[2usize];
const FN_48_CALLEES: &[usize] = &[0usize, 13usize];
const FN_49_GLOBALS: &[usize] = &[2usize];
const FN_49_CALLEES: &[usize] = &[0usize, 14usize];
const FN_50_GLOBALS: &[usize] = &[2usize];
const FN_50_CALLEES: &[usize] = &[0usize, 15usize];
const FN_51_GLOBALS: &[usize] = &[2usize];
const FN_51_CALLEES: &[usize] = &[0usize, 27usize];
const FN_52_GLOBALS: &[usize] = &[2usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_GLOBALS: &[usize] = &[2usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_GLOBALS: &[usize] = &[2usize];
const FN_54_CALLEES: &[usize] = &[0usize, 28usize];
const FN_55_GLOBALS: &[usize] = &[2usize];
const FN_55_CALLEES: &[usize] = &[0usize, 21usize];
const FN_56_GLOBALS: &[usize] = &[2usize];
const FN_56_CALLEES: &[usize] = &[0usize, 22usize];
const FN_57_GLOBALS: &[usize] = &[2usize];
const FN_57_CALLEES: &[usize] = &[0usize];
const FN_58_GLOBALS: &[usize] = &[2usize];
const FN_58_CALLEES: &[usize] = &[0usize, 170usize];
const FN_59_GLOBALS: &[usize] = &[2usize];
const FN_59_CALLEES: &[usize] = &[0usize, 170usize];
const FN_60_GLOBALS: &[usize] = &[2usize];
const FN_60_CALLEES: &[usize] = &[0usize, 0usize];
const FN_61_GLOBALS: &[usize] = &[2usize];
const FN_61_CALLEES: &[usize] = &[0usize];
const FN_62_GLOBALS: &[usize] = &[2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 170usize];
const FN_63_GLOBALS: &[usize] = &[2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 2usize];
const FN_64_GLOBALS: &[usize] = &[2usize];
const FN_64_CALLEES: &[usize] = &[0usize, 170usize];
const FN_65_GLOBALS: &[usize] = &[2usize];
const FN_65_CALLEES: &[usize] = &[0usize, 170usize];
const FN_66_GLOBALS: &[usize] = &[2usize];
const FN_66_CALLEES: &[usize] = &[0usize, 170usize];
const FN_67_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_67_CALLEES: &[usize] = &[0usize, 13usize, 170usize];
const FN_68_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 15usize, 170usize, 14usize];
const FN_69_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_69_CALLEES: &[usize] = &[0usize, 170usize];
const FN_70_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_70_CALLEES: &[usize] = &[0usize, 21usize, 170usize, 11usize];
const FN_71_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_71_CALLEES: &[usize] = &[0usize, 170usize];
const FN_72_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_72_CALLEES: &[usize] = &[0usize, 8usize, 170usize];
const FN_73_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_73_CALLEES: &[usize] = &[0usize, 9usize, 170usize];
const FN_74_GLOBALS: &[usize] = &[2usize];
const FN_74_CALLEES: &[usize] = &[0usize, 157usize];
const FN_75_GLOBALS: &[usize] = &[2usize];
const FN_75_CALLEES: &[usize] = &[0usize, 157usize];
const FN_76_GLOBALS: &[usize] = &[2usize];
const FN_76_CALLEES: &[usize] = &[0usize];
const FN_77_GLOBALS: &[usize] = &[2usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_GLOBALS: &[usize] = &[2usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_GLOBALS: &[usize] = &[2usize];
const FN_79_CALLEES: &[usize] = &[0usize, 40usize];
const FN_80_GLOBALS: &[usize] = &[2usize];
const FN_80_CALLEES: &[usize] = &[0usize, 14usize, 6usize, 13usize];
const FN_81_GLOBALS: &[usize] = &[2usize];
const FN_81_CALLEES: &[usize] = &[0usize, 14usize, 7usize, 13usize];
const FN_82_GLOBALS: &[usize] = &[2usize];
const FN_82_CALLEES: &[usize] = &[0usize, 14usize, 8usize, 13usize];
const FN_83_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_83_CALLEES: &[usize] = &[0usize, 45usize];
const FN_84_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_84_CALLEES: &[usize] = &[0usize, 15usize, 14usize, 7usize];
const FN_85_GLOBALS: &[usize] = &[2usize, 21usize, 18usize, 4usize];
const FN_85_CALLEES: &[usize] = &[0usize, 157usize, 170usize, 26usize];
const FN_86_GLOBALS: &[usize] = &[2usize];
const FN_86_CALLEES: &[usize] = &[0usize, 44usize];
const FN_87_GLOBALS: &[usize] = &[2usize];
const FN_87_CALLEES: &[usize] = &[0usize, 45usize];
const FN_88_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_88_CALLEES: &[usize] = &[0usize, 157usize, 27usize, 11usize, 8usize, 15usize, 0usize, 3usize];
const FN_89_GLOBALS: &[usize] = &[2usize, 18usize, 21usize, 20usize];
const FN_89_CALLEES: &[usize] = &[0usize, 157usize];
const FN_90_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_90_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 170usize];
const FN_91_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_91_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 170usize];
const FN_92_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_92_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 170usize];
const FN_93_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize, 4usize];
const FN_93_CALLEES: &[usize] = &[0usize, 157usize, 170usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_94_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize];
const FN_94_CALLEES: &[usize] = &[0usize, 157usize, 170usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_95_GLOBALS: &[usize] = &[2usize];
const FN_95_CALLEES: &[usize] = &[0usize, 55usize, 15usize, 170usize, 44usize, 45usize];
const FN_96_GLOBALS: &[usize] = &[2usize];
const FN_96_CALLEES: &[usize] = &[0usize, 170usize];
const FN_97_GLOBALS: &[usize] = &[2usize];
const FN_97_CALLEES: &[usize] = &[0usize, 170usize];
const FN_98_GLOBALS: &[usize] = &[2usize];
const FN_98_CALLEES: &[usize] = &[0usize, 170usize];
const FN_99_GLOBALS: &[usize] = &[2usize];
const FN_99_CALLEES: &[usize] = &[0usize, 170usize];
const FN_100_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_100_CALLEES: &[usize] = &[0usize, 170usize, 14usize, 19usize, 13usize];
const FN_101_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_101_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 154usize, 1usize, 2usize];
const FN_102_GLOBALS: &[usize] = &[2usize];
const FN_102_CALLEES: &[usize] = &[0usize, 14usize, 10usize];
const FN_103_GLOBALS: &[usize] = &[2usize];
const FN_103_CALLEES: &[usize] = &[0usize, 14usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[2usize];
const FN_104_CALLEES: &[usize] = &[0usize, 14usize, 12usize];
const FN_105_GLOBALS: &[usize] = &[2usize, 21usize];
const FN_105_CALLEES: &[usize] = &[0usize, 157usize];
const FN_106_GLOBALS: &[usize] = &[2usize];
const FN_106_CALLEES: &[usize] = &[0usize, 28usize];
const FN_107_GLOBALS: &[usize] = &[2usize];
const FN_107_CALLEES: &[usize] = &[0usize, 51usize];
const FN_108_GLOBALS: &[usize] = &[2usize];
const FN_108_CALLEES: &[usize] = &[0usize, 52usize];
const FN_109_GLOBALS: &[usize] = &[2usize];
const FN_109_CALLEES: &[usize] = &[0usize, 53usize];
const FN_110_GLOBALS: &[usize] = &[2usize];
const FN_110_CALLEES: &[usize] = &[0usize, 54usize];
const FN_111_GLOBALS: &[usize] = &[2usize];
const FN_111_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_112_GLOBALS: &[usize] = &[2usize];
const FN_112_CALLEES: &[usize] = &[0usize, 55usize];
const FN_113_GLOBALS: &[usize] = &[2usize];
const FN_113_CALLEES: &[usize] = &[0usize, 56usize];
const FN_114_GLOBALS: &[usize] = &[2usize];
const FN_114_CALLEES: &[usize] = &[0usize, 60usize];
const FN_115_GLOBALS: &[usize] = &[2usize];
const FN_115_CALLEES: &[usize] = &[0usize, 61usize];
const FN_116_GLOBALS: &[usize] = &[2usize];
const FN_116_CALLEES: &[usize] = &[0usize, 2usize, 22usize, 9usize];
const FN_117_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_117_CALLEES: &[usize] = &[0usize, 35usize, 170usize];
const FN_118_GLOBALS: &[usize] = &[2usize];
const FN_118_CALLEES: &[usize] = &[0usize];
const FN_119_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_119_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 170usize];
const FN_120_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_120_CALLEES: &[usize] = &[0usize, 170usize];
const FN_121_GLOBALS: &[usize] = &[2usize];
const FN_121_CALLEES: &[usize] = &[0usize, 37usize];
const FN_122_GLOBALS: &[usize] = &[2usize];
const FN_122_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 170usize, 71usize];
const FN_123_GLOBALS: &[usize] = &[2usize];
const FN_123_CALLEES: &[usize] = &[0usize, 27usize, 39usize, 15usize, 71usize];
const FN_124_GLOBALS: &[usize] = &[2usize];
const FN_124_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_125_GLOBALS: &[usize] = &[2usize];
const FN_125_CALLEES: &[usize] = &[0usize, 5usize];
const FN_126_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_126_CALLEES: &[usize] = &[0usize, 170usize, 22usize, 1usize, 0usize];
const FN_127_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_127_CALLEES: &[usize] = &[0usize, 170usize, 42usize];
const FN_128_GLOBALS: &[usize] = &[2usize, 18usize, 4usize, 21usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 170usize, 0usize, 153usize, 19usize, 28usize];
const FN_129_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_129_CALLEES: &[usize] = &[0usize, 43usize, 170usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_130_CALLEES: &[usize] = &[0usize, 43usize, 170usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 170usize, 5usize];
const FN_132_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_132_CALLEES: &[usize] = &[0usize, 44usize, 170usize, 21usize];
const FN_133_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_133_CALLEES: &[usize] = &[0usize, 44usize, 170usize, 22usize];
const FN_134_GLOBALS: &[usize] = &[2usize];
const FN_134_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 1usize, 8usize, 0usize, 0usize, 1usize, 172usize, 71usize];
const FN_135_GLOBALS: &[usize] = &[2usize];
const FN_135_CALLEES: &[usize] = &[0usize, 2usize, 22usize];
const FN_136_GLOBALS: &[usize] = &[2usize];
const FN_136_CALLEES: &[usize] = &[0usize, 73usize, 173usize];
const FN_137_GLOBALS: &[usize] = &[2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 158usize];
const FN_138_GLOBALS: &[usize] = &[2usize];
const FN_138_CALLEES: &[usize] = &[0usize, 158usize];
const FN_139_GLOBALS: &[usize] = &[2usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_GLOBALS: &[usize] = &[2usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_GLOBALS: &[usize] = &[2usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[2usize];
const FN_142_CALLEES: &[usize] = &[0usize, 74usize];
const FN_143_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_143_CALLEES: &[usize] = &[0usize, 36usize, 170usize];
const FN_144_GLOBALS: &[usize] = &[2usize];
const FN_144_CALLEES: &[usize] = &[0usize, 170usize];
const FN_145_GLOBALS: &[usize] = &[2usize];
const FN_145_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 22usize, 8usize, 1usize, 0usize, 172usize];
const FN_146_GLOBALS: &[usize] = &[2usize];
const FN_146_CALLEES: &[usize] = &[0usize, 12usize, 22usize, 1usize, 2usize, 8usize, 1usize, 172usize, 35usize];
const FN_147_GLOBALS: &[usize] = &[2usize];
const FN_147_CALLEES: &[usize] = &[0usize, 170usize, 1usize, 24usize, 22usize, 23usize, 0usize, 8usize, 0usize, 0usize, 172usize, 35usize];
const FN_148_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_148_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_149_GLOBALS: &[usize] = &[2usize];
const FN_149_CALLEES: &[usize] = &[0usize, 50usize, 84usize];
const FN_150_GLOBALS: &[usize] = &[2usize];
const FN_150_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_151_GLOBALS: &[usize] = &[2usize];
const FN_151_CALLEES: &[usize] = &[0usize, 23usize, 2usize, 22usize];
const FN_152_GLOBALS: &[usize] = &[2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 73usize, 170usize, 22usize, 24usize, 2usize, 1usize, 8usize, 0usize, 172usize, 35usize, 1usize, 154usize, 0usize, 0usize, 160usize, 23usize, 161usize, 87usize];
const FN_153_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_153_CALLEES: &[usize] = &[0usize, 36usize, 170usize, 88usize, 71usize];
const FN_154_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_154_CALLEES: &[usize] = &[0usize, 36usize, 170usize, 88usize, 71usize];
const FN_155_GLOBALS: &[usize] = &[2usize];
const FN_155_CALLEES: &[usize] = &[0usize, 90usize, 51usize, 84usize, 170usize];
const FN_156_GLOBALS: &[usize] = &[2usize];
const FN_156_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_157_GLOBALS: &[usize] = &[2usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_GLOBALS: &[usize] = &[2usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_GLOBALS: &[usize] = &[2usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_GLOBALS: &[usize] = &[2usize];
const FN_160_CALLEES: &[usize] = &[0usize];
const FN_161_GLOBALS: &[usize] = &[2usize];
const FN_161_CALLEES: &[usize] = &[0usize, 36usize];
const FN_162_GLOBALS: &[usize] = &[2usize];
const FN_162_CALLEES: &[usize] = &[0usize, 89usize];
const FN_163_GLOBALS: &[usize] = &[2usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_GLOBALS: &[usize] = &[2usize];
const FN_164_CALLEES: &[usize] = &[0usize, 90usize];
const FN_165_GLOBALS: &[usize] = &[2usize];
const FN_165_CALLEES: &[usize] = &[0usize, 91usize];
const FN_166_GLOBALS: &[usize] = &[2usize];
const FN_166_CALLEES: &[usize] = &[0usize, 170usize];
const FN_167_GLOBALS: &[usize] = &[2usize];
const FN_167_CALLEES: &[usize] = &[0usize, 170usize];
const FN_168_GLOBALS: &[usize] = &[2usize];
const FN_168_CALLEES: &[usize] = &[0usize, 0usize];
const FN_169_GLOBALS: &[usize] = &[2usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 170usize];
const FN_170_GLOBALS: &[usize] = &[2usize];
const FN_170_CALLEES: &[usize] = &[0usize, 1usize, 170usize];
const FN_171_GLOBALS: &[usize] = &[2usize];
const FN_171_CALLEES: &[usize] = &[0usize, 170usize];
const FN_172_GLOBALS: &[usize] = &[2usize];
const FN_172_CALLEES: &[usize] = &[0usize, 55usize];
const FN_173_GLOBALS: &[usize] = &[2usize];
const FN_173_CALLEES: &[usize] = &[0usize];
const FN_174_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_174_CALLEES: &[usize] = &[0usize, 59usize, 2usize, 8usize];
const FN_175_GLOBALS: &[usize] = &[2usize];
const FN_175_CALLEES: &[usize] = &[0usize];
const FN_176_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_176_CALLEES: &[usize] = &[0usize, 61usize, 2usize, 8usize];
const FN_177_GLOBALS: &[usize] = &[2usize];
const FN_177_CALLEES: &[usize] = &[0usize, 54usize, 10usize, 154usize, 155usize, 1usize];
const FN_178_GLOBALS: &[usize] = &[2usize];
const FN_178_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 162usize, 0usize, 154usize, 155usize, 54usize, 10usize, 20usize, 174usize, 163usize];
const FN_179_GLOBALS: &[usize] = &[2usize];
const FN_179_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 172usize];
const FN_180_GLOBALS: &[usize] = &[2usize];
const FN_180_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 172usize];
const FN_181_GLOBALS: &[usize] = &[2usize];
const FN_181_CALLEES: &[usize] = &[0usize, 3usize, 170usize, 25usize, 164usize, 1usize, 165usize, 166usize, 167usize, 0usize, 19usize, 17usize, 162usize, 155usize, 2usize, 53usize, 1usize];
const FN_182_GLOBALS: &[usize] = &[2usize];
const FN_182_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 25usize, 164usize, 170usize, 3usize, 168usize, 169usize, 166usize, 1usize, 0usize, 172usize];
const FN_183_GLOBALS: &[usize] = &[2usize];
const FN_183_CALLEES: &[usize] = &[0usize, 60usize, 55usize, 170usize];
const FN_184_GLOBALS: &[usize] = &[2usize];
const FN_184_CALLEES: &[usize] = &[0usize, 66usize, 55usize, 170usize];
const FN_185_GLOBALS: &[usize] = &[2usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 55usize, 3usize, 25usize, 57usize, 60usize, 61usize, 172usize];
const FN_186_GLOBALS: &[usize] = &[2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 55usize, 3usize, 60usize, 172usize];
const FN_187_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_187_CALLEES: &[usize] = &[0usize, 153usize, 55usize, 56usize, 170usize, 13usize, 3usize, 12usize, 8usize, 155usize, 1usize, 20usize, 2usize, 23usize, 172usize];
const FN_188_GLOBALS: &[usize] = &[2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_GLOBALS: &[usize] = &[2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_190_GLOBALS: &[usize] = &[2usize];
const FN_190_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 55usize, 3usize, 6usize, 4usize, 25usize, 167usize, 155usize, 163usize, 2usize, 172usize];
const FN_191_GLOBALS: &[usize] = &[2usize];
const FN_191_CALLEES: &[usize] = &[0usize, 60usize];
const FN_192_GLOBALS: &[usize] = &[2usize];
const FN_192_CALLEES: &[usize] = &[0usize, 26usize, 60usize, 1usize];
const FN_193_GLOBALS: &[usize] = &[2usize];
const FN_193_CALLEES: &[usize] = &[0usize, 26usize, 69usize, 0usize];
const FN_194_GLOBALS: &[usize] = &[2usize];
const FN_194_CALLEES: &[usize] = &[0usize, 3usize, 170usize, 26usize, 60usize, 1usize];
const FN_195_GLOBALS: &[usize] = &[2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 26usize, 60usize, 170usize, 7usize, 1usize, 172usize, 9usize, 2usize];
const FN_196_GLOBALS: &[usize] = &[2usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 170usize, 26usize, 60usize, 13usize, 172usize, 3usize];
const FN_197_GLOBALS: &[usize] = &[2usize];
const FN_197_CALLEES: &[usize] = &[0usize, 1usize, 170usize, 26usize, 60usize, 61usize, 62usize, 7usize, 172usize, 154usize, 174usize, 2usize];
const FN_198_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_198_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 170usize, 19usize, 0usize, 17usize];
const FN_199_GLOBALS: &[usize] = &[2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 26usize, 60usize, 170usize, 1usize, 5usize, 70usize, 7usize, 172usize, 154usize, 174usize, 163usize, 167usize, 2usize];
const FN_200_GLOBALS: &[usize] = &[2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 25usize, 164usize, 165usize, 166usize, 167usize];
const FN_201_GLOBALS: &[usize] = &[2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 170usize, 10usize, 170usize, 171usize, 7usize, 25usize, 5usize, 0usize, 172usize];
const FN_202_GLOBALS: &[usize] = &[2usize];
const FN_202_CALLEES: &[usize] = &[0usize, 54usize];
const FN_203_GLOBALS: &[usize] = &[2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 26usize, 170usize, 3usize];
const FN_204_GLOBALS: &[usize] = &[2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 11usize, 170usize];
const FN_205_GLOBALS: &[usize] = &[2usize];
const FN_205_CALLEES: &[usize] = &[0usize, 170usize, 13usize, 26usize, 3usize, 1usize, 172usize, 2usize, 11usize, 172usize];
const FN_206_GLOBALS: &[usize] = &[2usize];
const FN_206_CALLEES: &[usize] = &[0usize, 170usize, 2usize, 0usize, 1usize, 13usize, 4usize, 26usize, 172usize];
const FN_207_GLOBALS: &[usize] = &[2usize];
const FN_207_CALLEES: &[usize] = &[0usize, 53usize];
const FN_208_GLOBALS: &[usize] = &[2usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_GLOBALS: &[usize] = &[2usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_GLOBALS: &[usize] = &[2usize];
const FN_210_CALLEES: &[usize] = &[0usize];
const FN_211_GLOBALS: &[usize] = &[2usize];
const FN_211_CALLEES: &[usize] = &[0usize];
const FN_212_GLOBALS: &[usize] = &[2usize];
const FN_212_CALLEES: &[usize] = &[0usize];
const FN_213_GLOBALS: &[usize] = &[2usize];
const FN_213_CALLEES: &[usize] = &[0usize];
const FN_214_GLOBALS: &[usize] = &[2usize];
const FN_214_CALLEES: &[usize] = &[0usize, 168usize, 169usize, 165usize];
const FN_215_GLOBALS: &[usize] = &[2usize];
const FN_215_CALLEES: &[usize] = &[0usize, 60usize];
const FN_216_GLOBALS: &[usize] = &[2usize];
const FN_216_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 1usize, 26usize, 60usize];
const FN_217_GLOBALS: &[usize] = &[2usize];
const FN_217_CALLEES: &[usize] = &[0usize, 26usize, 60usize, 1usize, 1usize, 8usize];
const FN_218_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 60usize, 1usize, 170usize, 3usize, 2usize, 11usize, 4usize, 172usize];
const FN_219_GLOBALS: &[usize] = &[2usize];
const FN_219_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 60usize, 1usize, 3usize, 55usize, 2usize, 11usize, 4usize, 172usize];
const FN_220_GLOBALS: &[usize] = &[2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 60usize, 1usize, 11usize, 3usize, 8usize, 170usize, 172usize];
const FN_221_GLOBALS: &[usize] = &[2usize];
const FN_221_CALLEES: &[usize] = &[0usize, 26usize, 1usize, 13usize, 4usize, 172usize];
const FN_222_GLOBALS: &[usize] = &[2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 81usize, 13usize, 2usize, 1usize, 3usize, 172usize, 1usize, 11usize, 174usize, 170usize];
const FN_223_GLOBALS: &[usize] = &[2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 104usize];
const FN_224_GLOBALS: &[usize] = &[2usize];
const FN_224_CALLEES: &[usize] = &[0usize];
const FN_225_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_225_CALLEES: &[usize] = &[0usize, 64usize, 175usize, 65usize, 170usize, 79usize];
const FN_226_GLOBALS: &[usize] = &[2usize];
const FN_226_CALLEES: &[usize] = &[0usize, 175usize];
const FN_227_GLOBALS: &[usize] = &[2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 170usize, 1usize, 26usize, 60usize, 1usize, 78usize, 0usize, 0usize, 2usize];
const FN_228_GLOBALS: &[usize] = &[2usize];
const FN_228_CALLEES: &[usize] = &[0usize, 72usize, 170usize, 3usize, 4usize, 7usize];
const FN_229_GLOBALS: &[usize] = &[2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 72usize, 170usize, 3usize];
const FN_230_GLOBALS: &[usize] = &[2usize];
const FN_230_CALLEES: &[usize] = &[0usize, 85usize, 170usize];
const FN_231_GLOBALS: &[usize] = &[2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 85usize, 170usize];
const FN_232_GLOBALS: &[usize] = &[2usize];
const FN_232_CALLEES: &[usize] = &[0usize, 85usize, 170usize];
const FN_233_GLOBALS: &[usize] = &[2usize];
const FN_233_CALLEES: &[usize] = &[0usize, 85usize, 170usize];
const FN_234_GLOBALS: &[usize] = &[2usize];
const FN_234_CALLEES: &[usize] = &[0usize, 43usize, 73usize, 170usize];
const FN_235_GLOBALS: &[usize] = &[2usize];
const FN_235_CALLEES: &[usize] = &[0usize, 170usize, 1usize, 73usize];
const FN_236_GLOBALS: &[usize] = &[2usize];
const FN_236_CALLEES: &[usize] = &[0usize, 170usize, 1usize, 13usize, 73usize];
const FN_237_GLOBALS: &[usize] = &[2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 170usize, 1usize, 6usize, 73usize];
const FN_238_GLOBALS: &[usize] = &[2usize];
const FN_238_CALLEES: &[usize] = &[0usize, 170usize, 7usize, 72usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_239_GLOBALS: &[usize] = &[2usize];
const FN_239_CALLEES: &[usize] = &[0usize, 170usize, 7usize, 72usize, 5usize, 3usize, 7usize, 4usize, 0usize, 8usize];
const FN_240_GLOBALS: &[usize] = &[2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 170usize, 3usize, 172usize];
const FN_241_GLOBALS: &[usize] = &[2usize];
const FN_241_CALLEES: &[usize] = &[0usize, 170usize, 153usize, 73usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 172usize, 95usize];
const FN_242_GLOBALS: &[usize] = &[2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 170usize, 73usize, 13usize, 1usize, 3usize, 172usize, 95usize];
const FN_243_GLOBALS: &[usize] = &[2usize];
const FN_243_CALLEES: &[usize] = &[0usize, 7usize, 170usize, 72usize, 153usize, 9usize, 4usize, 4usize];
const FN_244_GLOBALS: &[usize] = &[2usize];
const FN_244_CALLEES: &[usize] = &[0usize, 82usize, 98usize];
const FN_245_GLOBALS: &[usize] = &[2usize];
const FN_245_CALLEES: &[usize] = &[0usize, 170usize, 1usize, 96usize, 175usize, 80usize];
const FN_246_GLOBALS: &[usize] = &[2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 170usize, 72usize, 153usize, 9usize, 4usize, 13usize, 73usize, 10usize, 1usize];
const FN_247_GLOBALS: &[usize] = &[2usize];
const FN_247_CALLEES: &[usize] = &[0usize, 82usize, 101usize];
const FN_248_GLOBALS: &[usize] = &[2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 85usize, 170usize, 97usize, 175usize, 1usize, 96usize, 80usize];
const FN_249_GLOBALS: &[usize] = &[2usize];
const FN_249_CALLEES: &[usize] = &[0usize, 170usize];
const FN_250_GLOBALS: &[usize] = &[2usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_GLOBALS: &[usize] = &[2usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_GLOBALS: &[usize] = &[2usize];
const FN_252_CALLEES: &[usize] = &[0usize, 64usize];
const FN_253_GLOBALS: &[usize] = &[2usize];
const FN_253_CALLEES: &[usize] = &[0usize, 65usize, 170usize];
const FN_254_GLOBALS: &[usize] = &[2usize];
const FN_254_CALLEES: &[usize] = &[0usize, 170usize, 109usize];
const FN_255_GLOBALS: &[usize] = &[2usize];
const FN_255_CALLEES: &[usize] = &[0usize, 170usize, 104usize];
const FN_256_GLOBALS: &[usize] = &[2usize];
const FN_256_CALLEES: &[usize] = &[0usize, 170usize, 7usize, 5usize, 26usize, 1usize, 172usize];
const FN_257_GLOBALS: &[usize] = &[2usize];
const FN_257_CALLEES: &[usize] = &[0usize, 26usize, 170usize];
const FN_258_GLOBALS: &[usize] = &[2usize];
const FN_258_CALLEES: &[usize] = &[0usize, 25usize, 170usize];
const FN_259_GLOBALS: &[usize] = &[2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 13usize, 92usize, 3usize, 172usize];
const FN_260_GLOBALS: &[usize] = &[2usize];
const FN_260_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize];
const FN_261_GLOBALS: &[usize] = &[2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_262_GLOBALS: &[usize] = &[2usize];
const FN_262_CALLEES: &[usize] = &[0usize, 153usize];
const FN_263_GLOBALS: &[usize] = &[2usize];
const FN_263_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 172usize];
const FN_264_GLOBALS: &[usize] = &[2usize];
const FN_264_CALLEES: &[usize] = &[0usize, 173usize];
const FN_265_GLOBALS: &[usize] = &[2usize];
const FN_265_CALLEES: &[usize] = &[0usize, 111usize];
const FN_266_GLOBALS: &[usize] = &[2usize, 29usize, 30usize];
const FN_266_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_267_GLOBALS: &[usize] = &[2usize];
const FN_267_CALLEES: &[usize] = &[0usize, 170usize, 153usize, 7usize, 4usize, 28usize, 5usize, 2usize, 27usize, 172usize, 1usize];
const FN_268_GLOBALS: &[usize] = &[2usize];
const FN_268_CALLEES: &[usize] = &[0usize, 72usize, 170usize, 5usize, 7usize, 2usize, 114usize, 5usize, 172usize, 7usize];
const FN_269_GLOBALS: &[usize] = &[2usize];
const FN_269_CALLEES: &[usize] = &[0usize, 72usize, 0usize];
const FN_270_GLOBALS: &[usize] = &[2usize];
const FN_270_CALLEES: &[usize] = &[0usize, 0usize];
const FN_271_GLOBALS: &[usize] = &[2usize];
const FN_271_CALLEES: &[usize] = &[0usize, 170usize, 13usize, 3usize, 172usize];
const FN_272_GLOBALS: &[usize] = &[2usize];
const FN_272_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 170usize, 112usize];
const FN_273_GLOBALS: &[usize] = &[2usize];
const FN_273_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 170usize, 112usize, 13usize, 4usize, 3usize, 172usize, 1usize];
const FN_274_GLOBALS: &[usize] = &[2usize];
const FN_274_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 4usize, 3usize, 172usize];
const FN_275_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_275_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 113usize];
const FN_276_GLOBALS: &[usize] = &[2usize, 29usize, 30usize];
const FN_276_CALLEES: &[usize] = &[0usize, 72usize, 5usize, 3usize];
const FN_277_GLOBALS: &[usize] = &[2usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 168usize, 169usize, 165usize];
const FN_278_GLOBALS: &[usize] = &[2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 170usize, 4usize, 5usize, 2usize, 172usize];
const FN_279_GLOBALS: &[usize] = &[2usize];
const FN_279_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 170usize, 3usize, 173usize, 172usize];
const FN_280_GLOBALS: &[usize] = &[2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 170usize, 120usize];
const FN_281_GLOBALS: &[usize] = &[2usize];
const FN_281_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize];
const FN_282_GLOBALS: &[usize] = &[2usize];
const FN_282_CALLEES: &[usize] = &[0usize, 60usize];
const FN_283_GLOBALS: &[usize] = &[2usize];
const FN_283_CALLEES: &[usize] = &[0usize, 60usize];
const FN_284_GLOBALS: &[usize] = &[2usize];
const FN_284_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize];
const FN_285_GLOBALS: &[usize] = &[2usize];
const FN_285_CALLEES: &[usize] = &[0usize, 2usize, 11usize, 170usize];
const FN_286_GLOBALS: &[usize] = &[2usize];
const FN_286_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 170usize, 4usize, 5usize, 2usize, 172usize, 1usize, 165usize, 10usize, 111usize, 107usize];
const FN_287_GLOBALS: &[usize] = &[2usize];
const FN_287_CALLEES: &[usize] = &[0usize, 170usize, 170usize, 120usize, 0usize, 173usize, 4usize, 13usize, 3usize, 172usize];
const FN_288_GLOBALS: &[usize] = &[2usize];
const FN_288_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize];
const FN_289_GLOBALS: &[usize] = &[2usize, 27usize, 32usize];
const FN_289_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 5usize];
const FN_290_GLOBALS: &[usize] = &[2usize];
const FN_290_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize];
const FN_291_GLOBALS: &[usize] = &[2usize];
const FN_291_CALLEES: &[usize] = &[0usize, 4usize, 74usize];
const FN_292_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_292_CALLEES: &[usize] = &[0usize, 60usize, 77usize];
const FN_293_GLOBALS: &[usize] = &[2usize];
const FN_293_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize, 170usize, 120usize, 72usize, 113usize];
const FN_294_GLOBALS: &[usize] = &[2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize, 129usize];
const FN_295_GLOBALS: &[usize] = &[2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 125usize, 170usize, 0usize, 60usize];
const FN_296_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_296_CALLEES: &[usize] = &[0usize, 60usize];
const FN_297_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_297_CALLEES: &[usize] = &[0usize, 60usize, 170usize, 0usize, 173usize];
const FN_298_GLOBALS: &[usize] = &[2usize];
const FN_298_CALLEES: &[usize] = &[0usize, 4usize, 75usize];
const FN_299_GLOBALS: &[usize] = &[2usize];
const FN_299_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize];
const FN_300_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_300_CALLEES: &[usize] = &[0usize, 60usize, 76usize];
const FN_301_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_301_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize, 2usize, 0usize, 105usize, 62usize, 106usize];
const FN_302_GLOBALS: &[usize] = &[2usize];
const FN_302_CALLEES: &[usize] = &[0usize, 10usize, 170usize, 176usize];
const FN_303_GLOBALS: &[usize] = &[2usize];
const FN_303_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize];
const FN_304_GLOBALS: &[usize] = &[2usize];
const FN_304_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize];
const FN_305_GLOBALS: &[usize] = &[2usize];
const FN_305_CALLEES: &[usize] = &[0usize, 4usize, 170usize, 173usize, 7usize, 72usize, 4usize, 2usize, 5usize, 2usize, 172usize];
const FN_306_GLOBALS: &[usize] = &[2usize];
const FN_306_CALLEES: &[usize] = &[0usize, 13usize, 60usize, 170usize, 3usize, 172usize];
const FN_307_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_307_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize, 120usize, 170usize, 62usize, 13usize, 3usize, 172usize];
const FN_308_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 39usize];
const FN_308_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_309_GLOBALS: &[usize] = &[2usize];
const FN_309_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 144usize, 2usize, 4usize, 146usize, 119usize, 172usize];
const FN_310_GLOBALS: &[usize] = &[2usize];
const FN_310_CALLEES: &[usize] = &[0usize, 174usize, 170usize];
const FN_311_GLOBALS: &[usize] = &[2usize];
const FN_311_CALLEES: &[usize] = &[0usize, 170usize, 160usize];
const FN_312_GLOBALS: &[usize] = &[2usize, 28usize];
const FN_312_CALLEES: &[usize] = &[0usize, 170usize, 13usize, 3usize, 172usize];
const FN_313_GLOBALS: &[usize] = &[2usize];
const FN_313_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 170usize, 173usize, 3usize, 172usize];
const FN_314_GLOBALS: &[usize] = &[2usize];
const FN_314_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize];
const FN_315_GLOBALS: &[usize] = &[2usize];
const FN_315_CALLEES: &[usize] = &[0usize, 26usize, 170usize, 110usize];
const FN_316_GLOBALS: &[usize] = &[2usize];
const FN_316_CALLEES: &[usize] = &[0usize, 26usize, 170usize, 13usize, 4usize, 3usize, 172usize, 1usize];
const FN_317_GLOBALS: &[usize] = &[2usize];
const FN_317_CALLEES: &[usize] = &[0usize, 3usize, 2usize, 170usize, 64usize, 84usize, 176usize, 120usize, 65usize, 122usize, 0usize];
const FN_318_GLOBALS: &[usize] = &[2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 170usize, 120usize, 0usize, 173usize, 120usize, 72usize];
const FN_319_GLOBALS: &[usize] = &[2usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 3usize, 73usize, 173usize, 172usize, 120usize, 0usize, 4usize, 120usize];
const FN_320_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_320_CALLEES: &[usize] = &[0usize, 117usize, 170usize, 13usize, 0usize, 60usize, 3usize, 116usize, 0usize, 165usize, 4usize, 3usize, 11usize, 4usize, 1usize, 172usize];
const FN_321_GLOBALS: &[usize] = &[2usize];
const FN_321_CALLEES: &[usize] = &[0usize, 121usize, 166usize, 170usize, 2usize];
const FN_322_GLOBALS: &[usize] = &[2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 170usize, 13usize, 3usize, 4usize, 172usize, 120usize, 0usize, 173usize, 170usize, 120usize, 72usize];
const FN_323_GLOBALS: &[usize] = &[2usize];
const FN_323_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 3usize, 1usize, 4usize, 172usize, 120usize, 0usize, 173usize, 120usize, 72usize, 170usize, 14usize];
const FN_324_GLOBALS: &[usize] = &[2usize];
const FN_324_CALLEES: &[usize] = &[0usize, 170usize, 73usize, 0usize];
const FN_325_GLOBALS: &[usize] = &[2usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 170usize];
const FN_326_GLOBALS: &[usize] = &[2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 13usize, 73usize, 3usize, 172usize];
const FN_327_GLOBALS: &[usize] = &[2usize];
const FN_327_CALLEES: &[usize] = &[0usize, 113usize, 121usize, 165usize, 170usize, 0usize, 173usize, 73usize, 0usize, 0usize];
const FN_328_GLOBALS: &[usize] = &[2usize];
const FN_328_CALLEES: &[usize] = &[0usize, 173usize, 170usize, 72usize, 13usize, 3usize, 27usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_329_GLOBALS: &[usize] = &[2usize, 28usize];
const FN_329_CALLEES: &[usize] = &[0usize, 13usize, 72usize, 3usize, 170usize, 27usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_330_GLOBALS: &[usize] = &[2usize];
const FN_330_CALLEES: &[usize] = &[0usize, 170usize, 3usize, 124usize, 72usize, 113usize, 121usize, 165usize, 138usize, 2usize, 133usize, 125usize, 0usize, 60usize];
const FN_331_GLOBALS: &[usize] = &[2usize];
const FN_331_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 170usize, 113usize, 3usize, 124usize, 113usize, 15usize, 165usize];
const FN_332_GLOBALS: &[usize] = &[2usize];
const FN_332_CALLEES: &[usize] = &[0usize, 170usize, 6usize];
const FN_333_GLOBALS: &[usize] = &[2usize];
const FN_333_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize, 11usize];
const FN_334_GLOBALS: &[usize] = &[2usize, 27usize, 34usize, 29usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 60usize, 3usize, 74usize, 72usize, 0usize, 165usize, 4usize, 62usize, 75usize, 113usize, 1usize, 5usize, 2usize, 172usize];
const FN_335_GLOBALS: &[usize] = &[2usize];
const FN_335_CALLEES: &[usize] = &[0usize, 148usize, 170usize, 0usize];
const FN_336_GLOBALS: &[usize] = &[2usize];
const FN_336_CALLEES: &[usize] = &[0usize, 10usize, 150usize];
const FN_337_GLOBALS: &[usize] = &[2usize, 27usize, 34usize, 29usize];
const FN_337_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize, 74usize, 62usize, 75usize, 72usize, 113usize, 5usize, 2usize];
const FN_338_GLOBALS: &[usize] = &[2usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 3usize, 73usize, 173usize, 172usize, 64usize, 84usize, 176usize, 120usize, 10usize, 65usize, 170usize, 71usize];
const FN_339_GLOBALS: &[usize] = &[2usize];
const FN_339_CALLEES: &[usize] = &[0usize, 166usize, 170usize, 65usize, 120usize];
const FN_340_GLOBALS: &[usize] = &[2usize];
const FN_340_CALLEES: &[usize] = &[0usize, 130usize, 150usize];
const FN_341_GLOBALS: &[usize] = &[2usize];
const FN_341_CALLEES: &[usize] = &[0usize, 9usize, 150usize];
const FN_342_GLOBALS: &[usize] = &[2usize];
const FN_342_CALLEES: &[usize] = &[0usize, 84usize, 170usize, 176usize, 120usize, 10usize, 65usize, 170usize, 71usize];
const FN_343_GLOBALS: &[usize] = &[2usize];
const FN_343_CALLEES: &[usize] = &[0usize, 170usize, 65usize, 120usize];
const FN_344_GLOBALS: &[usize] = &[2usize];
const FN_344_CALLEES: &[usize] = &[0usize, 170usize, 102usize, 64usize, 7usize, 5usize, 172usize, 130usize];
const FN_345_GLOBALS: &[usize] = &[2usize];
const FN_345_CALLEES: &[usize] = &[0usize, 136usize, 127usize, 170usize, 64usize, 9usize];
const FN_346_GLOBALS: &[usize] = &[2usize];
const FN_346_CALLEES: &[usize] = &[0usize, 170usize, 73usize, 0usize, 72usize, 113usize, 122usize, 165usize, 142usize, 118usize];
const FN_347_GLOBALS: &[usize] = &[2usize];
const FN_347_CALLEES: &[usize] = &[0usize, 170usize, 3usize, 72usize, 113usize, 122usize, 165usize, 142usize, 118usize];
const FN_348_GLOBALS: &[usize] = &[2usize];
const FN_348_CALLEES: &[usize] = &[0usize, 73usize, 170usize, 3usize, 72usize, 113usize, 122usize, 165usize, 119usize, 111usize];
const FN_349_GLOBALS: &[usize] = &[2usize];
const FN_349_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 72usize, 113usize, 11usize];
const FN_350_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_350_CALLEES: &[usize] = &[0usize, 117usize, 170usize, 13usize, 0usize, 60usize, 3usize, 116usize, 72usize, 112usize, 2usize, 165usize, 11usize, 4usize, 172usize];
const FN_351_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_351_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 60usize, 3usize, 62usize, 172usize];
const FN_352_GLOBALS: &[usize] = &[2usize];
const FN_352_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 170usize, 121usize, 166usize, 0usize, 60usize, 132usize, 127usize, 140usize, 141usize, 113usize, 13usize, 165usize, 14usize];
const FN_353_GLOBALS: &[usize] = &[2usize];
const FN_353_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize];
const FN_354_GLOBALS: &[usize] = &[2usize];
const FN_354_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize];
const FN_355_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_355_CALLEES: &[usize] = &[0usize, 0usize, 170usize, 0usize, 62usize, 60usize, 0usize];
const FN_356_GLOBALS: &[usize] = &[2usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 170usize, 0usize];
const FN_357_GLOBALS: &[usize] = &[2usize];
const FN_357_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 76usize, 170usize, 121usize, 166usize, 127usize, 140usize, 141usize, 128usize, 113usize, 2usize];
const FN_358_GLOBALS: &[usize] = &[2usize];
const FN_358_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 72usize, 153usize, 3usize, 172usize];
const FN_359_GLOBALS: &[usize] = &[2usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 3usize, 124usize, 72usize, 113usize, 122usize, 165usize, 0usize, 153usize, 3usize, 172usize];
const FN_360_GLOBALS: &[usize] = &[2usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 123usize, 113usize, 113usize, 73usize, 0usize, 72usize, 122usize, 165usize, 0usize, 173usize, 124usize, 153usize, 3usize, 172usize];
const FN_361_GLOBALS: &[usize] = &[2usize];
const FN_361_CALLEES: &[usize] = &[0usize, 128usize, 165usize, 170usize, 166usize, 139usize, 65usize, 120usize, 136usize, 2usize, 133usize, 132usize, 134usize, 0usize, 173usize, 6usize];
const FN_362_GLOBALS: &[usize] = &[2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 112usize, 170usize, 120usize, 126usize, 149usize, 166usize, 113usize, 15usize, 0usize];
const FN_363_GLOBALS: &[usize] = &[2usize];
const FN_363_CALLEES: &[usize] = &[0usize, 112usize, 170usize, 120usize, 121usize, 165usize, 166usize, 0usize, 60usize, 113usize, 170usize, 126usize, 149usize, 2usize, 15usize, 0usize];
const FN_364_GLOBALS: &[usize] = &[2usize];
const FN_364_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 120usize, 0usize, 4usize, 170usize, 173usize, 116usize, 72usize, 122usize, 165usize, 127usize, 11usize, 121usize, 60usize, 132usize, 117usize, 2usize];
const FN_365_GLOBALS: &[usize] = &[2usize];
const FN_365_CALLEES: &[usize] = &[0usize, 125usize, 170usize, 170usize, 120usize, 0usize, 173usize, 72usize, 2usize, 4usize, 13usize, 3usize, 11usize, 4usize, 172usize, 12usize, 147usize, 26usize, 4usize];
const FN_366_GLOBALS: &[usize] = &[2usize, 38usize, 39usize];
const FN_366_CALLEES: &[usize] = &[0usize, 170usize, 3usize, 5usize, 153usize, 0usize];
const FN_367_GLOBALS: &[usize] = &[2usize];
const FN_367_CALLEES: &[usize] = &[0usize, 1usize, 165usize];
const FN_368_GLOBALS: &[usize] = &[2usize];
const FN_368_CALLEES: &[usize] = &[0usize, 73usize, 170usize, 3usize, 72usize, 113usize, 122usize, 165usize, 142usize, 152usize];
const FN_369_GLOBALS: &[usize] = &[2usize, 37usize];
const FN_369_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 170usize, 5usize, 151usize, 0usize, 113usize, 1usize, 135usize];
const FN_370_GLOBALS: &[usize] = &[2usize];
const FN_370_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 26usize, 170usize, 5usize, 172usize];
const FN_371_GLOBALS: &[usize] = &[2usize];
const FN_371_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 165usize, 10usize, 170usize, 3usize, 172usize];
const FN_372_GLOBALS: &[usize] = &[2usize];
const FN_372_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 173usize, 13usize, 4usize, 7usize, 72usize, 5usize, 2usize, 172usize, 3usize];
const FN_373_GLOBALS: &[usize] = &[2usize];
const FN_373_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 3usize, 164usize, 165usize, 26usize, 4usize, 73usize, 112usize, 102usize, 4usize, 172usize];
const FN_374_GLOBALS: &[usize] = &[2usize];
const FN_374_CALLEES: &[usize] = &[0usize, 13usize, 112usize, 170usize, 102usize, 123usize, 3usize, 172usize, 177usize, 4usize, 113usize];
const FN_375_GLOBALS: &[usize] = &[2usize];
const FN_375_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize, 72usize];
const FN_376_GLOBALS: &[usize] = &[2usize];
const FN_376_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize, 17usize];
const FN_377_GLOBALS: &[usize] = &[2usize];
const FN_377_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 60usize, 0usize, 3usize, 17usize];
const FN_378_GLOBALS: &[usize] = &[2usize];
const FN_378_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 60usize, 2usize, 0usize, 17usize, 153usize, 3usize, 3usize, 4usize, 172usize];
const FN_379_GLOBALS: &[usize] = &[2usize];
const FN_379_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 173usize, 18usize, 3usize, 3usize];
const FN_380_GLOBALS: &[usize] = &[2usize];
const FN_380_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 60usize, 0usize, 18usize, 3usize, 8usize, 3usize];
const FN_381_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_381_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 60usize, 2usize, 0usize, 105usize, 17usize, 3usize, 62usize, 106usize, 172usize];
const FN_382_GLOBALS: &[usize] = &[2usize];
const FN_382_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize, 18usize, 3usize, 3usize, 2usize, 0usize, 13usize, 11usize, 4usize, 172usize];
const FN_383_GLOBALS: &[usize] = &[2usize];
const FN_383_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 173usize, 0usize, 11usize, 16usize, 153usize, 13usize, 3usize, 3usize, 17usize, 7usize, 5usize, 6usize, 172usize];
const FN_384_GLOBALS: &[usize] = &[2usize];
const FN_384_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 170usize, 3usize, 172usize];
const FN_385_GLOBALS: &[usize] = &[2usize];
const FN_385_CALLEES: &[usize] = &[0usize, 125usize, 170usize, 0usize, 173usize, 1usize, 2usize, 16usize, 0usize, 11usize, 155usize, 19usize, 7usize, 112usize, 113usize, 6usize, 5usize];
const FN_386_GLOBALS: &[usize] = &[2usize];
const FN_386_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize, 13usize, 3usize, 11usize, 4usize, 172usize];
const FN_387_GLOBALS: &[usize] = &[2usize];
const FN_387_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 3usize, 4usize, 4usize, 172usize];
const FN_388_GLOBALS: &[usize] = &[2usize];
const FN_388_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 170usize, 164usize, 165usize, 2usize, 1usize, 172usize];
const FN_389_GLOBALS: &[usize] = &[2usize];
const FN_389_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 170usize, 0usize, 173usize, 0usize, 11usize, 16usize, 153usize, 111usize, 27usize, 110usize, 3usize, 4usize, 172usize];
const FN_390_GLOBALS: &[usize] = &[2usize];
const FN_390_CALLEES: &[usize] = &[0usize, 153usize, 137usize, 170usize, 13usize, 28usize, 73usize, 0usize, 72usize, 113usize, 121usize, 165usize, 166usize, 0usize, 173usize, 5usize, 125usize, 60usize, 131usize, 5usize, 3usize, 4usize, 27usize, 112usize, 4usize, 3usize, 172usize, 1usize, 158usize, 118usize, 138usize];
const FN_391_GLOBALS: &[usize] = &[2usize];
const FN_391_CALLEES: &[usize] = &[0usize, 170usize, 3usize, 73usize, 0usize, 72usize, 113usize, 122usize, 165usize, 16usize];
const FN_392_GLOBALS: &[usize] = &[2usize];
const FN_392_CALLEES: &[usize] = &[0usize, 112usize];
const FN_393_GLOBALS: &[usize] = &[2usize];
const FN_393_CALLEES: &[usize] = &[0usize, 156usize, 170usize, 18usize, 19usize, 162usize, 20usize];
const FN_394_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_394_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 3usize, 29usize, 2usize, 60usize, 77usize, 30usize, 172usize, 3usize, 72usize, 113usize, 73usize, 0usize, 122usize, 165usize, 166usize, 132usize, 134usize, 0usize, 173usize, 4usize, 121usize, 27usize, 110usize];
const FN_395_GLOBALS: &[usize] = &[2usize];
const FN_395_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 3usize, 112usize, 4usize, 173usize, 172usize];
const FN_396_GLOBALS: &[usize] = &[2usize];
const FN_396_CALLEES: &[usize] = &[0usize, 111usize];
const FN_397_GLOBALS: &[usize] = &[2usize];
const FN_397_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 3usize, 26usize, 4usize, 27usize, 4usize, 172usize, 1usize, 29usize, 14usize, 111usize, 115usize, 142usize, 30usize, 2usize, 0usize, 153usize];
const FN_398_GLOBALS: &[usize] = &[2usize];
const FN_398_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 118usize, 116usize, 3usize, 172usize, 170usize];
const FN_399_GLOBALS: &[usize] = &[2usize];
const FN_399_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 116usize, 157usize, 4usize, 172usize];
const FN_400_GLOBALS: &[usize] = &[2usize];
const FN_400_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize, 2usize, 0usize];
const FN_401_GLOBALS: &[usize] = &[2usize];
const FN_401_CALLEES: &[usize] = &[0usize, 125usize, 170usize, 0usize, 60usize, 2usize, 3usize, 118usize, 7usize, 5usize, 115usize, 172usize, 13usize, 3usize, 66usize, 4usize, 11usize, 67usize];
const FN_402_GLOBALS: &[usize] = &[2usize];
const FN_402_CALLEES: &[usize] = &[0usize, 116usize, 170usize, 73usize, 139usize, 153usize, 5usize, 165usize, 166usize, 125usize, 0usize, 60usize, 113usize, 121usize, 132usize, 5usize, 3usize, 13usize, 7usize, 5usize, 115usize, 172usize, 3usize];
const FN_403_GLOBALS: &[usize] = &[2usize];
const FN_403_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 117usize, 115usize, 118usize, 3usize, 116usize, 27usize, 154usize, 16usize, 6usize, 172usize];
const FN_404_GLOBALS: &[usize] = &[2usize];
const FN_404_CALLEES: &[usize] = &[0usize, 29usize, 14usize, 116usize, 26usize, 170usize, 140usize, 30usize, 2usize, 0usize, 4usize, 172usize];
const FN_405_GLOBALS: &[usize] = &[2usize];
const FN_405_CALLEES: &[usize] = &[0usize, 29usize, 14usize, 26usize, 170usize, 30usize, 2usize, 0usize, 4usize, 172usize];
const FN_406_GLOBALS: &[usize] = &[2usize];
const FN_406_CALLEES: &[usize] = &[0usize, 160usize, 7usize, 4usize, 26usize, 170usize, 0usize, 4usize, 0usize, 29usize, 31usize, 2usize, 13usize, 30usize, 3usize, 172usize, 143usize];
const FN_407_GLOBALS: &[usize] = &[2usize];
const FN_407_CALLEES: &[usize] = &[0usize, 160usize, 13usize, 29usize, 2usize, 170usize, 14usize, 0usize, 4usize, 26usize, 30usize, 172usize, 3usize];
const FN_408_GLOBALS: &[usize] = &[2usize];
const FN_408_CALLEES: &[usize] = &[0usize, 161usize, 29usize, 13usize, 30usize, 170usize, 26usize, 14usize, 31usize, 2usize, 0usize, 172usize, 3usize, 118usize, 143usize];
const FN_409_GLOBALS: &[usize] = &[2usize];
const FN_409_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 112usize];
const FN_410_GLOBALS: &[usize] = &[2usize];
const FN_410_CALLEES: &[usize] = &[0usize, 0usize, 145usize, 13usize, 138usize, 144usize, 4usize, 170usize, 3usize, 172usize, 160usize, 29usize, 30usize, 26usize, 2usize, 4usize];
const FN_411_GLOBALS: &[usize] = &[2usize];
const FN_411_CALLEES: &[usize] = &[0usize, 72usize, 170usize, 2usize, 4usize, 0usize, 113usize, 122usize, 165usize, 126usize, 3usize, 0usize, 173usize, 11usize];
const FN_412_GLOBALS: &[usize] = &[2usize];
const FN_412_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 3usize, 148usize];
const FN_413_GLOBALS: &[usize] = &[2usize];
const FN_413_CALLEES: &[usize] = &[0usize, 170usize, 73usize, 0usize];
const FN_414_GLOBALS: &[usize] = &[2usize];
const FN_414_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 170usize, 2usize, 1usize, 172usize];
const FN_415_GLOBALS: &[usize] = &[2usize];
const FN_415_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 13usize, 72usize, 27usize, 153usize, 3usize, 73usize, 26usize, 113usize, 121usize, 165usize, 166usize, 0usize, 173usize, 172usize];
const FN_416_GLOBALS: &[usize] = &[2usize];
const FN_416_CALLEES: &[usize] = &[0usize, 170usize, 125usize, 13usize, 14usize, 3usize, 0usize, 27usize, 153usize, 72usize, 172usize, 1usize, 146usize, 147usize, 163usize, 149usize, 165usize, 112usize, 4usize, 26usize];
const FN_417_GLOBALS: &[usize] = &[2usize];
const FN_417_CALLEES: &[usize] = &[0usize, 170usize, 126usize, 165usize, 5usize];
const FN_418_GLOBALS: &[usize] = &[2usize];
const FN_418_CALLEES: &[usize] = &[0usize, 125usize, 170usize, 0usize, 13usize, 73usize, 123usize, 116usize, 117usize, 0usize, 72usize, 113usize, 121usize, 165usize, 166usize, 0usize, 60usize, 1usize, 146usize, 3usize, 172usize, 147usize, 163usize, 149usize];
const FN_419_GLOBALS: &[usize] = &[2usize];
const FN_419_CALLEES: &[usize] = &[0usize, 170usize, 165usize, 60usize, 164usize, 126usize, 170usize, 120usize, 159usize, 17usize, 141usize, 9usize, 10usize, 8usize];
const FN_420_GLOBALS: &[usize] = &[2usize];
const FN_420_CALLEES: &[usize] = &[0usize, 125usize, 170usize, 0usize, 60usize, 17usize, 141usize, 165usize, 8usize, 7usize, 5usize];
const FN_421_GLOBALS: &[usize] = &[2usize];
const FN_421_CALLEES: &[usize] = &[0usize, 170usize, 21usize, 164usize, 8usize, 170usize, 120usize, 9usize];
const FN_422_GLOBALS: &[usize] = &[2usize];
const FN_422_CALLEES: &[usize] = &[0usize, 170usize, 21usize, 164usize, 8usize, 170usize, 120usize, 9usize, 0usize, 173usize, 129usize, 127usize];
const FN_423_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_423_CALLEES: &[usize] = &[0usize, 60usize];
const FN_424_GLOBALS: &[usize] = &[2usize, 32usize, 27usize];
const FN_424_CALLEES: &[usize] = &[0usize, 173usize, 170usize, 72usize, 2usize, 62usize, 4usize];
const FN_425_GLOBALS: &[usize] = &[2usize];
const FN_425_CALLEES: &[usize] = &[0usize, 26usize, 170usize, 110usize];
const FN_426_GLOBALS: &[usize] = &[2usize];
const FN_426_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 172usize];
const FN_427_GLOBALS: &[usize] = &[2usize];
const FN_427_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 60usize, 120usize, 170usize];
const FN_428_GLOBALS: &[usize] = &[2usize];
const FN_428_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 120usize, 0usize, 24usize, 170usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 172usize];
const FN_429_GLOBALS: &[usize] = &[2usize];
const FN_429_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 120usize, 0usize, 21usize, 11usize, 24usize, 0usize, 1usize, 0usize, 102usize];
const FN_430_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_430_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 170usize, 0usize, 165usize, 170usize, 120usize, 1usize, 24usize, 60usize, 0usize, 4usize, 72usize, 2usize, 3usize, 152usize, 20usize, 0usize, 1usize, 0usize, 151usize, 1usize, 11usize, 21usize, 11usize, 172usize];
const FN_431_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_431_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 60usize, 21usize, 62usize, 13usize, 150usize, 170usize, 120usize];
const FN_432_GLOBALS: &[usize] = &[2usize];
const FN_432_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 60usize, 170usize, 120usize, 21usize, 1usize, 11usize];
const FN_433_GLOBALS: &[usize] = &[2usize];
const FN_433_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 2usize, 0usize, 24usize, 1usize, 13usize, 4usize, 3usize, 172usize, 11usize];
const FN_434_GLOBALS: &[usize] = &[2usize];
const FN_434_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 60usize, 13usize, 170usize, 120usize, 1usize, 13usize, 4usize, 3usize, 172usize];
const FN_435_GLOBALS: &[usize] = &[2usize];
const FN_435_CALLEES: &[usize] = &[0usize, 126usize, 165usize, 170usize, 0usize, 11usize, 8usize, 7usize];
const FN_436_GLOBALS: &[usize] = &[2usize];
const FN_436_CALLEES: &[usize] = &[0usize, 170usize, 24usize];
const FN_437_GLOBALS: &[usize] = &[2usize];
const FN_437_CALLEES: &[usize] = &[0usize, 170usize];
const FN_438_GLOBALS: &[usize] = &[2usize];
const FN_438_CALLEES: &[usize] = &[0usize, 170usize, 120usize, 1usize, 0usize, 60usize, 170usize];
const FN_439_GLOBALS: &[usize] = &[2usize];
const FN_439_CALLEES: &[usize] = &[0usize, 170usize, 24usize, 170usize, 120usize];
const FN_440_GLOBALS: &[usize] = &[2usize];
const FN_440_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 13usize, 170usize, 3usize, 112usize, 4usize, 68usize, 172usize];
const FN_441_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_441_CALLEES: &[usize] = &[0usize, 170usize, 112usize, 5usize, 21usize, 164usize, 8usize, 9usize, 0usize, 166usize];
const FN_442_GLOBALS: &[usize] = &[2usize];
const FN_442_CALLEES: &[usize] = &[0usize, 106usize, 168usize, 105usize];
const FN_443_GLOBALS: &[usize] = &[2usize, 35usize, 32usize];
const FN_443_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 170usize, 134usize, 0usize, 173usize, 129usize, 127usize, 126usize, 149usize, 165usize, 125usize, 112usize, 147usize, 170usize, 121usize, 23usize, 5usize, 21usize, 164usize, 8usize, 9usize, 10usize, 22usize];
const FN_444_GLOBALS: &[usize] = &[2usize];
const FN_444_CALLEES: &[usize] = &[0usize, 108usize, 167usize, 107usize, 170usize];
const FN_445_CALLEES: &[usize] = &[170usize];
const FN_467_CALLEES: &[usize] = &[170usize];
const FN_468_CALLEES: &[usize] = &[170usize];
const FN_471_CALLEES: &[usize] = &[170usize];
const FN_474_CALLEES: &[usize] = &[159usize];
const FN_476_CALLEES: &[usize] = &[170usize];
const FN_479_CALLEES: &[usize] = &[170usize];
const FN_488_CALLEES: &[usize] = &[170usize];
const FN_489_CALLEES: &[usize] = &[170usize];
const FN_492_CALLEES: &[usize] = &[170usize];
const FN_494_CALLEES: &[usize] = &[170usize];
const FN_495_CALLEES: &[usize] = &[170usize];
const FN_497_CALLEES: &[usize] = &[170usize];
const FN_498_CALLEES: &[usize] = &[170usize];
const FN_499_CALLEES: &[usize] = &[173usize];
const FN_501_CALLEES: &[usize] = &[172usize];
const FN_502_CALLEES: &[usize] = &[170usize];
const FN_504_CALLEES: &[usize] = &[170usize];
const FN_508_GLOBALS: &[usize] = &[2usize];
const FN_508_CALLEES: &[usize] = &[170usize, 13usize, 175usize, 3usize, 172usize];
const FN_509_CALLEES: &[usize] = &[170usize];
const FN_510_CALLEES: &[usize] = &[170usize];
const FN_513_CALLEES: &[usize] = &[170usize];
const FN_514_CALLEES: &[usize] = &[170usize];
const FN_516_CALLEES: &[usize] = &[170usize];
const FN_519_CALLEES: &[usize] = &[0usize, 170usize, 169usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b286afceb10e, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0cb8b035d4ee, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc153244ad17, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc153244ad17_step), globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a543ffb97c6b, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_8e09cf2905c3, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_4b66c553bc90, step: None, globals: FN_387_GLOBALS, callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_371d10b07c3c, step: None, globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_e05a86bbf03f, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a7fa21c6b651, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_a7fa21c6b651_step), globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d83017e8c167, step: None, globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bbbc25bb27ef, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_e33758686eb1, step: None, globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_9349aa4c0ed1, step: None, globals: FN_401_GLOBALS, callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_7f2a29a35584, step: None, globals: FN_402_GLOBALS, callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_39784dba71e5, step: None, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c263bc7ef5af, step: None, globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_f3cf2401be07, step: None, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_22b7987a710f, step: None, globals: FN_441_GLOBALS, callees: FN_441_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_1695cb9053ec, step: None, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b3cfd8976ec4, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_b3cfd8976ec4_step), globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_737a7159c669, step: None, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_8790b17cbbe6, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_8790b17cbbe6_step), globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b819b47200f2, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d57155ace275, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3be9314f5aca, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d89ab09bfa9c, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_23dc46f4c49c, step: None, globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_38bc26024f7e, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ac8e1eb939c8, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e_step), globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e_step), globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0ab9a5ddda7a, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_0ab9a5ddda7a_step), globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_fddc8cf60d63, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_fddc8cf60d63_step), globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc1283976fc1, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0518725c57b2, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_1ec92a617f96, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8ed32075c573, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_9c00ecef3d58, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_8fc481c972a1, step: None, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_d557e1326ce7, step: None, globals: FN_393_GLOBALS, callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_021a44b3256d, step: None, globals: FN_403_GLOBALS, callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_767728a05e18, step: None, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_90bb2b4df63e, step: None, globals: FN_410_GLOBALS, callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8c29445a9d88, step: None, globals: FN_418_GLOBALS, callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_bb76e36939f2, step: None, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8368e3db23f0, step: None, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8089e4296f27, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_8089e4296f27_step), globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_ec47cee85095, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_ec47cee85095_step), globals: FN_430_GLOBALS, callees: FN_430_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_9222c59c9d86, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_a8933217d2a0, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_a8933217d2a0_step), globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_58b55a9eca4a, step: None, globals: FN_428_GLOBALS, callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5f823776b2e8, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_e99717972070, step: None, globals: FN_431_GLOBALS, callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_6f4f29c38326, step: None, globals: FN_432_GLOBALS, callees: FN_432_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8822639a86d5, step: None, globals: FN_433_GLOBALS, callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_294f42e6d1f6, step: None, globals: FN_434_GLOBALS, callees: FN_434_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_13_GLOBALS, callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_14_GLOBALS, callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a623ce54693e, step: None, globals: FN_15_GLOBALS, callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_16_GLOBALS, callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee_step), globals: FN_17_GLOBALS, callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_18_GLOBALS, callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_879d5483db3a, step: None, globals: FN_19_GLOBALS, callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_658d8272fa95, step: None, globals: FN_20_GLOBALS, callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_01c2d7f9d7b2, step: None, globals: FN_22_GLOBALS, callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_50441a3ea1f3, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_50441a3ea1f3_step), globals: FN_23_GLOBALS, callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214_step), globals: FN_24_GLOBALS, callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e32213dd5acb, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49748d596f79, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7362f3f988fe, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_29_GLOBALS, callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5cd122db01d4, step: None, globals: FN_30_GLOBALS, callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_95a5585336de, step: None, globals: FN_31_GLOBALS, callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6348be1f524a, step: None, globals: FN_32_GLOBALS, callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5b0f332dec4e, step: None, globals: FN_34_GLOBALS, callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ee5e2a2deec5, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6392c815ba74, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6392c815ba74, step: None, globals: FN_37_GLOBALS, callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f_step), globals: FN_38_GLOBALS, callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f_step), globals: FN_39_GLOBALS, callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_27f11c69da99, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a00680d316fe, step: None, globals: FN_45_GLOBALS, callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c00825fc708e, step: None, globals: FN_46_GLOBALS, callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b7baf1d803e9, step: None, globals: FN_47_GLOBALS, callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_48_GLOBALS, callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_49_GLOBALS, callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_50_GLOBALS, callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_51_GLOBALS, callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_52_GLOBALS, callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_53_GLOBALS, callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_54_GLOBALS, callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_55_GLOBALS, callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_56_GLOBALS, callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7a0bb1700b63, step: None, globals: FN_76_GLOBALS, callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee_step), globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_79_GLOBALS, callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b45fc4e4813f, step: None, globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ec22f1389054, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_033b7dcab0ae, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_033b7dcab0ae_step), globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_31c22d459270, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3635f16485dc, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d5ae129c8f0, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ca9846909cec, step: None, globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5cd122db01d4, step: None, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_95a5585336de, step: None, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6348be1f524a, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4fcb11c87883, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fdacc8c8597b, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_110_GLOBALS, callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_075d812c527c, step: None, globals: FN_111_GLOBALS, callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_112_GLOBALS, callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_113_GLOBALS, callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_67af27440d48, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a5da11d16e5a, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_a5da11d16e5a_step), globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fd31424232ab, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f23483e9a19a, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c77d269a0534, step: None, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_12fe37f9b754, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63317674d302, step: None, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f1a9dd9742c, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e3d42f374098, step: None, globals: FN_145_GLOBALS, callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3bd03aaca2b7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_3bd03aaca2b7_step), globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_863c3b5cc01b, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_863c3b5cc01b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f0bc7227c55, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f0bc7227c55_step), globals: FN_148_GLOBALS, callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4bbcad764bb7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4bbcad764bb7_step), globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5370dcb69599, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_5370dcb69599_step), globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1b49964b581e, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3541d3f7f521, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b45a4dffbb10, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_17b3deb46881, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_358dc34d99d0, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f88786f70ec7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_f88786f70ec7_step), globals: FN_156_GLOBALS, callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_157_GLOBALS, callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b55aee4172f6, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_afc5de0ae2c0, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_afc5de0ae2c0_step), globals: FN_184_GLOBALS, callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_96919e74217b, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f93825ff42f2, step: None, globals: FN_205_GLOBALS, callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ae768b44b40e, step: None, globals: FN_206_GLOBALS, callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_a868dc6bcc7c, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ea4409626d6a, step: None, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c8e4616dfc06, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_789a9f36787d, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214_step), globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_eed5d39f6ecb, step: None, globals: FN_260_GLOBALS, callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ad234cae205c, step: None, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cd04fd23b282, step: None, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_be44db7a9a93, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_be44db7a9a93_step), globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_196f89d3dd73, step: None, globals: FN_273_GLOBALS, callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cd04fd23b282, step: None, globals: FN_274_GLOBALS, callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_723e0b27f8f5, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_4f56e8dba714, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8a93818b885e, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ccb275b3bb84, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_ccb275b3bb84_step), globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_6afc78f65731, step: None, globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_42a0c42a576c, step: None, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_80c729177f83, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_20b4cdc19f6f, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_20b4cdc19f6f_step), globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_c83ded29681a, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_c83ded29681a_step), globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_fafc3192eb56, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_20f3c4af4e31, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_20f3c4af4e31_step), globals: FN_340_GLOBALS, callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3895981f60b1, step: None, globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_2cb90100e717, step: None, globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_81dfa39734f2, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0e242a0a6101, step: None, globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_2fd404a2ce68, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_4c06250276f4, step: None, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a378c055f012, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_91c64be17182, step: None, globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_1227703a1efd, step: None, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_9221547ff8c1, step: None, globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ab460377807f, step: Some(ctb_wasm_sub_85899_99792_9::ChunkFns::f_ab460377807f_step), globals: FN_392_GLOBALS, callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_a5e111494bf6, step: None, globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_94ff7ac27c08, step: None, globals: FN_396_GLOBALS, callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_f93c03eaccf9, step: None, globals: FN_398_GLOBALS, callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_aeba3fd55110, step: None, globals: FN_399_GLOBALS, callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_33b16f4c237f, step: None, globals: FN_409_GLOBALS, callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_d018894c76ea, step: None, globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_a8b7481f3a02, step: None, globals: FN_412_GLOBALS, callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_b582a55a6775, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_b582a55a6775_step), globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c27891288671, step: None, globals: FN_417_GLOBALS, callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_f1839448b75b, step: None, globals: FN_425_GLOBALS, callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ea3b99d488e3, step: None, globals: FN_436_GLOBALS, callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ea8e9527d6f7, step: None, globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_474_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_495_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_499_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_501_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_504_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_494cd64e3194, step: None, globals: FN_508_GLOBALS, callees: FN_508_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_adf501fd7ced, step: None, globals: FN_43_GLOBALS, callees: FN_43_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9ebdc246b26f, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_471_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_479_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_489_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_492_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_497_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3016506ff29e, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_04d06a20fb22, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_6d460a63d59d, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c80f0c9f4aff, step: None, globals: FN_257_GLOBALS, callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cfebf1ec7ebd, step: None, globals: FN_258_GLOBALS, callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_5ac996ab1fa8, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_f12144a4acdb, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_88f7c6a45398, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_531cb428cdfd, step: None, globals: FN_204_GLOBALS, callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9b294a19f372, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5ea1e25cd530, step: None, globals: FN_227_GLOBALS, callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_deb32ee3b05d, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a61d2127205a, step: None, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_14c7cd7a1b64, step: None, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_583926fee6eb, step: None, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_73a8d0a8bc38, step: None, globals: FN_381_GLOBALS, callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ed340f9c5d3d, step: None, globals: FN_400_GLOBALS, callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_494_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_498_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8339532bc289, step: None, globals: FN_200_GLOBALS, callees: FN_200_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7670c2866977, step: None, globals: FN_181_GLOBALS, callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_102946209b82, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_102946209b82_step), globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c8b50638867e, step: None, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0a19fc28bed2, step: None, globals: FN_195_GLOBALS, callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ecc15cf6dafc, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07dac6429a40, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_4681c8b92e26, step: None, globals: FN_199_GLOBALS, callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0c8f0acb46f8, step: None, globals: FN_203_GLOBALS, callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bd17cf8c1d6d, step: None, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_619aebf7594c, step: None, globals: FN_238_GLOBALS, callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_06e18e3ee2ac, step: None, globals: FN_239_GLOBALS, callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_6cd958f5a37a, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9f9d3cf839e3, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3518150c1b9e, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_536d38c99ef0, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_020eb786c566, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_3674b1816d48, step: None, globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_b4fe935b5813, step: None, globals: FN_375_GLOBALS, callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_367c27ea6383, step: Some(ctb_wasm_sub_85899_99792_9::ChunkFns::f_367c27ea6383_step), globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ff22f5c8fd4d, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_110cd55eaa7a, step: None, globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_ce2b16679f95, step: None, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_476_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_509_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_510_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07978c2d51c1, step: None, globals: FN_192_GLOBALS, callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_50f50d9023b5, step: None, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5c1fc1d3a7c5, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ac53e25ffe97, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_514_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_65342b9df68a, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_4_GLOBALS, callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b3cea375d804, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f033f11b6e28, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63812f0c342e, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a092cf89e7f0, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a389100af5da, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9e345d67406c, step: None, globals: FN_12_GLOBALS, callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_33_GLOBALS, callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c28a8614cf4c, step: None, globals: FN_40_GLOBALS, callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_df7ae99ccb4e, step: None, globals: FN_41_GLOBALS, callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_57a59ae1d73c, step: None, globals: FN_42_GLOBALS, callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d5a37d12018f, step: None, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544_step), globals: FN_60_GLOBALS, callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_38165b4e9977, step: None, globals: FN_61_GLOBALS, callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab_step), globals: FN_63_GLOBALS, callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b3cea375d804, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_765986c3ab42, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1b7182ea67f6, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_dfa72274294b, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8719118dd87a, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f033f11b6e28, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63812f0c342e, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_73_GLOBALS, callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fa8f8ae09d49, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_fa8f8ae09d49_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_46cd4afef186, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_46cd4afef186_step), globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2f0187f188b1, step: None, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1d52d09412ed, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6a7120350e86, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bfebf3c39110, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7a999835efd8, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0f40370ab253, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2d37d0151a4b, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2d37d0151a4b_step), globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_64f6ae16f379, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_64f6ae16f379_step), globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8db473972ef2, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_8db473972ef2_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab_step), globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9f51cd0c4bd5, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f6747987ab99, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9eba63cf7ced, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9eba63cf7ced_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b56c6eb9e6b2, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_b56c6eb9e6b2_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e_step), globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c679114596bc, step: None, globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ed4d037da3c, step: None, globals: FN_144_GLOBALS, callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ed3f91e23729, step: None, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d5a37d12018f, step: None, globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3928a3ae449e, step: None, globals: FN_169_GLOBALS, callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9389bb02341d, step: None, globals: FN_170_GLOBALS, callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_171_GLOBALS, callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dee4d2c2a7f3, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_dee4d2c2a7f3_step), globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3eeee9cae650, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_37e9724b6bc6, step: None, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_af6e6b4be306, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_755fd49ff3f8, step: None, globals: FN_176_GLOBALS, callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_acffd3f931d9, step: None, globals: FN_179_GLOBALS, callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_04c09b9e4e8d, step: None, globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e0dbb4c25749, step: None, globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_30ccbe40b7ca, step: None, globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07f028410d83, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_1f267af7a814, step: None, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_53f314924573, step: None, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b7d80c9b5096, step: None, globals: FN_198_GLOBALS, callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e3398a772713, step: None, globals: FN_201_GLOBALS, callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_202_GLOBALS, callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e809547ae09e, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2023b3c2910a, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_22efee3cb534, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8fa8a13185b5, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8926cbb3f89b, step: None, globals: FN_215_GLOBALS, callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b94e7b5712d6, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2e789e4b6941, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_be2793a0cf3d, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b628ba0d8a8a, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_b628ba0d8a8a_step), globals: FN_225_GLOBALS, callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f26a1a69752e, step: None, globals: FN_226_GLOBALS, callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9ff16aba9fb7, step: None, globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_05ca1b50312b, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_05ca1b50312b_step), globals: FN_229_GLOBALS, callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bfcb5566f397, step: None, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_110dbc0ca747, step: None, globals: FN_231_GLOBALS, callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_192b42f39b91, step: None, globals: FN_232_GLOBALS, callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3951301054cf, step: None, globals: FN_233_GLOBALS, callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_57cef4532dcc, step: None, globals: FN_234_GLOBALS, callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_1edc2f5fef64, step: None, globals: FN_235_GLOBALS, callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9d83e1a2f3b9, step: None, globals: FN_236_GLOBALS, callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f55db4d3b2ec, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_f55db4d3b2ec_step), globals: FN_237_GLOBALS, callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8ab902086435, step: None, globals: FN_240_GLOBALS, callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ed57a825b057, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_ed57a825b057_step), globals: FN_241_GLOBALS, callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bed4f4528c3a, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bed4f4528c3a_step), globals: FN_242_GLOBALS, callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_923b22a31195, step: None, globals: FN_243_GLOBALS, callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_244_GLOBALS, callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c6d7c5850211, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c6d7c5850211_step), globals: FN_245_GLOBALS, callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_a9f78c6a20d1, step: None, globals: FN_246_GLOBALS, callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_247_GLOBALS, callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_134bec651ac3, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_134bec651ac3_step), globals: FN_248_GLOBALS, callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_587b8ce74919, step: None, globals: FN_249_GLOBALS, callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_250_GLOBALS, callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_251_GLOBALS, callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2045b80cdba1, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1_step), globals: FN_254_GLOBALS, callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1_step), globals: FN_255_GLOBALS, callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_87ade5bad1e2, step: None, globals: FN_256_GLOBALS, callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b3696505904c, step: None, globals: FN_259_GLOBALS, callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e23bb380a6b7, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7a91a463d4c6, step: None, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c1d1f3f34f9d, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c1d1f3f34f9d_step), globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_96fd90c2bc60, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_96fd90c2bc60_step), globals: FN_275_GLOBALS, callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e1088f2ddcca, step: None, globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_6678894ce4fa, step: None, globals: FN_277_GLOBALS, callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_73eb0b7207e9, step: None, globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d6dccb767068, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_862adaffa1c9, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_92c7f4d59ec7, step: None, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cf73a91c8978, step: None, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0e5b68203f91, step: None, globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_653f8e493d5c, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_84700a2e8e7e, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_faebe3f3a54b, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_4858055100c5, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_71640988240d, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68_step), globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_624f4c68ca6c, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_624f4c68ca6c_step), globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d92de55d0306, step: None, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_fd08228614ed, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be_step), globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc04a807032e, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_88f44cf4167e, step: None, globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d9c9f8270b7d, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_54ef300c235b, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_342697da796f, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_95c123c05a4e, step: None, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_13b7391674cd, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8fd9aa5e91eb, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_51b8db2f2f52, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3706e44a46e0, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_c6d70cbef676, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_facaaf664eb7, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ddf1989c87d3, step: None, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_09ed45fe95a6, step: None, globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b72fac9e6c53, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_7b7ae0943e02, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bf21c54646c8, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a0eca323df9a, step: None, globals: FN_371_GLOBALS, callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_6d901e44db7b, step: None, globals: FN_382_GLOBALS, callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_573be3cb8ece, step: None, globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_465786355d6e, step: None, globals: FN_386_GLOBALS, callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_2ba8964dd740, step: None, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_a0ec23cdcd85, step: None, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_7adad165e250, step: None, globals: FN_397_GLOBALS, callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_13ecf901dd51, step: None, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_e3a9a504bbe9, step: None, globals: FN_408_GLOBALS, callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c3eda34473ba, step: None, globals: FN_414_GLOBALS, callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_d59eb513b450, step: None, globals: FN_415_GLOBALS, callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_74359a6f2c85, step: None, globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0655e35bb51a, step: None, globals: FN_440_GLOBALS, callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_4484e7643202, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_4484e7643202_step), globals: FN_442_GLOBALS, callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_882a8217dc74, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_882a8217dc74_step), globals: FN_443_GLOBALS, callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0718394f7069, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_0718394f7069_step), globals: FN_444_GLOBALS, callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_502_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_75730cc396b6, step: None, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ca43eec73f7b, step: None, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2d73c45aa1b0, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dada9c9b0c26, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f610a02547cc, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_0714c6d49273, step: None, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_2_GLOBALS, callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b114806432b8, step: None, globals: FN_21_GLOBALS, callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_516_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_3_GLOBALS, callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f49caf54cdeb, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_89fe9b71c539, step: None, globals: FN_62_GLOBALS, callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d8fbbc8ebc77, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_beebc4230884, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_beebc4230884_step), globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c70e885f7826, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c70e885f7826_step), globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_445_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_488_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_513_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_a706929eb508, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_53aa0d80ca90, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_519_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5c8b97ad7d53, step: None, globals: FN_1_GLOBALS, callees: FN_1_CALLEES },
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
    (1116720u128, [0x72, 0x79, 0x8f, 0xf6, 0xda, 0x51, 0x7f, 0x28, 0x8e, 0xb1, 0x00, 0x1c, 0xda, 0xc9, 0xae, 0x90, 0x9f, 0x03, 0x9c, 0x9f, 0x8e, 0xc6, 0x76, 0x78, 0xc5, 0xa3, 0x88, 0x3e, 0x4a, 0x90, 0xe4, 0xb8]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590028830",
    accounting_version: 2u32,
    wasm_sha256: [0xda, 0xb3, 0x63, 0x30, 0xb2, 0x07, 0xd6, 0x4b, 0xed, 0x86, 0x48, 0xff, 0x67, 0x2e, 0x4c, 0x0a, 0x08, 0x3b, 0xc2, 0x49, 0x19, 0xc6, 0x1e, 0xea, 0x63, 0xf0, 0xfc, 0x57, 0x9c, 0x76, 0xb8, 0xa9],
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
    let g37: i32 = 0i32;
    let g38: i32 = 0i32;
    let g39: i32 = 0i32;
    let g40: i32 = 256i32;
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
    vm.heap_ptr = g40;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39];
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
            "__shadow_base" => self.vm.globals_i32.get(0usize).copied(),
            "__shadow_limit" => self.vm.globals_i32.get(1usize).copied(),
            "__shadow_sp" => self.vm.globals_i32.get(2usize).copied(),
            "__sl_inited" => self.vm.globals_i32.get(3usize).copied(),
            "__c_0" => self.vm.globals_i32.get(4usize).copied(),
            "__c_1" => self.vm.globals_i32.get(5usize).copied(),
            "__c_2" => self.vm.globals_i32.get(6usize).copied(),
            "__c_3" => self.vm.globals_i32.get(7usize).copied(),
            "__c_4" => self.vm.globals_i32.get(8usize).copied(),
            "__c_5" => self.vm.globals_i32.get(9usize).copied(),
            "__c_6" => self.vm.globals_i32.get(10usize).copied(),
            "__c_7" => self.vm.globals_i32.get(11usize).copied(),
            "__c_8" => self.vm.globals_i32.get(12usize).copied(),
            "__c_9" => self.vm.globals_i32.get(13usize).copied(),
            "__c_10" => self.vm.globals_i32.get(14usize).copied(),
            "__c_11" => self.vm.globals_i32.get(15usize).copied(),
            "__c_12" => self.vm.globals_i32.get(16usize).copied(),
            "__c_13" => self.vm.globals_i32.get(17usize).copied(),
            "__c_14" => self.vm.globals_i32.get(18usize).copied(),
            "__c_15" => self.vm.globals_i32.get(19usize).copied(),
            "__c_16" => self.vm.globals_i32.get(20usize).copied(),
            "__c_17" => self.vm.globals_i32.get(21usize).copied(),
            "__c_18" => self.vm.globals_i32.get(22usize).copied(),
            "__c_19" => self.vm.globals_i32.get(23usize).copied(),
            "__c_20" => self.vm.globals_i32.get(24usize).copied(),
            "__c_21" => self.vm.globals_i32.get(25usize).copied(),
            "__c_22" => self.vm.globals_i32.get(26usize).copied(),
            "__c_23" => self.vm.globals_i32.get(27usize).copied(),
            "__c_24" => self.vm.globals_i32.get(28usize).copied(),
            "__c_25" => self.vm.globals_i32.get(29usize).copied(),
            "__c_26" => self.vm.globals_i32.get(30usize).copied(),
            "__c_27" => self.vm.globals_i32.get(31usize).copied(),
            "__c_28" => self.vm.globals_i32.get(32usize).copied(),
            "__c_29" => self.vm.globals_i32.get(33usize).copied(),
            "__c_30" => self.vm.globals_i32.get(34usize).copied(),
            "__c_31" => self.vm.globals_i32.get(35usize).copied(),
            "__c_32" => self.vm.globals_i32.get(36usize).copied(),
            "__c_33" => self.vm.globals_i32.get(37usize).copied(),
            "__c_34" => self.vm.globals_i32.get(38usize).copied(),
            "__c_35" => self.vm.globals_i32.get(39usize).copied(),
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

const FN_0_GLOBALS: &[usize] = &[0usize, 2usize, 1usize];
const FN_0_CALLEES: &[usize] = &[180usize];
const FN_1_GLOBALS: &[usize] = &[3usize, 2usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize];
const FN_1_CALLEES: &[usize] = &[180usize];
const FN_2_GLOBALS: &[usize] = &[2usize];
const FN_2_CALLEES: &[usize] = &[0usize, 180usize];
const FN_3_GLOBALS: &[usize] = &[2usize];
const FN_3_CALLEES: &[usize] = &[0usize, 180usize];
const FN_4_GLOBALS: &[usize] = &[2usize];
const FN_4_CALLEES: &[usize] = &[0usize, 180usize];
const FN_5_GLOBALS: &[usize] = &[2usize];
const FN_5_CALLEES: &[usize] = &[0usize, 180usize];
const FN_6_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_6_CALLEES: &[usize] = &[0usize, 180usize];
const FN_7_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_7_CALLEES: &[usize] = &[0usize, 8usize, 180usize];
const FN_8_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_8_CALLEES: &[usize] = &[0usize, 9usize, 180usize];
const FN_9_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_9_CALLEES: &[usize] = &[0usize, 0usize, 180usize];
const FN_10_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_10_CALLEES: &[usize] = &[0usize, 10usize, 180usize];
const FN_11_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_11_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_12_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_12_CALLEES: &[usize] = &[0usize, 5usize, 180usize];
const FN_13_GLOBALS: &[usize] = &[2usize];
const FN_13_CALLEES: &[usize] = &[0usize, 163usize];
const FN_14_GLOBALS: &[usize] = &[2usize];
const FN_14_CALLEES: &[usize] = &[0usize, 163usize];
const FN_15_GLOBALS: &[usize] = &[2usize];
const FN_15_CALLEES: &[usize] = &[0usize];
const FN_16_GLOBALS: &[usize] = &[2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_GLOBALS: &[usize] = &[2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_GLOBALS: &[usize] = &[2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 2usize];
const FN_19_GLOBALS: &[usize] = &[2usize];
const FN_19_CALLEES: &[usize] = &[0usize, 180usize];
const FN_20_GLOBALS: &[usize] = &[2usize];
const FN_20_CALLEES: &[usize] = &[0usize, 180usize];
const FN_21_GLOBALS: &[usize] = &[2usize];
const FN_21_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 180usize];
const FN_22_GLOBALS: &[usize] = &[2usize];
const FN_22_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_23_GLOBALS: &[usize] = &[2usize];
const FN_23_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_24_GLOBALS: &[usize] = &[2usize];
const FN_24_CALLEES: &[usize] = &[0usize, 5usize];
const FN_25_GLOBALS: &[usize] = &[2usize];
const FN_25_CALLEES: &[usize] = &[0usize, 1usize];
const FN_26_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_26_CALLEES: &[usize] = &[0usize, 163usize];
const FN_27_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_27_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 180usize];
const FN_28_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_28_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 180usize];
const FN_29_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_29_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 180usize];
const FN_30_GLOBALS: &[usize] = &[2usize];
const FN_30_CALLEES: &[usize] = &[0usize, 180usize];
const FN_31_GLOBALS: &[usize] = &[2usize];
const FN_31_CALLEES: &[usize] = &[0usize, 180usize];
const FN_32_GLOBALS: &[usize] = &[2usize];
const FN_32_CALLEES: &[usize] = &[0usize, 180usize];
const FN_33_GLOBALS: &[usize] = &[2usize];
const FN_33_CALLEES: &[usize] = &[0usize, 180usize];
const FN_34_GLOBALS: &[usize] = &[2usize];
const FN_34_CALLEES: &[usize] = &[0usize, 1usize, 164usize, 0usize, 180usize];
const FN_35_GLOBALS: &[usize] = &[2usize];
const FN_35_CALLEES: &[usize] = &[0usize, 0usize, 164usize, 1usize, 180usize];
const FN_36_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_36_CALLEES: &[usize] = &[0usize, 180usize, 19usize];
const FN_37_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_37_CALLEES: &[usize] = &[0usize, 180usize, 20usize];
const FN_38_GLOBALS: &[usize] = &[2usize];
const FN_38_CALLEES: &[usize] = &[0usize, 19usize, 164usize, 20usize, 17usize];
const FN_39_GLOBALS: &[usize] = &[2usize];
const FN_39_CALLEES: &[usize] = &[0usize, 20usize, 164usize, 19usize, 17usize];
const FN_40_GLOBALS: &[usize] = &[2usize];
const FN_40_CALLEES: &[usize] = &[0usize, 165usize];
const FN_41_GLOBALS: &[usize] = &[2usize];
const FN_41_CALLEES: &[usize] = &[0usize, 165usize];
const FN_42_GLOBALS: &[usize] = &[2usize];
const FN_42_CALLEES: &[usize] = &[0usize, 165usize];
const FN_43_GLOBALS: &[usize] = &[2usize];
const FN_43_CALLEES: &[usize] = &[0usize, 0usize, 164usize];
const FN_44_GLOBALS: &[usize] = &[2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 1usize, 180usize, 164usize];
const FN_45_GLOBALS: &[usize] = &[2usize, 11usize, 5usize];
const FN_45_CALLEES: &[usize] = &[0usize, 163usize, 180usize, 2usize, 181usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 166usize];
const FN_46_GLOBALS: &[usize] = &[2usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 180usize];
const FN_47_GLOBALS: &[usize] = &[2usize];
const FN_47_CALLEES: &[usize] = &[0usize, 26usize, 180usize];
const FN_48_GLOBALS: &[usize] = &[2usize];
const FN_48_CALLEES: &[usize] = &[0usize, 13usize];
const FN_49_GLOBALS: &[usize] = &[2usize];
const FN_49_CALLEES: &[usize] = &[0usize, 14usize];
const FN_50_GLOBALS: &[usize] = &[2usize];
const FN_50_CALLEES: &[usize] = &[0usize, 15usize];
const FN_51_GLOBALS: &[usize] = &[2usize];
const FN_51_CALLEES: &[usize] = &[0usize, 27usize];
const FN_52_GLOBALS: &[usize] = &[2usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_GLOBALS: &[usize] = &[2usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_GLOBALS: &[usize] = &[2usize];
const FN_54_CALLEES: &[usize] = &[0usize, 28usize];
const FN_55_GLOBALS: &[usize] = &[2usize];
const FN_55_CALLEES: &[usize] = &[0usize, 21usize];
const FN_56_GLOBALS: &[usize] = &[2usize];
const FN_56_CALLEES: &[usize] = &[0usize, 22usize];
const FN_57_GLOBALS: &[usize] = &[2usize];
const FN_57_CALLEES: &[usize] = &[0usize];
const FN_58_GLOBALS: &[usize] = &[2usize];
const FN_58_CALLEES: &[usize] = &[0usize, 180usize];
const FN_59_GLOBALS: &[usize] = &[2usize];
const FN_59_CALLEES: &[usize] = &[0usize, 180usize];
const FN_60_GLOBALS: &[usize] = &[2usize];
const FN_60_CALLEES: &[usize] = &[0usize, 0usize];
const FN_61_GLOBALS: &[usize] = &[2usize];
const FN_61_CALLEES: &[usize] = &[0usize];
const FN_62_GLOBALS: &[usize] = &[2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 180usize];
const FN_63_GLOBALS: &[usize] = &[2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 2usize];
const FN_64_GLOBALS: &[usize] = &[2usize];
const FN_64_CALLEES: &[usize] = &[0usize, 180usize];
const FN_65_GLOBALS: &[usize] = &[2usize];
const FN_65_CALLEES: &[usize] = &[0usize, 180usize];
const FN_66_GLOBALS: &[usize] = &[2usize];
const FN_66_CALLEES: &[usize] = &[0usize, 180usize];
const FN_67_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_67_CALLEES: &[usize] = &[0usize, 13usize, 180usize];
const FN_68_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 15usize, 180usize, 14usize];
const FN_69_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_69_CALLEES: &[usize] = &[0usize, 180usize];
const FN_70_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_70_CALLEES: &[usize] = &[0usize, 21usize, 180usize, 11usize];
const FN_71_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_71_CALLEES: &[usize] = &[0usize, 180usize];
const FN_72_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_72_CALLEES: &[usize] = &[0usize, 8usize, 180usize];
const FN_73_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_73_CALLEES: &[usize] = &[0usize, 9usize, 180usize];
const FN_74_GLOBALS: &[usize] = &[2usize];
const FN_74_CALLEES: &[usize] = &[0usize, 167usize];
const FN_75_GLOBALS: &[usize] = &[2usize];
const FN_75_CALLEES: &[usize] = &[0usize, 167usize];
const FN_76_GLOBALS: &[usize] = &[2usize];
const FN_76_CALLEES: &[usize] = &[0usize];
const FN_77_GLOBALS: &[usize] = &[2usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_GLOBALS: &[usize] = &[2usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_GLOBALS: &[usize] = &[2usize];
const FN_79_CALLEES: &[usize] = &[0usize, 40usize];
const FN_80_GLOBALS: &[usize] = &[2usize];
const FN_80_CALLEES: &[usize] = &[0usize, 14usize, 6usize, 13usize];
const FN_81_GLOBALS: &[usize] = &[2usize];
const FN_81_CALLEES: &[usize] = &[0usize, 14usize, 7usize, 13usize];
const FN_82_GLOBALS: &[usize] = &[2usize];
const FN_82_CALLEES: &[usize] = &[0usize, 14usize, 8usize, 13usize];
const FN_83_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_83_CALLEES: &[usize] = &[0usize, 45usize];
const FN_84_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_84_CALLEES: &[usize] = &[0usize, 15usize, 14usize, 7usize];
const FN_85_GLOBALS: &[usize] = &[2usize, 21usize, 18usize, 4usize];
const FN_85_CALLEES: &[usize] = &[0usize, 167usize, 180usize, 26usize];
const FN_86_GLOBALS: &[usize] = &[2usize];
const FN_86_CALLEES: &[usize] = &[0usize, 44usize];
const FN_87_GLOBALS: &[usize] = &[2usize];
const FN_87_CALLEES: &[usize] = &[0usize, 45usize];
const FN_88_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_88_CALLEES: &[usize] = &[0usize, 167usize, 27usize, 11usize, 8usize, 15usize, 0usize, 3usize];
const FN_89_GLOBALS: &[usize] = &[2usize, 18usize, 21usize, 20usize];
const FN_89_CALLEES: &[usize] = &[0usize, 167usize];
const FN_90_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_90_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 180usize];
const FN_91_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_91_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 180usize];
const FN_92_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_92_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 180usize];
const FN_93_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize, 4usize];
const FN_93_CALLEES: &[usize] = &[0usize, 167usize, 180usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_94_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize];
const FN_94_CALLEES: &[usize] = &[0usize, 167usize, 180usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_95_GLOBALS: &[usize] = &[2usize];
const FN_95_CALLEES: &[usize] = &[0usize, 55usize, 15usize, 180usize, 44usize, 45usize];
const FN_96_GLOBALS: &[usize] = &[2usize];
const FN_96_CALLEES: &[usize] = &[0usize, 180usize];
const FN_97_GLOBALS: &[usize] = &[2usize];
const FN_97_CALLEES: &[usize] = &[0usize, 180usize];
const FN_98_GLOBALS: &[usize] = &[2usize];
const FN_98_CALLEES: &[usize] = &[0usize, 180usize];
const FN_99_GLOBALS: &[usize] = &[2usize];
const FN_99_CALLEES: &[usize] = &[0usize, 180usize];
const FN_100_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_100_CALLEES: &[usize] = &[0usize, 180usize, 14usize, 19usize, 13usize];
const FN_101_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_101_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 164usize, 1usize, 2usize];
const FN_102_GLOBALS: &[usize] = &[2usize];
const FN_102_CALLEES: &[usize] = &[0usize, 14usize, 10usize];
const FN_103_GLOBALS: &[usize] = &[2usize];
const FN_103_CALLEES: &[usize] = &[0usize, 14usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[2usize];
const FN_104_CALLEES: &[usize] = &[0usize, 14usize, 12usize];
const FN_105_GLOBALS: &[usize] = &[2usize, 21usize];
const FN_105_CALLEES: &[usize] = &[0usize, 167usize];
const FN_106_GLOBALS: &[usize] = &[2usize];
const FN_106_CALLEES: &[usize] = &[0usize, 28usize];
const FN_107_GLOBALS: &[usize] = &[2usize];
const FN_107_CALLEES: &[usize] = &[0usize, 51usize];
const FN_108_GLOBALS: &[usize] = &[2usize];
const FN_108_CALLEES: &[usize] = &[0usize, 52usize];
const FN_109_GLOBALS: &[usize] = &[2usize];
const FN_109_CALLEES: &[usize] = &[0usize, 53usize];
const FN_110_GLOBALS: &[usize] = &[2usize];
const FN_110_CALLEES: &[usize] = &[0usize, 54usize];
const FN_111_GLOBALS: &[usize] = &[2usize];
const FN_111_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_112_GLOBALS: &[usize] = &[2usize];
const FN_112_CALLEES: &[usize] = &[0usize, 55usize];
const FN_113_GLOBALS: &[usize] = &[2usize];
const FN_113_CALLEES: &[usize] = &[0usize, 56usize];
const FN_114_GLOBALS: &[usize] = &[2usize];
const FN_114_CALLEES: &[usize] = &[0usize, 60usize];
const FN_115_GLOBALS: &[usize] = &[2usize];
const FN_115_CALLEES: &[usize] = &[0usize, 61usize];
const FN_116_GLOBALS: &[usize] = &[2usize];
const FN_116_CALLEES: &[usize] = &[0usize, 2usize, 23usize, 11usize];
const FN_117_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_117_CALLEES: &[usize] = &[0usize, 35usize, 180usize];
const FN_118_GLOBALS: &[usize] = &[2usize];
const FN_118_CALLEES: &[usize] = &[0usize];
const FN_119_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_119_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 180usize];
const FN_120_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_120_CALLEES: &[usize] = &[0usize, 180usize];
const FN_121_GLOBALS: &[usize] = &[2usize];
const FN_121_CALLEES: &[usize] = &[0usize, 37usize];
const FN_122_GLOBALS: &[usize] = &[2usize];
const FN_122_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 180usize, 71usize];
const FN_123_GLOBALS: &[usize] = &[2usize];
const FN_123_CALLEES: &[usize] = &[0usize, 27usize, 39usize, 15usize, 71usize];
const FN_124_GLOBALS: &[usize] = &[2usize];
const FN_124_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_125_GLOBALS: &[usize] = &[2usize];
const FN_125_CALLEES: &[usize] = &[0usize, 5usize];
const FN_126_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_126_CALLEES: &[usize] = &[0usize, 180usize, 23usize, 1usize, 0usize];
const FN_127_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_127_CALLEES: &[usize] = &[0usize, 180usize, 42usize];
const FN_128_GLOBALS: &[usize] = &[2usize, 18usize, 4usize, 21usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 180usize, 0usize, 163usize, 19usize, 28usize];
const FN_129_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_129_CALLEES: &[usize] = &[0usize, 43usize, 180usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_130_CALLEES: &[usize] = &[0usize, 43usize, 180usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 180usize, 5usize];
const FN_132_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_132_CALLEES: &[usize] = &[0usize, 44usize, 180usize, 21usize];
const FN_133_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_133_CALLEES: &[usize] = &[0usize, 44usize, 180usize, 22usize];
const FN_134_GLOBALS: &[usize] = &[2usize];
const FN_134_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 24usize, 1usize, 8usize, 0usize, 0usize, 1usize, 182usize, 71usize];
const FN_135_GLOBALS: &[usize] = &[2usize];
const FN_135_CALLEES: &[usize] = &[0usize, 2usize, 23usize];
const FN_136_GLOBALS: &[usize] = &[2usize];
const FN_136_CALLEES: &[usize] = &[0usize, 73usize, 183usize];
const FN_137_GLOBALS: &[usize] = &[2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 168usize];
const FN_138_GLOBALS: &[usize] = &[2usize];
const FN_138_CALLEES: &[usize] = &[0usize, 168usize];
const FN_139_GLOBALS: &[usize] = &[2usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_GLOBALS: &[usize] = &[2usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_GLOBALS: &[usize] = &[2usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[2usize];
const FN_142_CALLEES: &[usize] = &[0usize, 74usize];
const FN_143_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_143_CALLEES: &[usize] = &[0usize, 36usize, 180usize];
const FN_144_GLOBALS: &[usize] = &[2usize];
const FN_144_CALLEES: &[usize] = &[0usize, 180usize];
const FN_145_GLOBALS: &[usize] = &[2usize];
const FN_145_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 8usize, 1usize, 0usize, 182usize];
const FN_146_GLOBALS: &[usize] = &[2usize];
const FN_146_CALLEES: &[usize] = &[0usize, 12usize, 23usize, 1usize, 2usize, 8usize, 1usize, 182usize, 35usize];
const FN_147_GLOBALS: &[usize] = &[2usize];
const FN_147_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 25usize, 23usize, 24usize, 0usize, 8usize, 0usize, 0usize, 182usize, 35usize];
const FN_148_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_148_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_149_GLOBALS: &[usize] = &[2usize];
const FN_149_CALLEES: &[usize] = &[0usize, 50usize, 84usize];
const FN_150_GLOBALS: &[usize] = &[2usize];
const FN_150_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_151_GLOBALS: &[usize] = &[2usize];
const FN_151_CALLEES: &[usize] = &[0usize, 24usize, 2usize, 23usize];
const FN_152_GLOBALS: &[usize] = &[2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 23usize, 25usize, 2usize, 1usize, 8usize, 0usize, 182usize, 35usize, 1usize, 164usize, 0usize, 0usize, 170usize, 24usize, 171usize, 87usize];
const FN_153_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_153_CALLEES: &[usize] = &[0usize, 36usize, 180usize, 88usize, 71usize];
const FN_154_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_154_CALLEES: &[usize] = &[0usize, 36usize, 180usize, 88usize, 71usize];
const FN_155_GLOBALS: &[usize] = &[2usize];
const FN_155_CALLEES: &[usize] = &[0usize, 90usize, 51usize, 84usize, 180usize];
const FN_156_GLOBALS: &[usize] = &[2usize];
const FN_156_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_157_GLOBALS: &[usize] = &[2usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_GLOBALS: &[usize] = &[2usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_GLOBALS: &[usize] = &[2usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_GLOBALS: &[usize] = &[2usize];
const FN_160_CALLEES: &[usize] = &[0usize];
const FN_161_GLOBALS: &[usize] = &[2usize];
const FN_161_CALLEES: &[usize] = &[0usize, 36usize];
const FN_162_GLOBALS: &[usize] = &[2usize];
const FN_162_CALLEES: &[usize] = &[0usize, 89usize];
const FN_163_GLOBALS: &[usize] = &[2usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_GLOBALS: &[usize] = &[2usize];
const FN_164_CALLEES: &[usize] = &[0usize, 90usize];
const FN_165_GLOBALS: &[usize] = &[2usize];
const FN_165_CALLEES: &[usize] = &[0usize, 91usize];
const FN_166_GLOBALS: &[usize] = &[2usize];
const FN_166_CALLEES: &[usize] = &[0usize, 180usize];
const FN_167_GLOBALS: &[usize] = &[2usize];
const FN_167_CALLEES: &[usize] = &[0usize, 180usize];
const FN_168_GLOBALS: &[usize] = &[2usize];
const FN_168_CALLEES: &[usize] = &[0usize, 0usize];
const FN_169_GLOBALS: &[usize] = &[2usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_170_GLOBALS: &[usize] = &[2usize];
const FN_170_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_171_GLOBALS: &[usize] = &[2usize];
const FN_171_CALLEES: &[usize] = &[0usize, 180usize];
const FN_172_GLOBALS: &[usize] = &[2usize];
const FN_172_CALLEES: &[usize] = &[0usize, 55usize];
const FN_173_GLOBALS: &[usize] = &[2usize];
const FN_173_CALLEES: &[usize] = &[0usize];
const FN_174_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_174_CALLEES: &[usize] = &[0usize, 59usize, 2usize, 8usize];
const FN_175_GLOBALS: &[usize] = &[2usize];
const FN_175_CALLEES: &[usize] = &[0usize];
const FN_176_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_176_CALLEES: &[usize] = &[0usize, 61usize, 2usize, 8usize];
const FN_177_GLOBALS: &[usize] = &[2usize];
const FN_177_CALLEES: &[usize] = &[0usize, 54usize, 10usize, 164usize, 165usize, 1usize];
const FN_178_GLOBALS: &[usize] = &[2usize];
const FN_178_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 172usize, 0usize, 164usize, 165usize, 54usize, 10usize, 20usize, 184usize, 173usize];
const FN_179_GLOBALS: &[usize] = &[2usize];
const FN_179_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 182usize];
const FN_180_GLOBALS: &[usize] = &[2usize];
const FN_180_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 182usize];
const FN_181_GLOBALS: &[usize] = &[2usize];
const FN_181_CALLEES: &[usize] = &[0usize, 3usize, 180usize, 26usize, 174usize, 1usize, 175usize, 176usize, 177usize, 0usize, 19usize, 17usize, 172usize, 165usize, 2usize, 53usize, 1usize];
const FN_182_GLOBALS: &[usize] = &[2usize];
const FN_182_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 174usize, 180usize, 3usize, 178usize, 179usize, 176usize, 1usize, 0usize, 182usize];
const FN_183_GLOBALS: &[usize] = &[2usize];
const FN_183_CALLEES: &[usize] = &[0usize, 60usize, 55usize, 180usize];
const FN_184_GLOBALS: &[usize] = &[2usize];
const FN_184_CALLEES: &[usize] = &[0usize, 66usize, 55usize, 180usize];
const FN_185_GLOBALS: &[usize] = &[2usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 55usize, 3usize, 26usize, 57usize, 60usize, 61usize, 182usize];
const FN_186_GLOBALS: &[usize] = &[2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 55usize, 3usize, 60usize, 182usize];
const FN_187_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_187_CALLEES: &[usize] = &[0usize, 163usize, 55usize, 56usize, 180usize, 13usize, 3usize, 12usize, 8usize, 165usize, 1usize, 20usize, 2usize, 24usize, 182usize];
const FN_188_GLOBALS: &[usize] = &[2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_GLOBALS: &[usize] = &[2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_190_GLOBALS: &[usize] = &[2usize];
const FN_190_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 55usize, 3usize, 6usize, 4usize, 26usize, 177usize, 165usize, 173usize, 2usize, 182usize];
const FN_191_GLOBALS: &[usize] = &[2usize];
const FN_191_CALLEES: &[usize] = &[0usize, 60usize];
const FN_192_GLOBALS: &[usize] = &[2usize];
const FN_192_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize];
const FN_193_GLOBALS: &[usize] = &[2usize];
const FN_193_CALLEES: &[usize] = &[0usize, 27usize, 69usize, 0usize];
const FN_194_GLOBALS: &[usize] = &[2usize];
const FN_194_CALLEES: &[usize] = &[0usize, 3usize, 180usize, 27usize, 60usize, 1usize];
const FN_195_GLOBALS: &[usize] = &[2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 180usize, 7usize, 1usize, 182usize, 9usize, 2usize];
const FN_196_GLOBALS: &[usize] = &[2usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 180usize, 27usize, 60usize, 13usize, 182usize, 3usize];
const FN_197_GLOBALS: &[usize] = &[2usize];
const FN_197_CALLEES: &[usize] = &[0usize, 1usize, 180usize, 27usize, 60usize, 61usize, 62usize, 7usize, 182usize, 164usize, 184usize, 2usize];
const FN_198_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_198_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 180usize, 19usize, 0usize, 17usize];
const FN_199_GLOBALS: &[usize] = &[2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 180usize, 1usize, 5usize, 70usize, 7usize, 182usize, 164usize, 184usize, 173usize, 177usize, 2usize];
const FN_200_GLOBALS: &[usize] = &[2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 26usize, 174usize, 175usize, 176usize, 177usize];
const FN_201_GLOBALS: &[usize] = &[2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 180usize, 12usize, 180usize, 181usize, 7usize, 26usize, 5usize, 0usize, 182usize];
const FN_202_GLOBALS: &[usize] = &[2usize];
const FN_202_CALLEES: &[usize] = &[0usize, 54usize];
const FN_203_GLOBALS: &[usize] = &[2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 3usize];
const FN_204_GLOBALS: &[usize] = &[2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 13usize, 180usize];
const FN_205_GLOBALS: &[usize] = &[2usize];
const FN_205_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 27usize, 3usize, 1usize, 182usize, 2usize, 13usize, 182usize];
const FN_206_GLOBALS: &[usize] = &[2usize];
const FN_206_CALLEES: &[usize] = &[0usize, 180usize, 2usize, 0usize, 1usize, 13usize, 4usize, 27usize, 182usize];
const FN_207_GLOBALS: &[usize] = &[2usize];
const FN_207_CALLEES: &[usize] = &[0usize, 53usize];
const FN_208_GLOBALS: &[usize] = &[2usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_GLOBALS: &[usize] = &[2usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_GLOBALS: &[usize] = &[2usize];
const FN_210_CALLEES: &[usize] = &[0usize];
const FN_211_GLOBALS: &[usize] = &[2usize];
const FN_211_CALLEES: &[usize] = &[0usize];
const FN_212_GLOBALS: &[usize] = &[2usize];
const FN_212_CALLEES: &[usize] = &[0usize];
const FN_213_GLOBALS: &[usize] = &[2usize];
const FN_213_CALLEES: &[usize] = &[0usize];
const FN_214_GLOBALS: &[usize] = &[2usize];
const FN_214_CALLEES: &[usize] = &[0usize, 178usize, 179usize, 175usize];
const FN_215_GLOBALS: &[usize] = &[2usize];
const FN_215_CALLEES: &[usize] = &[0usize, 60usize];
const FN_216_GLOBALS: &[usize] = &[2usize];
const FN_216_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 1usize, 27usize, 60usize];
const FN_217_GLOBALS: &[usize] = &[2usize];
const FN_217_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize, 1usize, 8usize];
const FN_218_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 180usize, 3usize, 2usize, 13usize, 4usize, 182usize];
const FN_219_GLOBALS: &[usize] = &[2usize];
const FN_219_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 3usize, 55usize, 2usize, 13usize, 4usize, 182usize];
const FN_220_GLOBALS: &[usize] = &[2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 13usize, 3usize, 8usize, 180usize, 182usize];
const FN_221_GLOBALS: &[usize] = &[2usize];
const FN_221_CALLEES: &[usize] = &[0usize, 27usize, 1usize, 13usize, 4usize, 182usize];
const FN_222_GLOBALS: &[usize] = &[2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 81usize, 13usize, 2usize, 1usize, 3usize, 182usize, 1usize, 13usize, 184usize, 180usize];
const FN_223_GLOBALS: &[usize] = &[2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 104usize];
const FN_224_GLOBALS: &[usize] = &[2usize];
const FN_224_CALLEES: &[usize] = &[0usize];
const FN_225_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_225_CALLEES: &[usize] = &[0usize, 64usize, 185usize, 65usize, 180usize, 79usize];
const FN_226_GLOBALS: &[usize] = &[2usize];
const FN_226_CALLEES: &[usize] = &[0usize, 185usize];
const FN_227_GLOBALS: &[usize] = &[2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 27usize, 60usize, 1usize, 78usize, 0usize, 0usize, 2usize];
const FN_228_GLOBALS: &[usize] = &[2usize];
const FN_228_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 3usize, 4usize, 7usize];
const FN_229_GLOBALS: &[usize] = &[2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 3usize];
const FN_230_GLOBALS: &[usize] = &[2usize];
const FN_230_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_231_GLOBALS: &[usize] = &[2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_232_GLOBALS: &[usize] = &[2usize];
const FN_232_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_233_GLOBALS: &[usize] = &[2usize];
const FN_233_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_234_GLOBALS: &[usize] = &[2usize];
const FN_234_CALLEES: &[usize] = &[0usize, 43usize, 73usize, 180usize];
const FN_235_GLOBALS: &[usize] = &[2usize];
const FN_235_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 73usize];
const FN_236_GLOBALS: &[usize] = &[2usize];
const FN_236_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 13usize, 73usize];
const FN_237_GLOBALS: &[usize] = &[2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 6usize, 73usize];
const FN_238_GLOBALS: &[usize] = &[2usize];
const FN_238_CALLEES: &[usize] = &[0usize, 180usize, 7usize, 72usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_239_GLOBALS: &[usize] = &[2usize];
const FN_239_CALLEES: &[usize] = &[0usize, 180usize, 7usize, 72usize, 5usize, 3usize, 7usize, 4usize, 0usize, 8usize];
const FN_240_GLOBALS: &[usize] = &[2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 180usize, 3usize, 182usize];
const FN_241_GLOBALS: &[usize] = &[2usize];
const FN_241_CALLEES: &[usize] = &[0usize, 180usize, 163usize, 73usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 182usize, 95usize];
const FN_242_GLOBALS: &[usize] = &[2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 13usize, 1usize, 3usize, 182usize, 95usize];
const FN_243_GLOBALS: &[usize] = &[2usize];
const FN_243_CALLEES: &[usize] = &[0usize, 7usize, 180usize, 72usize, 163usize, 9usize, 4usize, 4usize];
const FN_244_GLOBALS: &[usize] = &[2usize];
const FN_244_CALLEES: &[usize] = &[0usize, 82usize, 98usize];
const FN_245_GLOBALS: &[usize] = &[2usize];
const FN_245_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 96usize, 185usize, 80usize];
const FN_246_GLOBALS: &[usize] = &[2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 180usize, 72usize, 163usize, 9usize, 4usize, 13usize, 73usize, 10usize, 1usize];
const FN_247_GLOBALS: &[usize] = &[2usize];
const FN_247_CALLEES: &[usize] = &[0usize, 82usize, 101usize];
const FN_248_GLOBALS: &[usize] = &[2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 85usize, 180usize, 97usize, 185usize, 1usize, 96usize, 80usize];
const FN_249_GLOBALS: &[usize] = &[2usize];
const FN_249_CALLEES: &[usize] = &[0usize, 180usize];
const FN_250_GLOBALS: &[usize] = &[2usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_GLOBALS: &[usize] = &[2usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_GLOBALS: &[usize] = &[2usize];
const FN_252_CALLEES: &[usize] = &[0usize, 64usize];
const FN_253_GLOBALS: &[usize] = &[2usize];
const FN_253_CALLEES: &[usize] = &[0usize, 65usize, 180usize];
const FN_254_GLOBALS: &[usize] = &[2usize];
const FN_254_CALLEES: &[usize] = &[0usize, 180usize, 109usize];
const FN_255_GLOBALS: &[usize] = &[2usize];
const FN_255_CALLEES: &[usize] = &[0usize, 180usize, 104usize];
const FN_256_GLOBALS: &[usize] = &[2usize];
const FN_256_CALLEES: &[usize] = &[0usize, 180usize, 7usize, 5usize, 27usize, 1usize, 182usize];
const FN_257_GLOBALS: &[usize] = &[2usize];
const FN_257_CALLEES: &[usize] = &[0usize, 27usize, 180usize];
const FN_258_GLOBALS: &[usize] = &[2usize];
const FN_258_CALLEES: &[usize] = &[0usize, 26usize, 180usize];
const FN_259_GLOBALS: &[usize] = &[2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 13usize, 92usize, 3usize, 182usize];
const FN_260_GLOBALS: &[usize] = &[2usize];
const FN_260_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_261_GLOBALS: &[usize] = &[2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 176usize];
const FN_262_GLOBALS: &[usize] = &[2usize];
const FN_262_CALLEES: &[usize] = &[0usize, 163usize];
const FN_263_GLOBALS: &[usize] = &[2usize];
const FN_263_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 182usize];
const FN_264_GLOBALS: &[usize] = &[2usize];
const FN_264_CALLEES: &[usize] = &[0usize, 183usize];
const FN_265_GLOBALS: &[usize] = &[2usize];
const FN_265_CALLEES: &[usize] = &[0usize, 111usize];
const FN_266_GLOBALS: &[usize] = &[2usize, 29usize, 30usize];
const FN_266_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_267_GLOBALS: &[usize] = &[2usize];
const FN_267_CALLEES: &[usize] = &[0usize, 180usize, 163usize, 7usize, 4usize, 28usize, 5usize, 2usize, 27usize, 182usize, 1usize];
const FN_268_GLOBALS: &[usize] = &[2usize];
const FN_268_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 5usize, 7usize, 2usize, 114usize, 5usize, 182usize, 7usize];
const FN_269_GLOBALS: &[usize] = &[2usize];
const FN_269_CALLEES: &[usize] = &[0usize, 72usize, 0usize];
const FN_270_GLOBALS: &[usize] = &[2usize];
const FN_270_CALLEES: &[usize] = &[0usize, 0usize];
const FN_271_GLOBALS: &[usize] = &[2usize];
const FN_271_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 182usize];
const FN_272_GLOBALS: &[usize] = &[2usize];
const FN_272_CALLEES: &[usize] = &[0usize, 4usize, 27usize, 180usize, 112usize];
const FN_273_GLOBALS: &[usize] = &[2usize];
const FN_273_CALLEES: &[usize] = &[0usize, 4usize, 27usize, 180usize, 112usize, 13usize, 4usize, 3usize, 182usize, 1usize];
const FN_274_GLOBALS: &[usize] = &[2usize];
const FN_274_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 4usize, 3usize, 182usize];
const FN_275_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_275_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 113usize];
const FN_276_GLOBALS: &[usize] = &[2usize, 29usize, 30usize];
const FN_276_CALLEES: &[usize] = &[0usize, 72usize, 5usize, 3usize];
const FN_277_GLOBALS: &[usize] = &[2usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 178usize, 179usize, 175usize];
const FN_278_GLOBALS: &[usize] = &[2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 180usize, 4usize, 5usize, 2usize, 182usize];
const FN_279_GLOBALS: &[usize] = &[2usize];
const FN_279_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 180usize, 3usize, 183usize, 182usize];
const FN_280_GLOBALS: &[usize] = &[2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 180usize, 120usize];
const FN_281_GLOBALS: &[usize] = &[2usize];
const FN_281_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_282_GLOBALS: &[usize] = &[2usize];
const FN_282_CALLEES: &[usize] = &[0usize, 60usize];
const FN_283_GLOBALS: &[usize] = &[2usize];
const FN_283_CALLEES: &[usize] = &[0usize, 60usize];
const FN_284_GLOBALS: &[usize] = &[2usize];
const FN_284_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_285_GLOBALS: &[usize] = &[2usize];
const FN_285_CALLEES: &[usize] = &[0usize, 2usize, 13usize, 180usize];
const FN_286_GLOBALS: &[usize] = &[2usize];
const FN_286_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 180usize, 4usize, 5usize, 2usize, 182usize, 1usize, 175usize, 12usize, 111usize, 107usize];
const FN_287_GLOBALS: &[usize] = &[2usize];
const FN_287_CALLEES: &[usize] = &[0usize, 180usize, 180usize, 120usize, 0usize, 183usize, 4usize, 13usize, 3usize, 182usize];
const FN_288_GLOBALS: &[usize] = &[2usize];
const FN_288_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_289_GLOBALS: &[usize] = &[2usize, 27usize, 32usize];
const FN_289_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 5usize];
const FN_290_GLOBALS: &[usize] = &[2usize];
const FN_290_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_291_GLOBALS: &[usize] = &[2usize];
const FN_291_CALLEES: &[usize] = &[0usize, 4usize, 74usize];
const FN_292_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_292_CALLEES: &[usize] = &[0usize, 60usize, 77usize];
const FN_293_GLOBALS: &[usize] = &[2usize];
const FN_293_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 180usize, 120usize, 72usize, 113usize];
const FN_294_GLOBALS: &[usize] = &[2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 129usize];
const FN_295_GLOBALS: &[usize] = &[2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize];
const FN_296_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_296_CALLEES: &[usize] = &[0usize, 60usize];
const FN_297_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_297_CALLEES: &[usize] = &[0usize, 60usize, 0usize, 180usize, 0usize, 2usize, 183usize];
const FN_298_GLOBALS: &[usize] = &[2usize];
const FN_298_CALLEES: &[usize] = &[0usize, 4usize, 75usize];
const FN_299_GLOBALS: &[usize] = &[2usize];
const FN_299_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_300_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_300_CALLEES: &[usize] = &[0usize, 60usize, 76usize];
const FN_301_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_301_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 2usize, 0usize, 105usize, 62usize, 106usize];
const FN_302_GLOBALS: &[usize] = &[2usize];
const FN_302_CALLEES: &[usize] = &[0usize, 12usize, 180usize, 186usize];
const FN_303_GLOBALS: &[usize] = &[2usize];
const FN_303_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_304_GLOBALS: &[usize] = &[2usize];
const FN_304_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_305_GLOBALS: &[usize] = &[2usize];
const FN_305_CALLEES: &[usize] = &[0usize, 4usize, 180usize, 183usize, 7usize, 72usize, 4usize, 2usize, 5usize, 2usize, 182usize];
const FN_306_GLOBALS: &[usize] = &[2usize];
const FN_306_CALLEES: &[usize] = &[0usize, 13usize, 60usize, 180usize, 3usize, 182usize];
const FN_307_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_307_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 120usize, 180usize, 62usize, 13usize, 3usize, 182usize];
const FN_308_GLOBALS: &[usize] = &[2usize];
const FN_308_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_309_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 39usize];
const FN_309_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_310_GLOBALS: &[usize] = &[2usize];
const FN_310_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 144usize, 2usize, 4usize, 146usize, 119usize, 182usize];
const FN_311_GLOBALS: &[usize] = &[2usize];
const FN_311_CALLEES: &[usize] = &[0usize, 184usize, 180usize];
const FN_312_GLOBALS: &[usize] = &[2usize];
const FN_312_CALLEES: &[usize] = &[0usize, 180usize, 170usize];
const FN_313_GLOBALS: &[usize] = &[2usize, 28usize];
const FN_313_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 182usize];
const FN_314_GLOBALS: &[usize] = &[2usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 180usize, 183usize, 3usize, 182usize];
const FN_315_GLOBALS: &[usize] = &[2usize];
const FN_315_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_316_GLOBALS: &[usize] = &[2usize];
const FN_316_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 110usize];
const FN_317_GLOBALS: &[usize] = &[2usize];
const FN_317_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 13usize, 4usize, 3usize, 182usize, 1usize];
const FN_318_GLOBALS: &[usize] = &[2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 180usize, 64usize, 84usize, 186usize, 120usize, 65usize, 122usize, 0usize];
const FN_319_GLOBALS: &[usize] = &[2usize];
const FN_319_CALLEES: &[usize] = &[0usize, 180usize, 120usize, 0usize, 183usize, 120usize, 72usize];
const FN_320_GLOBALS: &[usize] = &[2usize];
const FN_320_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 73usize, 183usize, 182usize, 120usize, 0usize, 4usize, 120usize];
const FN_321_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_321_CALLEES: &[usize] = &[0usize, 117usize, 180usize, 13usize, 0usize, 60usize, 3usize, 116usize, 0usize, 175usize, 4usize, 3usize, 13usize, 4usize, 1usize, 182usize];
const FN_322_GLOBALS: &[usize] = &[2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 121usize, 176usize, 180usize, 2usize];
const FN_323_GLOBALS: &[usize] = &[2usize];
const FN_323_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 4usize, 182usize, 120usize, 0usize, 183usize, 180usize, 120usize, 72usize];
const FN_324_GLOBALS: &[usize] = &[2usize];
const FN_324_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 1usize, 4usize, 182usize, 120usize, 0usize, 183usize, 120usize, 72usize, 180usize, 14usize];
const FN_325_GLOBALS: &[usize] = &[2usize];
const FN_325_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 0usize];
const FN_326_GLOBALS: &[usize] = &[2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 180usize];
const FN_327_GLOBALS: &[usize] = &[2usize];
const FN_327_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 13usize, 73usize, 3usize, 182usize];
const FN_328_GLOBALS: &[usize] = &[2usize];
const FN_328_CALLEES: &[usize] = &[0usize, 113usize, 121usize, 175usize, 180usize, 0usize, 183usize, 73usize, 0usize, 0usize];
const FN_329_GLOBALS: &[usize] = &[2usize];
const FN_329_CALLEES: &[usize] = &[0usize, 183usize, 180usize, 72usize, 13usize, 3usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_330_GLOBALS: &[usize] = &[2usize, 28usize];
const FN_330_CALLEES: &[usize] = &[0usize, 13usize, 72usize, 3usize, 180usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_331_GLOBALS: &[usize] = &[2usize];
const FN_331_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 124usize, 72usize, 113usize, 121usize, 175usize, 138usize, 2usize, 133usize, 125usize, 0usize, 60usize];
const FN_332_GLOBALS: &[usize] = &[2usize];
const FN_332_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 180usize, 113usize, 3usize, 124usize, 113usize, 15usize, 175usize];
const FN_333_GLOBALS: &[usize] = &[2usize];
const FN_333_CALLEES: &[usize] = &[0usize, 180usize, 6usize];
const FN_334_GLOBALS: &[usize] = &[2usize];
const FN_334_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 13usize];
const FN_335_GLOBALS: &[usize] = &[2usize, 27usize, 34usize, 29usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 3usize, 74usize, 72usize, 0usize, 175usize, 4usize, 62usize, 75usize, 113usize, 1usize, 5usize, 2usize, 182usize];
const FN_336_GLOBALS: &[usize] = &[2usize];
const FN_336_CALLEES: &[usize] = &[0usize, 148usize, 180usize, 0usize];
const FN_337_GLOBALS: &[usize] = &[2usize];
const FN_337_CALLEES: &[usize] = &[0usize, 10usize, 150usize];
const FN_338_GLOBALS: &[usize] = &[2usize, 27usize, 34usize, 29usize];
const FN_338_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 74usize, 62usize, 75usize, 72usize, 113usize, 5usize, 2usize];
const FN_339_GLOBALS: &[usize] = &[2usize];
const FN_339_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 73usize, 183usize, 182usize, 137usize, 64usize, 84usize, 186usize, 120usize, 12usize, 65usize, 180usize, 71usize];
const FN_340_GLOBALS: &[usize] = &[2usize];
const FN_340_CALLEES: &[usize] = &[0usize, 176usize, 180usize, 65usize, 120usize];
const FN_341_GLOBALS: &[usize] = &[2usize];
const FN_341_CALLEES: &[usize] = &[0usize, 130usize, 150usize];
const FN_342_GLOBALS: &[usize] = &[2usize];
const FN_342_CALLEES: &[usize] = &[0usize, 9usize, 150usize];
const FN_343_GLOBALS: &[usize] = &[2usize];
const FN_343_CALLEES: &[usize] = &[0usize, 84usize, 180usize, 186usize, 120usize, 12usize, 65usize, 180usize, 71usize];
const FN_344_GLOBALS: &[usize] = &[2usize];
const FN_344_CALLEES: &[usize] = &[0usize, 180usize, 65usize, 120usize];
const FN_345_GLOBALS: &[usize] = &[2usize];
const FN_345_CALLEES: &[usize] = &[0usize, 180usize, 102usize, 64usize, 73usize, 13usize, 3usize, 183usize, 182usize, 7usize, 5usize, 130usize];
const FN_346_GLOBALS: &[usize] = &[2usize];
const FN_346_CALLEES: &[usize] = &[0usize, 136usize, 127usize, 180usize, 64usize, 9usize];
const FN_347_GLOBALS: &[usize] = &[2usize];
const FN_347_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 0usize, 72usize, 113usize, 122usize, 175usize, 142usize, 118usize];
const FN_348_GLOBALS: &[usize] = &[2usize];
const FN_348_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 72usize, 113usize, 122usize, 175usize, 142usize, 118usize];
const FN_349_GLOBALS: &[usize] = &[2usize];
const FN_349_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 3usize, 72usize, 113usize, 122usize, 175usize, 119usize, 111usize];
const FN_350_GLOBALS: &[usize] = &[2usize];
const FN_350_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 72usize, 113usize, 11usize];
const FN_351_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_351_CALLEES: &[usize] = &[0usize, 117usize, 180usize, 13usize, 0usize, 60usize, 3usize, 116usize, 72usize, 112usize, 2usize, 175usize, 11usize, 4usize, 182usize];
const FN_352_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_352_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 3usize, 62usize, 182usize];
const FN_353_GLOBALS: &[usize] = &[2usize];
const FN_353_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 180usize, 121usize, 176usize, 0usize, 60usize, 132usize, 127usize, 140usize, 141usize, 113usize, 13usize, 175usize, 14usize];
const FN_354_GLOBALS: &[usize] = &[2usize];
const FN_354_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_355_GLOBALS: &[usize] = &[2usize];
const FN_355_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_356_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 180usize, 0usize, 62usize, 60usize, 0usize];
const FN_357_GLOBALS: &[usize] = &[2usize];
const FN_357_CALLEES: &[usize] = &[0usize, 0usize, 180usize, 0usize];
const FN_358_GLOBALS: &[usize] = &[2usize];
const FN_358_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 76usize, 180usize, 121usize, 176usize, 127usize, 140usize, 141usize, 128usize, 113usize, 2usize];
const FN_359_GLOBALS: &[usize] = &[2usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 72usize, 163usize, 3usize, 182usize];
const FN_360_GLOBALS: &[usize] = &[2usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 124usize, 72usize, 113usize, 122usize, 175usize, 0usize, 163usize, 3usize, 182usize];
const FN_361_GLOBALS: &[usize] = &[2usize];
const FN_361_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 123usize, 113usize, 113usize, 73usize, 0usize, 72usize, 122usize, 175usize, 0usize, 183usize, 124usize, 163usize, 3usize, 182usize];
const FN_362_GLOBALS: &[usize] = &[2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 128usize, 175usize, 180usize, 176usize, 139usize, 65usize, 120usize, 136usize, 2usize, 133usize, 132usize, 134usize, 0usize, 183usize, 6usize];
const FN_363_GLOBALS: &[usize] = &[2usize];
const FN_363_CALLEES: &[usize] = &[0usize, 112usize, 180usize, 120usize, 126usize, 149usize, 176usize, 113usize, 15usize, 0usize];
const FN_364_GLOBALS: &[usize] = &[2usize];
const FN_364_CALLEES: &[usize] = &[0usize, 112usize, 180usize, 120usize, 121usize, 175usize, 176usize, 0usize, 60usize, 113usize, 180usize, 126usize, 149usize, 2usize, 15usize, 0usize];
const FN_365_GLOBALS: &[usize] = &[2usize];
const FN_365_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 4usize, 180usize, 183usize, 116usize, 72usize, 122usize, 175usize, 127usize, 11usize, 121usize, 60usize, 132usize, 117usize, 2usize];
const FN_366_GLOBALS: &[usize] = &[2usize];
const FN_366_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 180usize, 120usize, 0usize, 183usize, 72usize, 2usize, 4usize, 13usize, 3usize, 13usize, 4usize, 182usize, 12usize, 138usize];
const FN_367_GLOBALS: &[usize] = &[2usize, 38usize, 39usize];
const FN_367_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 5usize, 163usize, 0usize];
const FN_368_GLOBALS: &[usize] = &[2usize];
const FN_368_CALLEES: &[usize] = &[0usize, 1usize, 175usize];
const FN_369_GLOBALS: &[usize] = &[2usize];
const FN_369_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 3usize, 72usize, 113usize, 122usize, 175usize, 142usize, 152usize];
const FN_370_GLOBALS: &[usize] = &[2usize, 37usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 180usize, 5usize, 151usize, 0usize, 113usize, 1usize, 135usize];
const FN_371_GLOBALS: &[usize] = &[2usize];
const FN_371_CALLEES: &[usize] = &[0usize, 73usize, 13usize, 180usize, 3usize, 183usize, 4usize, 182usize];
const FN_372_GLOBALS: &[usize] = &[2usize];
const FN_372_CALLEES: &[usize] = &[0usize, 113usize, 180usize, 180usize, 120usize, 147usize, 27usize, 4usize, 163usize];
const FN_373_GLOBALS: &[usize] = &[2usize];
const FN_373_CALLEES: &[usize] = &[0usize, 180usize];
const FN_374_GLOBALS: &[usize] = &[2usize];
const FN_374_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 27usize, 180usize, 5usize, 182usize];
const FN_375_GLOBALS: &[usize] = &[2usize];
const FN_375_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 175usize, 12usize, 180usize, 3usize, 182usize];
const FN_376_GLOBALS: &[usize] = &[2usize];
const FN_376_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 13usize, 4usize, 7usize, 72usize, 5usize, 2usize, 182usize, 3usize];
const FN_377_GLOBALS: &[usize] = &[2usize];
const FN_377_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 174usize, 175usize, 27usize, 4usize, 73usize, 112usize, 102usize, 4usize, 182usize];
const FN_378_GLOBALS: &[usize] = &[2usize];
const FN_378_CALLEES: &[usize] = &[0usize, 13usize, 112usize, 180usize, 102usize, 123usize, 3usize, 182usize, 187usize, 4usize, 113usize];
const FN_379_GLOBALS: &[usize] = &[2usize];
const FN_379_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 72usize];
const FN_380_GLOBALS: &[usize] = &[2usize];
const FN_380_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 17usize];
const FN_381_GLOBALS: &[usize] = &[2usize];
const FN_381_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 0usize, 3usize, 17usize];
const FN_382_GLOBALS: &[usize] = &[2usize];
const FN_382_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 17usize, 163usize, 3usize, 3usize, 4usize, 182usize];
const FN_383_GLOBALS: &[usize] = &[2usize];
const FN_383_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 18usize, 3usize, 3usize];
const FN_384_GLOBALS: &[usize] = &[2usize];
const FN_384_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 1usize, 0usize, 18usize, 3usize, 8usize, 3usize];
const FN_385_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_385_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 105usize, 17usize, 3usize, 62usize, 106usize, 182usize];
const FN_386_GLOBALS: &[usize] = &[2usize];
const FN_386_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 18usize, 3usize, 3usize, 2usize, 0usize, 13usize, 13usize, 4usize, 182usize];
const FN_387_GLOBALS: &[usize] = &[2usize];
const FN_387_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 0usize, 13usize, 16usize, 153usize, 13usize, 3usize, 3usize, 17usize, 7usize, 5usize, 6usize, 182usize];
const FN_388_GLOBALS: &[usize] = &[2usize];
const FN_388_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 180usize, 3usize, 182usize];
const FN_389_GLOBALS: &[usize] = &[2usize];
const FN_389_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 183usize, 1usize, 2usize, 16usize, 0usize, 13usize, 163usize, 19usize, 7usize, 112usize, 113usize, 155usize, 6usize, 5usize];
const FN_390_GLOBALS: &[usize] = &[2usize];
const FN_390_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 13usize, 3usize, 13usize, 4usize, 182usize];
const FN_391_GLOBALS: &[usize] = &[2usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 4usize, 4usize, 182usize];
const FN_392_GLOBALS: &[usize] = &[2usize];
const FN_392_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 180usize, 174usize, 175usize, 2usize, 1usize, 182usize];
const FN_393_GLOBALS: &[usize] = &[2usize];
const FN_393_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 180usize, 0usize, 183usize, 0usize, 13usize, 16usize, 153usize, 111usize, 28usize, 110usize, 3usize, 4usize, 182usize];
const FN_394_GLOBALS: &[usize] = &[2usize];
const FN_394_CALLEES: &[usize] = &[0usize, 153usize, 140usize, 180usize, 13usize, 29usize, 73usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 5usize, 125usize, 60usize, 131usize, 5usize, 3usize, 4usize, 28usize, 112usize, 4usize, 3usize, 182usize, 1usize, 158usize, 118usize, 141usize];
const FN_395_GLOBALS: &[usize] = &[2usize];
const FN_395_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 73usize, 0usize, 72usize, 113usize, 122usize, 175usize, 16usize];
const FN_396_GLOBALS: &[usize] = &[2usize];
const FN_396_CALLEES: &[usize] = &[0usize, 112usize];
const FN_397_GLOBALS: &[usize] = &[2usize];
const FN_397_CALLEES: &[usize] = &[0usize, 156usize, 180usize, 18usize, 164usize, 19usize, 162usize, 20usize];
const FN_398_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_398_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 30usize, 2usize, 60usize, 77usize, 31usize, 182usize, 3usize, 72usize, 113usize, 73usize, 0usize, 122usize, 175usize, 176usize, 132usize, 134usize, 0usize, 183usize, 4usize, 121usize, 28usize, 110usize];
const FN_399_GLOBALS: &[usize] = &[2usize];
const FN_399_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 112usize, 4usize, 66usize, 182usize];
const FN_400_GLOBALS: &[usize] = &[2usize];
const FN_400_CALLEES: &[usize] = &[0usize, 111usize];
const FN_401_GLOBALS: &[usize] = &[2usize];
const FN_401_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 27usize, 4usize, 28usize, 4usize, 182usize, 1usize, 30usize, 14usize, 111usize, 115usize, 145usize, 31usize, 2usize, 0usize, 163usize];
const FN_402_GLOBALS: &[usize] = &[2usize];
const FN_402_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 118usize, 116usize, 3usize, 182usize, 180usize];
const FN_403_GLOBALS: &[usize] = &[2usize];
const FN_403_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 116usize, 157usize, 4usize, 182usize];
const FN_404_GLOBALS: &[usize] = &[2usize];
const FN_404_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize];
const FN_405_GLOBALS: &[usize] = &[2usize];
const FN_405_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize, 2usize, 3usize, 118usize, 7usize, 5usize, 115usize, 182usize, 13usize, 3usize, 66usize, 4usize, 13usize, 67usize];
const FN_406_GLOBALS: &[usize] = &[2usize];
const FN_406_CALLEES: &[usize] = &[0usize, 116usize, 180usize, 73usize, 142usize, 153usize, 5usize, 175usize, 176usize, 125usize, 0usize, 60usize, 113usize, 121usize, 132usize, 5usize, 3usize, 13usize, 7usize, 5usize, 115usize, 182usize, 3usize];
const FN_407_GLOBALS: &[usize] = &[2usize];
const FN_407_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 115usize, 118usize, 3usize, 117usize, 116usize, 28usize, 154usize, 16usize, 111usize, 6usize, 182usize];
const FN_408_GLOBALS: &[usize] = &[2usize];
const FN_408_CALLEES: &[usize] = &[0usize, 30usize, 14usize, 116usize, 27usize, 180usize, 143usize, 31usize, 2usize, 0usize, 4usize, 182usize];
const FN_409_GLOBALS: &[usize] = &[2usize];
const FN_409_CALLEES: &[usize] = &[0usize, 30usize, 14usize, 27usize, 180usize, 31usize, 2usize, 0usize, 4usize, 182usize];
const FN_410_GLOBALS: &[usize] = &[2usize];
const FN_410_CALLEES: &[usize] = &[0usize, 160usize, 7usize, 4usize, 27usize, 180usize, 0usize, 4usize, 0usize, 30usize, 32usize, 2usize, 13usize, 31usize, 3usize, 182usize, 146usize];
const FN_411_GLOBALS: &[usize] = &[2usize];
const FN_411_CALLEES: &[usize] = &[0usize, 160usize, 13usize, 30usize, 2usize, 180usize, 14usize, 0usize, 4usize, 27usize, 31usize, 182usize, 3usize];
const FN_412_GLOBALS: &[usize] = &[2usize];
const FN_412_CALLEES: &[usize] = &[0usize, 161usize, 30usize, 13usize, 31usize, 180usize, 27usize, 14usize, 32usize, 2usize, 0usize, 182usize, 3usize, 118usize, 146usize];
const FN_413_GLOBALS: &[usize] = &[2usize];
const FN_413_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 112usize];
const FN_414_GLOBALS: &[usize] = &[2usize];
const FN_414_CALLEES: &[usize] = &[0usize, 0usize, 148usize, 13usize, 141usize, 147usize, 4usize, 180usize, 3usize, 182usize, 160usize, 30usize, 31usize, 27usize, 2usize, 4usize];
const FN_415_GLOBALS: &[usize] = &[2usize];
const FN_415_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_416_GLOBALS: &[usize] = &[2usize];
const FN_416_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 13usize, 4usize, 155usize, 182usize];
const FN_417_GLOBALS: &[usize] = &[2usize];
const FN_417_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 180usize, 118usize, 4usize, 182usize, 141usize];
const FN_418_GLOBALS: &[usize] = &[2usize];
const FN_418_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 30usize, 13usize, 31usize, 180usize, 27usize, 3usize, 182usize, 111usize, 2usize, 4usize, 8usize];
const FN_419_GLOBALS: &[usize] = &[2usize];
const FN_419_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 67usize, 4usize, 66usize, 182usize];
const FN_420_GLOBALS: &[usize] = &[2usize];
const FN_420_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 4usize, 4usize, 67usize, 66usize, 182usize];
const FN_421_GLOBALS: &[usize] = &[2usize];
const FN_421_CALLEES: &[usize] = &[0usize, 180usize, 140usize, 73usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 131usize, 111usize];
const FN_422_GLOBALS: &[usize] = &[2usize];
const FN_422_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 3usize, 17usize];
const FN_423_GLOBALS: &[usize] = &[2usize];
const FN_423_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_424_GLOBALS: &[usize] = &[2usize];
const FN_424_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_425_GLOBALS: &[usize] = &[2usize];
const FN_425_CALLEES: &[usize] = &[0usize, 7usize, 180usize, 0usize, 13usize, 5usize, 116usize, 117usize, 3usize, 28usize, 73usize, 5usize, 175usize, 125usize, 0usize, 60usize];
const FN_426_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_426_CALLEES: &[usize] = &[0usize, 72usize, 60usize, 62usize, 180usize, 142usize, 113usize, 121usize, 175usize, 125usize, 0usize];
const FN_427_GLOBALS: &[usize] = &[2usize];
const FN_427_CALLEES: &[usize] = &[0usize, 9usize, 10usize];
const FN_428_GLOBALS: &[usize] = &[2usize];
const FN_428_CALLEES: &[usize] = &[0usize, 150usize, 180usize, 3usize, 2usize, 0usize, 183usize, 20usize, 149usize, 0usize];
const FN_429_GLOBALS: &[usize] = &[2usize];
const FN_429_CALLEES: &[usize] = &[0usize, 5usize, 175usize, 180usize, 176usize, 125usize, 0usize, 183usize, 72usize, 2usize, 4usize, 21usize, 2usize, 16usize, 0usize, 13usize, 18usize, 163usize, 3usize, 20usize, 149usize, 0usize];
const FN_430_GLOBALS: &[usize] = &[2usize];
const FN_430_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 156usize];
const FN_431_GLOBALS: &[usize] = &[2usize];
const FN_431_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 17usize];
const FN_432_GLOBALS: &[usize] = &[2usize];
const FN_432_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 17usize, 144usize];
const FN_433_GLOBALS: &[usize] = &[2usize];
const FN_433_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 149usize];
const FN_434_GLOBALS: &[usize] = &[2usize];
const FN_434_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 0usize, 1usize, 151usize];
const FN_435_GLOBALS: &[usize] = &[2usize];
const FN_435_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 0usize, 1usize, 151usize, 175usize, 180usize, 176usize, 159usize, 165usize, 167usize, 166usize];
const FN_436_GLOBALS: &[usize] = &[2usize];
const FN_436_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 2usize, 4usize, 0usize, 113usize, 122usize, 175usize, 126usize, 3usize, 0usize, 183usize, 11usize];
const FN_437_GLOBALS: &[usize] = &[2usize];
const FN_437_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 3usize, 156usize];
const FN_438_GLOBALS: &[usize] = &[2usize];
const FN_438_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 0usize];
const FN_439_GLOBALS: &[usize] = &[2usize];
const FN_439_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 180usize, 2usize, 1usize, 182usize];
const FN_440_GLOBALS: &[usize] = &[2usize];
const FN_440_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 13usize, 72usize, 28usize, 163usize, 3usize, 73usize, 27usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 182usize];
const FN_441_GLOBALS: &[usize] = &[2usize];
const FN_441_CALLEES: &[usize] = &[0usize, 180usize, 125usize, 13usize, 14usize, 3usize, 0usize, 28usize, 163usize, 72usize, 182usize, 1usize, 154usize, 155usize, 172usize, 157usize, 175usize, 112usize, 4usize, 27usize];
const FN_442_GLOBALS: &[usize] = &[2usize];
const FN_442_CALLEES: &[usize] = &[0usize, 180usize, 126usize, 175usize, 5usize];
const FN_443_GLOBALS: &[usize] = &[2usize];
const FN_443_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 13usize, 73usize, 123usize, 116usize, 117usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 60usize, 1usize, 154usize, 3usize, 182usize, 155usize, 172usize, 157usize];
const FN_444_GLOBALS: &[usize] = &[2usize];
const FN_444_CALLEES: &[usize] = &[0usize, 11usize, 176usize, 175usize, 180usize, 180usize, 120usize, 8usize];
const FN_445_GLOBALS: &[usize] = &[2usize];
const FN_445_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize, 17usize, 144usize, 175usize, 8usize, 7usize, 5usize];
const FN_446_GLOBALS: &[usize] = &[2usize];
const FN_446_CALLEES: &[usize] = &[0usize, 175usize, 60usize, 180usize, 173usize, 126usize];
const FN_447_GLOBALS: &[usize] = &[2usize];
const FN_447_CALLEES: &[usize] = &[0usize, 126usize, 175usize, 180usize, 127usize, 64usize, 151usize, 159usize, 165usize, 167usize, 180usize, 120usize, 166usize, 22usize, 173usize, 9usize, 10usize, 23usize, 17usize, 144usize, 9usize, 10usize];
const FN_448_GLOBALS: &[usize] = &[2usize];
const FN_448_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 180usize, 13usize, 3usize, 67usize, 4usize, 68usize, 6usize, 182usize];
const FN_449_GLOBALS: &[usize] = &[2usize];
const FN_449_CALLEES: &[usize] = &[0usize, 180usize, 22usize, 173usize, 9usize, 180usize, 120usize, 10usize];
const FN_450_GLOBALS: &[usize] = &[2usize];
const FN_450_CALLEES: &[usize] = &[0usize, 180usize, 22usize, 173usize, 9usize, 180usize, 120usize, 10usize, 0usize, 183usize, 129usize, 127usize];
const FN_451_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_451_CALLEES: &[usize] = &[0usize, 60usize];
const FN_452_GLOBALS: &[usize] = &[2usize, 32usize, 27usize];
const FN_452_CALLEES: &[usize] = &[0usize, 183usize, 180usize, 72usize, 2usize, 62usize, 4usize];
const FN_453_GLOBALS: &[usize] = &[2usize];
const FN_453_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 110usize];
const FN_454_GLOBALS: &[usize] = &[2usize];
const FN_454_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 182usize];
const FN_455_GLOBALS: &[usize] = &[2usize];
const FN_455_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 120usize, 180usize];
const FN_456_GLOBALS: &[usize] = &[2usize];
const FN_456_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 26usize, 180usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 182usize];
const FN_457_GLOBALS: &[usize] = &[2usize];
const FN_457_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 22usize, 13usize, 26usize, 0usize, 1usize, 0usize, 102usize, 2usize, 0usize, 60usize, 0usize, 7usize];
const FN_458_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_458_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 180usize, 0usize, 175usize, 180usize, 120usize, 1usize, 26usize, 60usize, 0usize, 4usize, 72usize, 2usize, 3usize, 160usize, 21usize, 0usize, 1usize, 0usize, 159usize, 1usize, 11usize, 22usize, 13usize, 182usize];
const FN_459_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_459_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 22usize, 62usize, 13usize, 158usize, 180usize, 120usize];
const FN_460_GLOBALS: &[usize] = &[2usize];
const FN_460_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 180usize, 120usize, 22usize, 1usize, 11usize];
const FN_461_GLOBALS: &[usize] = &[2usize];
const FN_461_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 2usize, 0usize, 26usize, 1usize, 13usize, 4usize, 3usize, 182usize, 13usize];
const FN_462_GLOBALS: &[usize] = &[2usize];
const FN_462_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 13usize, 180usize, 120usize, 1usize, 13usize, 4usize, 3usize, 182usize];
const FN_463_GLOBALS: &[usize] = &[2usize];
const FN_463_CALLEES: &[usize] = &[0usize, 126usize, 175usize, 180usize, 0usize, 13usize, 8usize, 7usize];
const FN_464_GLOBALS: &[usize] = &[2usize];
const FN_464_CALLEES: &[usize] = &[0usize, 180usize, 26usize];
const FN_465_GLOBALS: &[usize] = &[2usize];
const FN_465_CALLEES: &[usize] = &[0usize, 180usize];
const FN_466_GLOBALS: &[usize] = &[2usize];
const FN_466_CALLEES: &[usize] = &[0usize, 180usize, 120usize, 1usize, 0usize, 60usize, 180usize];
const FN_467_GLOBALS: &[usize] = &[2usize];
const FN_467_CALLEES: &[usize] = &[0usize, 180usize, 26usize, 180usize, 120usize];
const FN_468_GLOBALS: &[usize] = &[2usize];
const FN_468_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 13usize, 180usize, 3usize, 112usize, 4usize, 68usize, 182usize];
const FN_469_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_469_CALLEES: &[usize] = &[0usize, 180usize, 112usize, 5usize, 22usize, 173usize, 9usize, 10usize, 0usize, 176usize];
const FN_470_GLOBALS: &[usize] = &[2usize];
const FN_470_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 180usize, 120usize, 0usize, 26usize, 13usize, 3usize, 13usize, 4usize, 182usize, 12usize, 1usize];
const FN_471_GLOBALS: &[usize] = &[2usize];
const FN_471_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 2usize, 26usize, 1usize, 180usize, 120usize, 13usize, 3usize, 4usize, 182usize, 27usize, 133usize, 162usize];
const FN_472_GLOBALS: &[usize] = &[2usize];
const FN_472_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 138usize, 139usize, 2usize, 180usize, 120usize, 1usize, 110usize, 0usize, 60usize, 0usize, 11usize, 175usize, 13usize, 8usize];
const FN_473_GLOBALS: &[usize] = &[2usize, 35usize, 32usize];
const FN_473_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 129usize, 127usize, 126usize, 149usize, 175usize, 125usize, 112usize, 147usize, 180usize, 120usize, 25usize, 5usize, 22usize, 173usize, 9usize, 10usize, 24usize, 0usize, 174usize, 176usize];
const FN_474_GLOBALS: &[usize] = &[2usize];
const FN_474_CALLEES: &[usize] = &[0usize, 180usize];
const FN_475_GLOBALS: &[usize] = &[2usize];
const FN_475_CALLEES: &[usize] = &[0usize, 180usize, 147usize, 27usize, 4usize, 5usize, 139usize, 5usize, 175usize, 11usize, 8usize, 2usize, 138usize];
const FN_476_GLOBALS: &[usize] = &[2usize];
const FN_476_CALLEES: &[usize] = &[0usize, 134usize, 2usize, 13usize, 180usize, 3usize, 102usize, 4usize, 182usize, 27usize, 0usize, 26usize, 161usize, 2usize, 138usize, 139usize, 2usize, 180usize, 120usize, 13usize];
const FN_477_GLOBALS: &[usize] = &[2usize];
const FN_477_CALLEES: &[usize] = &[0usize, 106usize, 178usize, 105usize];
const FN_478_GLOBALS: &[usize] = &[2usize];
const FN_478_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 180usize, 162usize];
const FN_479_GLOBALS: &[usize] = &[2usize];
const FN_479_CALLEES: &[usize] = &[0usize, 108usize, 177usize, 107usize, 180usize];
const FN_480_CALLEES: &[usize] = &[180usize];
const FN_502_CALLEES: &[usize] = &[180usize];
const FN_503_CALLEES: &[usize] = &[180usize];
const FN_506_CALLEES: &[usize] = &[180usize];
const FN_509_CALLEES: &[usize] = &[169usize];
const FN_511_CALLEES: &[usize] = &[180usize];
const FN_514_CALLEES: &[usize] = &[180usize];
const FN_523_CALLEES: &[usize] = &[180usize];
const FN_524_CALLEES: &[usize] = &[180usize];
const FN_527_CALLEES: &[usize] = &[180usize];
const FN_529_CALLEES: &[usize] = &[180usize];
const FN_530_CALLEES: &[usize] = &[180usize];
const FN_532_CALLEES: &[usize] = &[180usize];
const FN_533_CALLEES: &[usize] = &[180usize];
const FN_534_CALLEES: &[usize] = &[183usize];
const FN_536_CALLEES: &[usize] = &[182usize];
const FN_537_CALLEES: &[usize] = &[180usize];
const FN_539_CALLEES: &[usize] = &[180usize];
const FN_543_GLOBALS: &[usize] = &[2usize];
const FN_543_CALLEES: &[usize] = &[180usize, 13usize, 185usize, 3usize, 182usize];
const FN_544_CALLEES: &[usize] = &[180usize];
const FN_545_CALLEES: &[usize] = &[180usize];
const FN_548_CALLEES: &[usize] = &[180usize];
const FN_549_CALLEES: &[usize] = &[180usize];
const FN_551_CALLEES: &[usize] = &[180usize];
const FN_554_CALLEES: &[usize] = &[0usize, 180usize, 179usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b286afceb10e, step: None, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0cb8b035d4ee, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc153244ad17, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc153244ad17_step), globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a543ffb97c6b, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_9edb828502bf, step: None, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_4b66c553bc90, step: None, globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_b9474a5d852f, step: None, globals: FN_444_GLOBALS, callees: FN_444_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_e05a86bbf03f, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a7fa21c6b651, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_a7fa21c6b651_step), globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d83017e8c167, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bbbc25bb27ef, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_e33758686eb1, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_9349aa4c0ed1, step: None, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_7f2a29a35584, step: None, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_39784dba71e5, step: None, globals: FN_408_GLOBALS, callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_d5383ce4afb3, step: None, globals: FN_417_GLOBALS, callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c263bc7ef5af, step: None, globals: FN_441_GLOBALS, callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_f3cf2401be07, step: None, globals: FN_445_GLOBALS, callees: FN_445_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_441339273628, step: None, globals: FN_447_GLOBALS, callees: FN_447_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_22b7987a710f, step: None, globals: FN_469_GLOBALS, callees: FN_469_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_1695cb9053ec, step: None, globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b3cfd8976ec4, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_b3cfd8976ec4_step), globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_737a7159c669, step: None, globals: FN_463_GLOBALS, callees: FN_463_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_8790b17cbbe6, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_8790b17cbbe6_step), globals: FN_466_GLOBALS, callees: FN_466_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b819b47200f2, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d57155ace275, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3be9314f5aca, step: None, globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d89ab09bfa9c, step: None, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_23dc46f4c49c, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_38bc26024f7e, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ac8e1eb939c8, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e_step), globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e_step), globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_324c4adae8b9, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_324c4adae8b9_step), globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_fddc8cf60d63, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_fddc8cf60d63_step), globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc1283976fc1, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0518725c57b2, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_1ec92a617f96, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8ed32075c573, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_9c00ecef3d58, step: None, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_8fc481c972a1, step: None, globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_4930d1b6b671, step: None, globals: FN_397_GLOBALS, callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0e9906df573d, step: None, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_767728a05e18, step: None, globals: FN_410_GLOBALS, callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_90bb2b4df63e, step: None, globals: FN_414_GLOBALS, callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_2b12a4d55e90, step: None, globals: FN_428_GLOBALS, callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8c29445a9d88, step: None, globals: FN_443_GLOBALS, callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_da239eda6724, step: None, globals: FN_446_GLOBALS, callees: FN_446_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_bb76e36939f2, step: None, globals: FN_449_GLOBALS, callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8368e3db23f0, step: None, globals: FN_450_GLOBALS, callees: FN_450_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8089e4296f27, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_8089e4296f27_step), globals: FN_452_GLOBALS, callees: FN_452_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_07e03cb0215c, step: None, globals: FN_475_GLOBALS, callees: FN_475_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_ec47cee85095, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_ec47cee85095_step), globals: FN_458_GLOBALS, callees: FN_458_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_9222c59c9d86, step: None, globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_3d61c6619e82, step: Some(ctb_wasm_sub_85899_99792_12::ChunkFns::f_3d61c6619e82_step), globals: FN_457_GLOBALS, callees: FN_457_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_58b55a9eca4a, step: None, globals: FN_456_GLOBALS, callees: FN_456_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5f823776b2e8, step: None, globals: FN_465_GLOBALS, callees: FN_465_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_d26a3a6d58d6, step: None, globals: FN_470_GLOBALS, callees: FN_470_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_e99717972070, step: None, globals: FN_459_GLOBALS, callees: FN_459_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_6f4f29c38326, step: None, globals: FN_460_GLOBALS, callees: FN_460_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_d32d77aaaf2d, step: None, globals: FN_472_GLOBALS, callees: FN_472_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_c1c774485eff, step: None, globals: FN_471_GLOBALS, callees: FN_471_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8822639a86d5, step: None, globals: FN_461_GLOBALS, callees: FN_461_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_294f42e6d1f6, step: None, globals: FN_462_GLOBALS, callees: FN_462_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_13_GLOBALS, callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_14_GLOBALS, callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a623ce54693e, step: None, globals: FN_15_GLOBALS, callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_16_GLOBALS, callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee_step), globals: FN_17_GLOBALS, callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_18_GLOBALS, callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_879d5483db3a, step: None, globals: FN_19_GLOBALS, callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_658d8272fa95, step: None, globals: FN_20_GLOBALS, callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_01c2d7f9d7b2, step: None, globals: FN_22_GLOBALS, callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_50441a3ea1f3, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_50441a3ea1f3_step), globals: FN_23_GLOBALS, callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214_step), globals: FN_24_GLOBALS, callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e32213dd5acb, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49748d596f79, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7362f3f988fe, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_29_GLOBALS, callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5cd122db01d4, step: None, globals: FN_30_GLOBALS, callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_95a5585336de, step: None, globals: FN_31_GLOBALS, callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6348be1f524a, step: None, globals: FN_32_GLOBALS, callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5b0f332dec4e, step: None, globals: FN_34_GLOBALS, callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ee5e2a2deec5, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6392c815ba74, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6392c815ba74, step: None, globals: FN_37_GLOBALS, callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f_step), globals: FN_38_GLOBALS, callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f_step), globals: FN_39_GLOBALS, callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_27f11c69da99, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a00680d316fe, step: None, globals: FN_45_GLOBALS, callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c00825fc708e, step: None, globals: FN_46_GLOBALS, callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b7baf1d803e9, step: None, globals: FN_47_GLOBALS, callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_48_GLOBALS, callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_49_GLOBALS, callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_50_GLOBALS, callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_51_GLOBALS, callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_52_GLOBALS, callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_53_GLOBALS, callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_54_GLOBALS, callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_55_GLOBALS, callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_56_GLOBALS, callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7a0bb1700b63, step: None, globals: FN_76_GLOBALS, callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee_step), globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_79_GLOBALS, callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b45fc4e4813f, step: None, globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ec22f1389054, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_033b7dcab0ae, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_033b7dcab0ae_step), globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_31c22d459270, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3635f16485dc, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d5ae129c8f0, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ca9846909cec, step: None, globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5cd122db01d4, step: None, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_95a5585336de, step: None, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6348be1f524a, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4fcb11c87883, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fdacc8c8597b, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_110_GLOBALS, callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_075d812c527c, step: None, globals: FN_111_GLOBALS, callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_112_GLOBALS, callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_113_GLOBALS, callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_67af27440d48, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a5da11d16e5a, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_a5da11d16e5a_step), globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fd31424232ab, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f23483e9a19a, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c77d269a0534, step: None, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_12fe37f9b754, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63317674d302, step: None, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f1a9dd9742c, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e3d42f374098, step: None, globals: FN_145_GLOBALS, callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3bd03aaca2b7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_3bd03aaca2b7_step), globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_863c3b5cc01b, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_863c3b5cc01b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f0bc7227c55, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f0bc7227c55_step), globals: FN_148_GLOBALS, callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4bbcad764bb7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4bbcad764bb7_step), globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5370dcb69599, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_5370dcb69599_step), globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1b49964b581e, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3541d3f7f521, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b45a4dffbb10, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_17b3deb46881, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_358dc34d99d0, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f88786f70ec7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_f88786f70ec7_step), globals: FN_156_GLOBALS, callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_157_GLOBALS, callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b55aee4172f6, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_afc5de0ae2c0, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_afc5de0ae2c0_step), globals: FN_184_GLOBALS, callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_96919e74217b, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f93825ff42f2, step: None, globals: FN_205_GLOBALS, callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ae768b44b40e, step: None, globals: FN_206_GLOBALS, callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_adc79bf689eb, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ea4409626d6a, step: None, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c8e4616dfc06, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_789a9f36787d, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214_step), globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_eed5d39f6ecb, step: None, globals: FN_260_GLOBALS, callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ad234cae205c, step: None, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cd04fd23b282, step: None, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_be44db7a9a93, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_be44db7a9a93_step), globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_196f89d3dd73, step: None, globals: FN_273_GLOBALS, callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cd04fd23b282, step: None, globals: FN_274_GLOBALS, callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_723e0b27f8f5, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_e8d055c0121e, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8a93818b885e, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ccb275b3bb84, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_ccb275b3bb84_step), globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_6afc78f65731, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_42a0c42a576c, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_80c729177f83, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_20b4cdc19f6f, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_20b4cdc19f6f_step), globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_c83ded29681a, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_c83ded29681a_step), globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_8a9a7c3c9c87, step: None, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_20f3c4af4e31, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_20f3c4af4e31_step), globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3895981f60b1, step: None, globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_2cb90100e717, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_81dfa39734f2, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0e242a0a6101, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_c69b0f21e104, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_4c06250276f4, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a378c055f012, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_05e18cf757cb, step: None, globals: FN_371_GLOBALS, callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_43b52f547b0a, step: None, globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_c7ce7478b0d6, step: None, globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_91c64be17182, step: None, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_1227703a1efd, step: None, globals: FN_393_GLOBALS, callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_9221547ff8c1, step: None, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ab460377807f, step: Some(ctb_wasm_sub_85899_99792_9::ChunkFns::f_ab460377807f_step), globals: FN_396_GLOBALS, callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_a5e111494bf6, step: None, globals: FN_398_GLOBALS, callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_94ff7ac27c08, step: None, globals: FN_400_GLOBALS, callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0dbfad11de06, step: None, globals: FN_402_GLOBALS, callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_aeba3fd55110, step: None, globals: FN_403_GLOBALS, callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_33b16f4c237f, step: None, globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_7a87af57aff2, step: None, globals: FN_425_GLOBALS, callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_320de2048b75, step: None, globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_2e1bc0ea2fa2, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_2e1bc0ea2fa2_step), globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_42d02082c55d, step: None, globals: FN_431_GLOBALS, callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_1dfd2d447d8d, step: None, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_d018894c76ea, step: None, globals: FN_436_GLOBALS, callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_a8b7481f3a02, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_b582a55a6775, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_b582a55a6775_step), globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c27891288671, step: None, globals: FN_442_GLOBALS, callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_f1839448b75b, step: None, globals: FN_453_GLOBALS, callees: FN_453_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_e677dd599593, step: None, globals: FN_464_GLOBALS, callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ea8e9527d6f7, step: None, globals: FN_467_GLOBALS, callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_7eacdc5611e5, step: Some(ctb_wasm_sub_85899_99792_12::ChunkFns::f_7eacdc5611e5_step), globals: FN_473_GLOBALS, callees: FN_473_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_1cbc5dda1f23, step: Some(ctb_wasm_sub_85899_99792_12::ChunkFns::f_1cbc5dda1f23_step), globals: FN_476_GLOBALS, callees: FN_476_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_509_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_530_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_534_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_536_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_539_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_494cd64e3194, step: None, globals: FN_543_GLOBALS, callees: FN_543_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_adf501fd7ced, step: None, globals: FN_43_GLOBALS, callees: FN_43_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9ebdc246b26f, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_506_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_514_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_524_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_527_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_532_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3016506ff29e, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_04d06a20fb22, step: None, globals: FN_387_GLOBALS, callees: FN_387_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_36ec8dca3a2e, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_36ec8dca3a2e_step), globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c80f0c9f4aff, step: None, globals: FN_257_GLOBALS, callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cfebf1ec7ebd, step: None, globals: FN_258_GLOBALS, callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_5ac996ab1fa8, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_f56bbc17df1f, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_f12144a4acdb, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_102ee4f69e71, step: None, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_88f7c6a45398, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_531cb428cdfd, step: None, globals: FN_204_GLOBALS, callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9b294a19f372, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5ea1e25cd530, step: None, globals: FN_227_GLOBALS, callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_deb32ee3b05d, step: None, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a61d2127205a, step: None, globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_d0c080b7bdb2, step: None, globals: FN_382_GLOBALS, callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_72016b625000, step: None, globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5d042f3955db, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_dd326bd32986, step: None, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_1b5a4b3ee4dd, step: None, globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_302a560dd24e, step: None, globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_502_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_529_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_533_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8339532bc289, step: None, globals: FN_200_GLOBALS, callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_79710f45bed5, step: None, globals: FN_415_GLOBALS, callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7670c2866977, step: None, globals: FN_181_GLOBALS, callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_102946209b82, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_102946209b82_step), globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c8b50638867e, step: None, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0a19fc28bed2, step: None, globals: FN_195_GLOBALS, callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ecc15cf6dafc, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07dac6429a40, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_4681c8b92e26, step: None, globals: FN_199_GLOBALS, callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0c8f0acb46f8, step: None, globals: FN_203_GLOBALS, callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bd17cf8c1d6d, step: None, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_619aebf7594c, step: None, globals: FN_238_GLOBALS, callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_06e18e3ee2ac, step: None, globals: FN_239_GLOBALS, callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_6cd958f5a37a, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9f9d3cf839e3, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3518150c1b9e, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_536d38c99ef0, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_020eb786c566, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_3674b1816d48, step: None, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_700cc0ff6f1d, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_367c27ea6383, step: Some(ctb_wasm_sub_85899_99792_9::ChunkFns::f_367c27ea6383_step), globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ff22f5c8fd4d, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_be40be40de36, step: None, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_110cd55eaa7a, step: None, globals: FN_454_GLOBALS, callees: FN_454_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_ce2b16679f95, step: None, globals: FN_455_GLOBALS, callees: FN_455_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_511_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_544_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_545_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07978c2d51c1, step: None, globals: FN_192_GLOBALS, callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_50f50d9023b5, step: None, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5c1fc1d3a7c5, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ac53e25ffe97, step: None, globals: FN_381_GLOBALS, callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_549_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_65342b9df68a, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_4_GLOBALS, callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b3cea375d804, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f033f11b6e28, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63812f0c342e, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a092cf89e7f0, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a389100af5da, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9e345d67406c, step: None, globals: FN_12_GLOBALS, callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_33_GLOBALS, callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c28a8614cf4c, step: None, globals: FN_40_GLOBALS, callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_df7ae99ccb4e, step: None, globals: FN_41_GLOBALS, callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_57a59ae1d73c, step: None, globals: FN_42_GLOBALS, callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d5a37d12018f, step: None, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544_step), globals: FN_60_GLOBALS, callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_38165b4e9977, step: None, globals: FN_61_GLOBALS, callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab_step), globals: FN_63_GLOBALS, callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b3cea375d804, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_765986c3ab42, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1b7182ea67f6, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_dfa72274294b, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8719118dd87a, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f033f11b6e28, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63812f0c342e, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_73_GLOBALS, callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fa8f8ae09d49, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_fa8f8ae09d49_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_46cd4afef186, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_46cd4afef186_step), globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2f0187f188b1, step: None, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1d52d09412ed, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6a7120350e86, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bfebf3c39110, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7a999835efd8, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0f40370ab253, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2d37d0151a4b, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2d37d0151a4b_step), globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_64f6ae16f379, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_64f6ae16f379_step), globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8db473972ef2, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_8db473972ef2_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab_step), globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9f51cd0c4bd5, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f6747987ab99, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9eba63cf7ced, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9eba63cf7ced_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b56c6eb9e6b2, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_b56c6eb9e6b2_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e_step), globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c679114596bc, step: None, globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ed4d037da3c, step: None, globals: FN_144_GLOBALS, callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ed3f91e23729, step: None, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d5a37d12018f, step: None, globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3928a3ae449e, step: None, globals: FN_169_GLOBALS, callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9389bb02341d, step: None, globals: FN_170_GLOBALS, callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_171_GLOBALS, callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dee4d2c2a7f3, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_dee4d2c2a7f3_step), globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3eeee9cae650, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_37e9724b6bc6, step: None, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_af6e6b4be306, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_755fd49ff3f8, step: None, globals: FN_176_GLOBALS, callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_acffd3f931d9, step: None, globals: FN_179_GLOBALS, callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_04c09b9e4e8d, step: None, globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e0dbb4c25749, step: None, globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_30ccbe40b7ca, step: None, globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07f028410d83, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_1f267af7a814, step: None, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_53f314924573, step: None, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b7d80c9b5096, step: None, globals: FN_198_GLOBALS, callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e3398a772713, step: None, globals: FN_201_GLOBALS, callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_202_GLOBALS, callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e809547ae09e, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2023b3c2910a, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_08c8377fcf43, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8fa8a13185b5, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8926cbb3f89b, step: None, globals: FN_215_GLOBALS, callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b94e7b5712d6, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2e789e4b6941, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_be2793a0cf3d, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b628ba0d8a8a, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_b628ba0d8a8a_step), globals: FN_225_GLOBALS, callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f26a1a69752e, step: None, globals: FN_226_GLOBALS, callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9ff16aba9fb7, step: None, globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_05ca1b50312b, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_05ca1b50312b_step), globals: FN_229_GLOBALS, callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bfcb5566f397, step: None, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_110dbc0ca747, step: None, globals: FN_231_GLOBALS, callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_192b42f39b91, step: None, globals: FN_232_GLOBALS, callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3951301054cf, step: None, globals: FN_233_GLOBALS, callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_57cef4532dcc, step: None, globals: FN_234_GLOBALS, callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_1edc2f5fef64, step: None, globals: FN_235_GLOBALS, callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9d83e1a2f3b9, step: None, globals: FN_236_GLOBALS, callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f55db4d3b2ec, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_f55db4d3b2ec_step), globals: FN_237_GLOBALS, callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8ab902086435, step: None, globals: FN_240_GLOBALS, callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ed57a825b057, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_ed57a825b057_step), globals: FN_241_GLOBALS, callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bed4f4528c3a, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bed4f4528c3a_step), globals: FN_242_GLOBALS, callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_923b22a31195, step: None, globals: FN_243_GLOBALS, callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_244_GLOBALS, callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c6d7c5850211, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c6d7c5850211_step), globals: FN_245_GLOBALS, callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_a9f78c6a20d1, step: None, globals: FN_246_GLOBALS, callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_247_GLOBALS, callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_134bec651ac3, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_134bec651ac3_step), globals: FN_248_GLOBALS, callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_587b8ce74919, step: None, globals: FN_249_GLOBALS, callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_250_GLOBALS, callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_251_GLOBALS, callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2045b80cdba1, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1_step), globals: FN_254_GLOBALS, callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1_step), globals: FN_255_GLOBALS, callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_87ade5bad1e2, step: None, globals: FN_256_GLOBALS, callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b3696505904c, step: None, globals: FN_259_GLOBALS, callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e23bb380a6b7, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7a91a463d4c6, step: None, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c1d1f3f34f9d, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c1d1f3f34f9d_step), globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_96fd90c2bc60, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_96fd90c2bc60_step), globals: FN_275_GLOBALS, callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e1088f2ddcca, step: None, globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_6678894ce4fa, step: None, globals: FN_277_GLOBALS, callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_73eb0b7207e9, step: None, globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d6dccb767068, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_862adaffa1c9, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_92c7f4d59ec7, step: None, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cf73a91c8978, step: None, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0e5b68203f91, step: None, globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_653f8e493d5c, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_84700a2e8e7e, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_faebe3f3a54b, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_4858055100c5, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_71640988240d, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68_step), globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_624f4c68ca6c, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_624f4c68ca6c_step), globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d92de55d0306, step: None, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_fd08228614ed, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be_step), globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc04a807032e, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_3dc1ada42e50, step: None, globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d9c9f8270b7d, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_54ef300c235b, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_342697da796f, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_95c123c05a4e, step: None, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_13b7391674cd, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8fd9aa5e91eb, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_51b8db2f2f52, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3706e44a46e0, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_51880c28d0e7, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_facaaf664eb7, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ddf1989c87d3, step: None, globals: FN_340_GLOBALS, callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_09ed45fe95a6, step: None, globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b72fac9e6c53, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_7b7ae0943e02, step: None, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bf21c54646c8, step: None, globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a0eca323df9a, step: None, globals: FN_375_GLOBALS, callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_03084a5de02a, step: None, globals: FN_386_GLOBALS, callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_573be3cb8ece, step: None, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_465786355d6e, step: None, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_2ba8964dd740, step: None, globals: FN_392_GLOBALS, callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_23ef1daf59a8, step: None, globals: FN_399_GLOBALS, callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_7adad165e250, step: None, globals: FN_401_GLOBALS, callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_13ecf901dd51, step: None, globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_e3a9a504bbe9, step: None, globals: FN_412_GLOBALS, callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_8be9a98c2b1e, step: None, globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_db945305a864, step: None, globals: FN_418_GLOBALS, callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_672c77423a30, step: None, globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_43b2d76d2f87, step: None, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_495206023c8b, step: None, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ff5c78dfbcb4, step: None, globals: FN_430_GLOBALS, callees: FN_430_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_cc20ba712f06, step: None, globals: FN_432_GLOBALS, callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5e1fdf1672b9, step: None, globals: FN_433_GLOBALS, callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ea8c01f38f2c, step: None, globals: FN_434_GLOBALS, callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c3eda34473ba, step: None, globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_d59eb513b450, step: None, globals: FN_440_GLOBALS, callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_a90e88f74d5a, step: None, globals: FN_448_GLOBALS, callees: FN_448_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_74359a6f2c85, step: None, globals: FN_451_GLOBALS, callees: FN_451_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0655e35bb51a, step: None, globals: FN_468_GLOBALS, callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_4484e7643202, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_4484e7643202_step), globals: FN_477_GLOBALS, callees: FN_477_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_074b80a60f8b, step: None, globals: FN_478_GLOBALS, callees: FN_478_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0718394f7069, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_0718394f7069_step), globals: FN_479_GLOBALS, callees: FN_479_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_537_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_75730cc396b6, step: None, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ca43eec73f7b, step: None, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2d73c45aa1b0, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dada9c9b0c26, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f610a02547cc, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_0714c6d49273, step: None, globals: FN_409_GLOBALS, callees: FN_409_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_2_GLOBALS, callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b114806432b8, step: None, globals: FN_21_GLOBALS, callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_551_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_3_GLOBALS, callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f49caf54cdeb, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_89fe9b71c539, step: None, globals: FN_62_GLOBALS, callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d8fbbc8ebc77, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_beebc4230884, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_beebc4230884_step), globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c70e885f7826, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c70e885f7826_step), globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_480_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_503_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_523_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_548_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_a706929eb508, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ab4ad25cd8b8, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_768a01371b48, step: None, globals: FN_474_GLOBALS, callees: FN_474_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_554_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5c8b97ad7d53, step: None, globals: FN_1_GLOBALS, callees: FN_1_CALLEES },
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
    sig_p_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I64_I32_RET_I32,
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
    (1116720u128, [0x25, 0xf1, 0x94, 0xe7, 0x82, 0x1f, 0x99, 0xd6, 0x8a, 0xe6, 0x0e, 0xe3, 0x87, 0x4f, 0x93, 0xc2, 0xd8, 0xda, 0x70, 0x48, 0x5a, 0x3c, 0x8d, 0xc4, 0x08, 0xc6, 0xcd, 0x11, 0x4e, 0x72, 0x8b, 0x5b]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590029525",
    accounting_version: 2u32,
    wasm_sha256: [0xf4, 0xb3, 0xae, 0xb5, 0xf1, 0x5f, 0x3a, 0x90, 0xd7, 0x53, 0xad, 0xf6, 0xba, 0xeb, 0xa1, 0xe2, 0xa9, 0x5f, 0xd3, 0x4b, 0x14, 0x2e, 0xc3, 0x21, 0xbf, 0x9b, 0x34, 0x88, 0xe7, 0xa6, 0x54, 0xb9],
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
    let g37: i32 = 0i32;
    let g38: i32 = 0i32;
    let g39: i32 = 0i32;
    let g40: i32 = 256i32;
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
    vm.heap_ptr = g40;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39];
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
            "__shadow_base" => self.vm.globals_i32.get(0usize).copied(),
            "__shadow_limit" => self.vm.globals_i32.get(1usize).copied(),
            "__shadow_sp" => self.vm.globals_i32.get(2usize).copied(),
            "__sl_inited" => self.vm.globals_i32.get(3usize).copied(),
            "__c_0" => self.vm.globals_i32.get(4usize).copied(),
            "__c_1" => self.vm.globals_i32.get(5usize).copied(),
            "__c_2" => self.vm.globals_i32.get(6usize).copied(),
            "__c_3" => self.vm.globals_i32.get(7usize).copied(),
            "__c_4" => self.vm.globals_i32.get(8usize).copied(),
            "__c_5" => self.vm.globals_i32.get(9usize).copied(),
            "__c_6" => self.vm.globals_i32.get(10usize).copied(),
            "__c_7" => self.vm.globals_i32.get(11usize).copied(),
            "__c_8" => self.vm.globals_i32.get(12usize).copied(),
            "__c_9" => self.vm.globals_i32.get(13usize).copied(),
            "__c_10" => self.vm.globals_i32.get(14usize).copied(),
            "__c_11" => self.vm.globals_i32.get(15usize).copied(),
            "__c_12" => self.vm.globals_i32.get(16usize).copied(),
            "__c_13" => self.vm.globals_i32.get(17usize).copied(),
            "__c_14" => self.vm.globals_i32.get(18usize).copied(),
            "__c_15" => self.vm.globals_i32.get(19usize).copied(),
            "__c_16" => self.vm.globals_i32.get(20usize).copied(),
            "__c_17" => self.vm.globals_i32.get(21usize).copied(),
            "__c_18" => self.vm.globals_i32.get(22usize).copied(),
            "__c_19" => self.vm.globals_i32.get(23usize).copied(),
            "__c_20" => self.vm.globals_i32.get(24usize).copied(),
            "__c_21" => self.vm.globals_i32.get(25usize).copied(),
            "__c_22" => self.vm.globals_i32.get(26usize).copied(),
            "__c_23" => self.vm.globals_i32.get(27usize).copied(),
            "__c_24" => self.vm.globals_i32.get(28usize).copied(),
            "__c_25" => self.vm.globals_i32.get(29usize).copied(),
            "__c_26" => self.vm.globals_i32.get(30usize).copied(),
            "__c_27" => self.vm.globals_i32.get(31usize).copied(),
            "__c_28" => self.vm.globals_i32.get(32usize).copied(),
            "__c_29" => self.vm.globals_i32.get(33usize).copied(),
            "__c_30" => self.vm.globals_i32.get(34usize).copied(),
            "__c_31" => self.vm.globals_i32.get(35usize).copied(),
            "__c_32" => self.vm.globals_i32.get(36usize).copied(),
            "__c_33" => self.vm.globals_i32.get(37usize).copied(),
            "__c_34" => self.vm.globals_i32.get(38usize).copied(),
            "__c_35" => self.vm.globals_i32.get(39usize).copied(),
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

const FN_0_GLOBALS: &[usize] = &[0usize, 2usize, 1usize];
const FN_0_CALLEES: &[usize] = &[180usize];
const FN_1_GLOBALS: &[usize] = &[3usize, 2usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize];
const FN_1_CALLEES: &[usize] = &[180usize];
const FN_2_GLOBALS: &[usize] = &[2usize];
const FN_2_CALLEES: &[usize] = &[0usize, 180usize];
const FN_3_GLOBALS: &[usize] = &[2usize];
const FN_3_CALLEES: &[usize] = &[0usize, 180usize];
const FN_4_GLOBALS: &[usize] = &[2usize];
const FN_4_CALLEES: &[usize] = &[0usize, 180usize];
const FN_5_GLOBALS: &[usize] = &[2usize];
const FN_5_CALLEES: &[usize] = &[0usize, 180usize];
const FN_6_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_6_CALLEES: &[usize] = &[0usize, 180usize];
const FN_7_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_7_CALLEES: &[usize] = &[0usize, 8usize, 180usize];
const FN_8_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_8_CALLEES: &[usize] = &[0usize, 9usize, 180usize];
const FN_9_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_9_CALLEES: &[usize] = &[0usize, 0usize, 180usize];
const FN_10_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_10_CALLEES: &[usize] = &[0usize, 10usize, 180usize];
const FN_11_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_11_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_12_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_12_CALLEES: &[usize] = &[0usize, 5usize, 180usize];
const FN_13_GLOBALS: &[usize] = &[2usize];
const FN_13_CALLEES: &[usize] = &[0usize, 163usize];
const FN_14_GLOBALS: &[usize] = &[2usize];
const FN_14_CALLEES: &[usize] = &[0usize, 163usize];
const FN_15_GLOBALS: &[usize] = &[2usize];
const FN_15_CALLEES: &[usize] = &[0usize];
const FN_16_GLOBALS: &[usize] = &[2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_GLOBALS: &[usize] = &[2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_GLOBALS: &[usize] = &[2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 2usize];
const FN_19_GLOBALS: &[usize] = &[2usize];
const FN_19_CALLEES: &[usize] = &[0usize, 180usize];
const FN_20_GLOBALS: &[usize] = &[2usize];
const FN_20_CALLEES: &[usize] = &[0usize, 180usize];
const FN_21_GLOBALS: &[usize] = &[2usize];
const FN_21_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 180usize];
const FN_22_GLOBALS: &[usize] = &[2usize];
const FN_22_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_23_GLOBALS: &[usize] = &[2usize];
const FN_23_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_24_GLOBALS: &[usize] = &[2usize];
const FN_24_CALLEES: &[usize] = &[0usize, 5usize];
const FN_25_GLOBALS: &[usize] = &[2usize];
const FN_25_CALLEES: &[usize] = &[0usize, 1usize];
const FN_26_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_26_CALLEES: &[usize] = &[0usize, 163usize];
const FN_27_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_27_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 180usize];
const FN_28_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_28_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 180usize];
const FN_29_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_29_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 180usize];
const FN_30_GLOBALS: &[usize] = &[2usize];
const FN_30_CALLEES: &[usize] = &[0usize, 180usize];
const FN_31_GLOBALS: &[usize] = &[2usize];
const FN_31_CALLEES: &[usize] = &[0usize, 180usize];
const FN_32_GLOBALS: &[usize] = &[2usize];
const FN_32_CALLEES: &[usize] = &[0usize, 180usize];
const FN_33_GLOBALS: &[usize] = &[2usize];
const FN_33_CALLEES: &[usize] = &[0usize, 180usize];
const FN_34_GLOBALS: &[usize] = &[2usize];
const FN_34_CALLEES: &[usize] = &[0usize, 1usize, 164usize, 0usize, 180usize];
const FN_35_GLOBALS: &[usize] = &[2usize];
const FN_35_CALLEES: &[usize] = &[0usize, 0usize, 164usize, 1usize, 180usize];
const FN_36_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_36_CALLEES: &[usize] = &[0usize, 180usize, 19usize];
const FN_37_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_37_CALLEES: &[usize] = &[0usize, 180usize, 20usize];
const FN_38_GLOBALS: &[usize] = &[2usize];
const FN_38_CALLEES: &[usize] = &[0usize, 19usize, 164usize, 20usize, 17usize];
const FN_39_GLOBALS: &[usize] = &[2usize];
const FN_39_CALLEES: &[usize] = &[0usize, 20usize, 164usize, 19usize, 17usize];
const FN_40_GLOBALS: &[usize] = &[2usize];
const FN_40_CALLEES: &[usize] = &[0usize, 165usize];
const FN_41_GLOBALS: &[usize] = &[2usize];
const FN_41_CALLEES: &[usize] = &[0usize, 165usize];
const FN_42_GLOBALS: &[usize] = &[2usize];
const FN_42_CALLEES: &[usize] = &[0usize, 165usize];
const FN_43_GLOBALS: &[usize] = &[2usize];
const FN_43_CALLEES: &[usize] = &[0usize, 0usize, 164usize];
const FN_44_GLOBALS: &[usize] = &[2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 1usize, 180usize, 164usize];
const FN_45_GLOBALS: &[usize] = &[2usize, 11usize, 5usize];
const FN_45_CALLEES: &[usize] = &[0usize, 163usize, 180usize, 2usize, 181usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 166usize];
const FN_46_GLOBALS: &[usize] = &[2usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 180usize];
const FN_47_GLOBALS: &[usize] = &[2usize];
const FN_47_CALLEES: &[usize] = &[0usize, 26usize, 180usize];
const FN_48_GLOBALS: &[usize] = &[2usize];
const FN_48_CALLEES: &[usize] = &[0usize, 13usize];
const FN_49_GLOBALS: &[usize] = &[2usize];
const FN_49_CALLEES: &[usize] = &[0usize, 14usize];
const FN_50_GLOBALS: &[usize] = &[2usize];
const FN_50_CALLEES: &[usize] = &[0usize, 15usize];
const FN_51_GLOBALS: &[usize] = &[2usize];
const FN_51_CALLEES: &[usize] = &[0usize, 27usize];
const FN_52_GLOBALS: &[usize] = &[2usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_GLOBALS: &[usize] = &[2usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_GLOBALS: &[usize] = &[2usize];
const FN_54_CALLEES: &[usize] = &[0usize, 28usize];
const FN_55_GLOBALS: &[usize] = &[2usize];
const FN_55_CALLEES: &[usize] = &[0usize, 21usize];
const FN_56_GLOBALS: &[usize] = &[2usize];
const FN_56_CALLEES: &[usize] = &[0usize, 22usize];
const FN_57_GLOBALS: &[usize] = &[2usize];
const FN_57_CALLEES: &[usize] = &[0usize];
const FN_58_GLOBALS: &[usize] = &[2usize];
const FN_58_CALLEES: &[usize] = &[0usize, 180usize];
const FN_59_GLOBALS: &[usize] = &[2usize];
const FN_59_CALLEES: &[usize] = &[0usize, 180usize];
const FN_60_GLOBALS: &[usize] = &[2usize];
const FN_60_CALLEES: &[usize] = &[0usize, 0usize];
const FN_61_GLOBALS: &[usize] = &[2usize];
const FN_61_CALLEES: &[usize] = &[0usize];
const FN_62_GLOBALS: &[usize] = &[2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 180usize];
const FN_63_GLOBALS: &[usize] = &[2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 2usize];
const FN_64_GLOBALS: &[usize] = &[2usize];
const FN_64_CALLEES: &[usize] = &[0usize, 180usize];
const FN_65_GLOBALS: &[usize] = &[2usize];
const FN_65_CALLEES: &[usize] = &[0usize, 180usize];
const FN_66_GLOBALS: &[usize] = &[2usize];
const FN_66_CALLEES: &[usize] = &[0usize, 180usize];
const FN_67_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_67_CALLEES: &[usize] = &[0usize, 13usize, 180usize];
const FN_68_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 15usize, 180usize, 14usize];
const FN_69_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_69_CALLEES: &[usize] = &[0usize, 180usize];
const FN_70_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_70_CALLEES: &[usize] = &[0usize, 21usize, 180usize, 11usize];
const FN_71_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_71_CALLEES: &[usize] = &[0usize, 180usize];
const FN_72_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_72_CALLEES: &[usize] = &[0usize, 8usize, 180usize];
const FN_73_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_73_CALLEES: &[usize] = &[0usize, 9usize, 180usize];
const FN_74_GLOBALS: &[usize] = &[2usize];
const FN_74_CALLEES: &[usize] = &[0usize, 167usize];
const FN_75_GLOBALS: &[usize] = &[2usize];
const FN_75_CALLEES: &[usize] = &[0usize, 167usize];
const FN_76_GLOBALS: &[usize] = &[2usize];
const FN_76_CALLEES: &[usize] = &[0usize];
const FN_77_GLOBALS: &[usize] = &[2usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_GLOBALS: &[usize] = &[2usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_GLOBALS: &[usize] = &[2usize];
const FN_79_CALLEES: &[usize] = &[0usize, 40usize];
const FN_80_GLOBALS: &[usize] = &[2usize];
const FN_80_CALLEES: &[usize] = &[0usize, 14usize, 6usize, 13usize];
const FN_81_GLOBALS: &[usize] = &[2usize];
const FN_81_CALLEES: &[usize] = &[0usize, 14usize, 7usize, 13usize];
const FN_82_GLOBALS: &[usize] = &[2usize];
const FN_82_CALLEES: &[usize] = &[0usize, 14usize, 8usize, 13usize];
const FN_83_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_83_CALLEES: &[usize] = &[0usize, 45usize];
const FN_84_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_84_CALLEES: &[usize] = &[0usize, 15usize, 14usize, 7usize];
const FN_85_GLOBALS: &[usize] = &[2usize, 21usize, 18usize, 4usize];
const FN_85_CALLEES: &[usize] = &[0usize, 167usize, 180usize, 26usize];
const FN_86_GLOBALS: &[usize] = &[2usize];
const FN_86_CALLEES: &[usize] = &[0usize, 44usize];
const FN_87_GLOBALS: &[usize] = &[2usize];
const FN_87_CALLEES: &[usize] = &[0usize, 45usize];
const FN_88_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_88_CALLEES: &[usize] = &[0usize, 167usize, 27usize, 11usize, 8usize, 15usize, 0usize, 3usize];
const FN_89_GLOBALS: &[usize] = &[2usize, 18usize, 21usize, 20usize];
const FN_89_CALLEES: &[usize] = &[0usize, 167usize];
const FN_90_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_90_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 180usize];
const FN_91_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_91_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 180usize];
const FN_92_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_92_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 180usize];
const FN_93_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize, 4usize];
const FN_93_CALLEES: &[usize] = &[0usize, 167usize, 180usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_94_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize];
const FN_94_CALLEES: &[usize] = &[0usize, 167usize, 180usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_95_GLOBALS: &[usize] = &[2usize];
const FN_95_CALLEES: &[usize] = &[0usize, 55usize, 15usize, 180usize, 44usize, 45usize];
const FN_96_GLOBALS: &[usize] = &[2usize];
const FN_96_CALLEES: &[usize] = &[0usize, 180usize];
const FN_97_GLOBALS: &[usize] = &[2usize];
const FN_97_CALLEES: &[usize] = &[0usize, 180usize];
const FN_98_GLOBALS: &[usize] = &[2usize];
const FN_98_CALLEES: &[usize] = &[0usize, 180usize];
const FN_99_GLOBALS: &[usize] = &[2usize];
const FN_99_CALLEES: &[usize] = &[0usize, 180usize];
const FN_100_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_100_CALLEES: &[usize] = &[0usize, 180usize, 14usize, 19usize, 13usize];
const FN_101_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_101_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 164usize, 1usize, 2usize];
const FN_102_GLOBALS: &[usize] = &[2usize];
const FN_102_CALLEES: &[usize] = &[0usize, 14usize, 10usize];
const FN_103_GLOBALS: &[usize] = &[2usize];
const FN_103_CALLEES: &[usize] = &[0usize, 14usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[2usize];
const FN_104_CALLEES: &[usize] = &[0usize, 14usize, 12usize];
const FN_105_GLOBALS: &[usize] = &[2usize, 21usize];
const FN_105_CALLEES: &[usize] = &[0usize, 167usize];
const FN_106_GLOBALS: &[usize] = &[2usize];
const FN_106_CALLEES: &[usize] = &[0usize, 28usize];
const FN_107_GLOBALS: &[usize] = &[2usize];
const FN_107_CALLEES: &[usize] = &[0usize, 51usize];
const FN_108_GLOBALS: &[usize] = &[2usize];
const FN_108_CALLEES: &[usize] = &[0usize, 52usize];
const FN_109_GLOBALS: &[usize] = &[2usize];
const FN_109_CALLEES: &[usize] = &[0usize, 53usize];
const FN_110_GLOBALS: &[usize] = &[2usize];
const FN_110_CALLEES: &[usize] = &[0usize, 54usize];
const FN_111_GLOBALS: &[usize] = &[2usize];
const FN_111_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_112_GLOBALS: &[usize] = &[2usize];
const FN_112_CALLEES: &[usize] = &[0usize, 55usize];
const FN_113_GLOBALS: &[usize] = &[2usize];
const FN_113_CALLEES: &[usize] = &[0usize, 56usize];
const FN_114_GLOBALS: &[usize] = &[2usize];
const FN_114_CALLEES: &[usize] = &[0usize, 60usize];
const FN_115_GLOBALS: &[usize] = &[2usize];
const FN_115_CALLEES: &[usize] = &[0usize, 61usize];
const FN_116_GLOBALS: &[usize] = &[2usize];
const FN_116_CALLEES: &[usize] = &[0usize, 2usize, 23usize, 11usize];
const FN_117_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_117_CALLEES: &[usize] = &[0usize, 35usize, 180usize];
const FN_118_GLOBALS: &[usize] = &[2usize];
const FN_118_CALLEES: &[usize] = &[0usize];
const FN_119_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_119_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 180usize];
const FN_120_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_120_CALLEES: &[usize] = &[0usize, 180usize];
const FN_121_GLOBALS: &[usize] = &[2usize];
const FN_121_CALLEES: &[usize] = &[0usize, 37usize];
const FN_122_GLOBALS: &[usize] = &[2usize];
const FN_122_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 180usize, 71usize];
const FN_123_GLOBALS: &[usize] = &[2usize];
const FN_123_CALLEES: &[usize] = &[0usize, 27usize, 39usize, 15usize, 71usize];
const FN_124_GLOBALS: &[usize] = &[2usize];
const FN_124_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_125_GLOBALS: &[usize] = &[2usize];
const FN_125_CALLEES: &[usize] = &[0usize, 5usize];
const FN_126_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_126_CALLEES: &[usize] = &[0usize, 180usize, 23usize, 1usize, 0usize];
const FN_127_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_127_CALLEES: &[usize] = &[0usize, 180usize, 42usize];
const FN_128_GLOBALS: &[usize] = &[2usize, 18usize, 4usize, 21usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 180usize, 0usize, 163usize, 19usize, 28usize];
const FN_129_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_129_CALLEES: &[usize] = &[0usize, 43usize, 180usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_130_CALLEES: &[usize] = &[0usize, 43usize, 180usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 180usize, 5usize];
const FN_132_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_132_CALLEES: &[usize] = &[0usize, 44usize, 180usize, 21usize];
const FN_133_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_133_CALLEES: &[usize] = &[0usize, 44usize, 180usize, 22usize];
const FN_134_GLOBALS: &[usize] = &[2usize];
const FN_134_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 24usize, 1usize, 8usize, 0usize, 0usize, 1usize, 182usize, 71usize];
const FN_135_GLOBALS: &[usize] = &[2usize];
const FN_135_CALLEES: &[usize] = &[0usize, 2usize, 23usize];
const FN_136_GLOBALS: &[usize] = &[2usize];
const FN_136_CALLEES: &[usize] = &[0usize, 73usize, 183usize];
const FN_137_GLOBALS: &[usize] = &[2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 168usize];
const FN_138_GLOBALS: &[usize] = &[2usize];
const FN_138_CALLEES: &[usize] = &[0usize, 168usize];
const FN_139_GLOBALS: &[usize] = &[2usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_GLOBALS: &[usize] = &[2usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_GLOBALS: &[usize] = &[2usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[2usize];
const FN_142_CALLEES: &[usize] = &[0usize, 74usize];
const FN_143_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_143_CALLEES: &[usize] = &[0usize, 36usize, 180usize];
const FN_144_GLOBALS: &[usize] = &[2usize];
const FN_144_CALLEES: &[usize] = &[0usize, 180usize];
const FN_145_GLOBALS: &[usize] = &[2usize];
const FN_145_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 8usize, 1usize, 0usize, 182usize];
const FN_146_GLOBALS: &[usize] = &[2usize];
const FN_146_CALLEES: &[usize] = &[0usize, 12usize, 23usize, 1usize, 2usize, 8usize, 1usize, 182usize, 35usize];
const FN_147_GLOBALS: &[usize] = &[2usize];
const FN_147_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 25usize, 23usize, 24usize, 0usize, 8usize, 0usize, 0usize, 182usize, 35usize];
const FN_148_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_148_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_149_GLOBALS: &[usize] = &[2usize];
const FN_149_CALLEES: &[usize] = &[0usize, 50usize, 84usize];
const FN_150_GLOBALS: &[usize] = &[2usize];
const FN_150_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_151_GLOBALS: &[usize] = &[2usize];
const FN_151_CALLEES: &[usize] = &[0usize, 24usize, 2usize, 23usize];
const FN_152_GLOBALS: &[usize] = &[2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 23usize, 25usize, 2usize, 1usize, 8usize, 0usize, 182usize, 35usize, 1usize, 164usize, 0usize, 0usize, 170usize, 24usize, 171usize, 87usize];
const FN_153_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_153_CALLEES: &[usize] = &[0usize, 36usize, 180usize, 88usize, 71usize];
const FN_154_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_154_CALLEES: &[usize] = &[0usize, 36usize, 180usize, 88usize, 71usize];
const FN_155_GLOBALS: &[usize] = &[2usize];
const FN_155_CALLEES: &[usize] = &[0usize, 90usize, 51usize, 84usize, 180usize];
const FN_156_GLOBALS: &[usize] = &[2usize];
const FN_156_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_157_GLOBALS: &[usize] = &[2usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_GLOBALS: &[usize] = &[2usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_GLOBALS: &[usize] = &[2usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_GLOBALS: &[usize] = &[2usize];
const FN_160_CALLEES: &[usize] = &[0usize];
const FN_161_GLOBALS: &[usize] = &[2usize];
const FN_161_CALLEES: &[usize] = &[0usize, 36usize];
const FN_162_GLOBALS: &[usize] = &[2usize];
const FN_162_CALLEES: &[usize] = &[0usize, 89usize];
const FN_163_GLOBALS: &[usize] = &[2usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_GLOBALS: &[usize] = &[2usize];
const FN_164_CALLEES: &[usize] = &[0usize, 90usize];
const FN_165_GLOBALS: &[usize] = &[2usize];
const FN_165_CALLEES: &[usize] = &[0usize, 91usize];
const FN_166_GLOBALS: &[usize] = &[2usize];
const FN_166_CALLEES: &[usize] = &[0usize, 180usize];
const FN_167_GLOBALS: &[usize] = &[2usize];
const FN_167_CALLEES: &[usize] = &[0usize, 180usize];
const FN_168_GLOBALS: &[usize] = &[2usize];
const FN_168_CALLEES: &[usize] = &[0usize, 0usize];
const FN_169_GLOBALS: &[usize] = &[2usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_170_GLOBALS: &[usize] = &[2usize];
const FN_170_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_171_GLOBALS: &[usize] = &[2usize];
const FN_171_CALLEES: &[usize] = &[0usize, 180usize];
const FN_172_GLOBALS: &[usize] = &[2usize];
const FN_172_CALLEES: &[usize] = &[0usize, 55usize];
const FN_173_GLOBALS: &[usize] = &[2usize];
const FN_173_CALLEES: &[usize] = &[0usize];
const FN_174_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_174_CALLEES: &[usize] = &[0usize, 59usize, 2usize, 8usize];
const FN_175_GLOBALS: &[usize] = &[2usize];
const FN_175_CALLEES: &[usize] = &[0usize];
const FN_176_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_176_CALLEES: &[usize] = &[0usize, 61usize, 2usize, 8usize];
const FN_177_GLOBALS: &[usize] = &[2usize];
const FN_177_CALLEES: &[usize] = &[0usize, 54usize, 10usize, 164usize, 165usize, 1usize];
const FN_178_GLOBALS: &[usize] = &[2usize];
const FN_178_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 172usize, 0usize, 164usize, 165usize, 54usize, 10usize, 20usize, 184usize, 173usize];
const FN_179_GLOBALS: &[usize] = &[2usize];
const FN_179_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 182usize];
const FN_180_GLOBALS: &[usize] = &[2usize];
const FN_180_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 182usize];
const FN_181_GLOBALS: &[usize] = &[2usize];
const FN_181_CALLEES: &[usize] = &[0usize, 3usize, 180usize, 26usize, 174usize, 1usize, 175usize, 176usize, 177usize, 0usize, 19usize, 17usize, 172usize, 165usize, 2usize, 53usize, 1usize];
const FN_182_GLOBALS: &[usize] = &[2usize];
const FN_182_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 174usize, 180usize, 3usize, 178usize, 179usize, 176usize, 1usize, 0usize, 182usize];
const FN_183_GLOBALS: &[usize] = &[2usize];
const FN_183_CALLEES: &[usize] = &[0usize, 60usize, 55usize, 180usize];
const FN_184_GLOBALS: &[usize] = &[2usize];
const FN_184_CALLEES: &[usize] = &[0usize, 66usize, 55usize, 180usize];
const FN_185_GLOBALS: &[usize] = &[2usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 55usize, 3usize, 26usize, 57usize, 60usize, 61usize, 182usize];
const FN_186_GLOBALS: &[usize] = &[2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 55usize, 3usize, 60usize, 182usize];
const FN_187_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_187_CALLEES: &[usize] = &[0usize, 163usize, 55usize, 56usize, 180usize, 13usize, 3usize, 12usize, 8usize, 165usize, 1usize, 20usize, 2usize, 24usize, 182usize];
const FN_188_GLOBALS: &[usize] = &[2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_GLOBALS: &[usize] = &[2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_190_GLOBALS: &[usize] = &[2usize];
const FN_190_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 55usize, 3usize, 6usize, 4usize, 26usize, 177usize, 165usize, 173usize, 2usize, 182usize];
const FN_191_GLOBALS: &[usize] = &[2usize];
const FN_191_CALLEES: &[usize] = &[0usize, 60usize];
const FN_192_GLOBALS: &[usize] = &[2usize];
const FN_192_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize];
const FN_193_GLOBALS: &[usize] = &[2usize];
const FN_193_CALLEES: &[usize] = &[0usize, 27usize, 69usize, 0usize];
const FN_194_GLOBALS: &[usize] = &[2usize];
const FN_194_CALLEES: &[usize] = &[0usize, 3usize, 180usize, 27usize, 60usize, 1usize];
const FN_195_GLOBALS: &[usize] = &[2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 180usize, 7usize, 1usize, 182usize, 9usize, 2usize];
const FN_196_GLOBALS: &[usize] = &[2usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 180usize, 27usize, 60usize, 13usize, 182usize, 3usize];
const FN_197_GLOBALS: &[usize] = &[2usize];
const FN_197_CALLEES: &[usize] = &[0usize, 1usize, 180usize, 27usize, 60usize, 61usize, 62usize, 7usize, 182usize, 164usize, 184usize, 2usize];
const FN_198_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_198_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 180usize, 19usize, 0usize, 17usize];
const FN_199_GLOBALS: &[usize] = &[2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 180usize, 1usize, 5usize, 70usize, 7usize, 182usize, 164usize, 184usize, 173usize, 177usize, 2usize];
const FN_200_GLOBALS: &[usize] = &[2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 26usize, 174usize, 175usize, 176usize, 177usize];
const FN_201_GLOBALS: &[usize] = &[2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 180usize, 12usize, 180usize, 181usize, 7usize, 26usize, 5usize, 0usize, 182usize];
const FN_202_GLOBALS: &[usize] = &[2usize];
const FN_202_CALLEES: &[usize] = &[0usize, 54usize];
const FN_203_GLOBALS: &[usize] = &[2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 3usize];
const FN_204_GLOBALS: &[usize] = &[2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 13usize, 180usize];
const FN_205_GLOBALS: &[usize] = &[2usize];
const FN_205_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 27usize, 3usize, 1usize, 182usize, 2usize, 13usize, 182usize];
const FN_206_GLOBALS: &[usize] = &[2usize];
const FN_206_CALLEES: &[usize] = &[0usize, 180usize, 2usize, 0usize, 1usize, 13usize, 4usize, 27usize, 182usize];
const FN_207_GLOBALS: &[usize] = &[2usize];
const FN_207_CALLEES: &[usize] = &[0usize, 53usize];
const FN_208_GLOBALS: &[usize] = &[2usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_GLOBALS: &[usize] = &[2usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_GLOBALS: &[usize] = &[2usize];
const FN_210_CALLEES: &[usize] = &[0usize];
const FN_211_GLOBALS: &[usize] = &[2usize];
const FN_211_CALLEES: &[usize] = &[0usize];
const FN_212_GLOBALS: &[usize] = &[2usize];
const FN_212_CALLEES: &[usize] = &[0usize];
const FN_213_GLOBALS: &[usize] = &[2usize];
const FN_213_CALLEES: &[usize] = &[0usize];
const FN_214_GLOBALS: &[usize] = &[2usize];
const FN_214_CALLEES: &[usize] = &[0usize, 178usize, 179usize, 175usize];
const FN_215_GLOBALS: &[usize] = &[2usize];
const FN_215_CALLEES: &[usize] = &[0usize, 60usize];
const FN_216_GLOBALS: &[usize] = &[2usize];
const FN_216_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 1usize, 27usize, 60usize];
const FN_217_GLOBALS: &[usize] = &[2usize];
const FN_217_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize, 1usize, 8usize];
const FN_218_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 180usize, 3usize, 2usize, 13usize, 4usize, 182usize];
const FN_219_GLOBALS: &[usize] = &[2usize];
const FN_219_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 3usize, 55usize, 2usize, 13usize, 4usize, 182usize];
const FN_220_GLOBALS: &[usize] = &[2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 13usize, 3usize, 8usize, 180usize, 182usize];
const FN_221_GLOBALS: &[usize] = &[2usize];
const FN_221_CALLEES: &[usize] = &[0usize, 27usize, 1usize, 13usize, 4usize, 182usize];
const FN_222_GLOBALS: &[usize] = &[2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 81usize, 13usize, 2usize, 1usize, 3usize, 182usize, 1usize, 13usize, 184usize, 180usize];
const FN_223_GLOBALS: &[usize] = &[2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 104usize];
const FN_224_GLOBALS: &[usize] = &[2usize];
const FN_224_CALLEES: &[usize] = &[0usize];
const FN_225_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_225_CALLEES: &[usize] = &[0usize, 64usize, 185usize, 65usize, 180usize, 79usize];
const FN_226_GLOBALS: &[usize] = &[2usize];
const FN_226_CALLEES: &[usize] = &[0usize, 185usize];
const FN_227_GLOBALS: &[usize] = &[2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 27usize, 60usize, 1usize, 78usize, 0usize, 0usize, 2usize];
const FN_228_GLOBALS: &[usize] = &[2usize];
const FN_228_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 3usize, 4usize, 7usize];
const FN_229_GLOBALS: &[usize] = &[2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 3usize];
const FN_230_GLOBALS: &[usize] = &[2usize];
const FN_230_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_231_GLOBALS: &[usize] = &[2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_232_GLOBALS: &[usize] = &[2usize];
const FN_232_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_233_GLOBALS: &[usize] = &[2usize];
const FN_233_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_234_GLOBALS: &[usize] = &[2usize];
const FN_234_CALLEES: &[usize] = &[0usize, 43usize, 73usize, 180usize];
const FN_235_GLOBALS: &[usize] = &[2usize];
const FN_235_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 73usize];
const FN_236_GLOBALS: &[usize] = &[2usize];
const FN_236_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 13usize, 73usize];
const FN_237_GLOBALS: &[usize] = &[2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 6usize, 73usize];
const FN_238_GLOBALS: &[usize] = &[2usize];
const FN_238_CALLEES: &[usize] = &[0usize, 180usize, 7usize, 72usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_239_GLOBALS: &[usize] = &[2usize];
const FN_239_CALLEES: &[usize] = &[0usize, 180usize, 7usize, 72usize, 5usize, 3usize, 7usize, 4usize, 0usize, 8usize];
const FN_240_GLOBALS: &[usize] = &[2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 180usize, 3usize, 182usize];
const FN_241_GLOBALS: &[usize] = &[2usize];
const FN_241_CALLEES: &[usize] = &[0usize, 180usize, 163usize, 73usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 182usize, 95usize];
const FN_242_GLOBALS: &[usize] = &[2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 13usize, 1usize, 3usize, 182usize, 95usize];
const FN_243_GLOBALS: &[usize] = &[2usize];
const FN_243_CALLEES: &[usize] = &[0usize, 7usize, 180usize, 72usize, 163usize, 9usize, 4usize, 4usize];
const FN_244_GLOBALS: &[usize] = &[2usize];
const FN_244_CALLEES: &[usize] = &[0usize, 82usize, 98usize];
const FN_245_GLOBALS: &[usize] = &[2usize];
const FN_245_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 96usize, 185usize, 80usize];
const FN_246_GLOBALS: &[usize] = &[2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 180usize, 72usize, 163usize, 9usize, 4usize, 13usize, 73usize, 10usize, 1usize];
const FN_247_GLOBALS: &[usize] = &[2usize];
const FN_247_CALLEES: &[usize] = &[0usize, 82usize, 101usize];
const FN_248_GLOBALS: &[usize] = &[2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 85usize, 180usize, 97usize, 185usize, 1usize, 96usize, 80usize];
const FN_249_GLOBALS: &[usize] = &[2usize];
const FN_249_CALLEES: &[usize] = &[0usize, 180usize];
const FN_250_GLOBALS: &[usize] = &[2usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_GLOBALS: &[usize] = &[2usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_GLOBALS: &[usize] = &[2usize];
const FN_252_CALLEES: &[usize] = &[0usize, 64usize];
const FN_253_GLOBALS: &[usize] = &[2usize];
const FN_253_CALLEES: &[usize] = &[0usize, 65usize, 180usize];
const FN_254_GLOBALS: &[usize] = &[2usize];
const FN_254_CALLEES: &[usize] = &[0usize, 180usize, 109usize];
const FN_255_GLOBALS: &[usize] = &[2usize];
const FN_255_CALLEES: &[usize] = &[0usize, 180usize, 104usize];
const FN_256_GLOBALS: &[usize] = &[2usize];
const FN_256_CALLEES: &[usize] = &[0usize, 180usize, 7usize, 5usize, 27usize, 1usize, 182usize];
const FN_257_GLOBALS: &[usize] = &[2usize];
const FN_257_CALLEES: &[usize] = &[0usize, 27usize, 180usize];
const FN_258_GLOBALS: &[usize] = &[2usize];
const FN_258_CALLEES: &[usize] = &[0usize, 26usize, 180usize];
const FN_259_GLOBALS: &[usize] = &[2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 13usize, 92usize, 3usize, 182usize];
const FN_260_GLOBALS: &[usize] = &[2usize];
const FN_260_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_261_GLOBALS: &[usize] = &[2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 176usize];
const FN_262_GLOBALS: &[usize] = &[2usize];
const FN_262_CALLEES: &[usize] = &[0usize, 163usize];
const FN_263_GLOBALS: &[usize] = &[2usize];
const FN_263_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 182usize];
const FN_264_GLOBALS: &[usize] = &[2usize];
const FN_264_CALLEES: &[usize] = &[0usize, 183usize];
const FN_265_GLOBALS: &[usize] = &[2usize];
const FN_265_CALLEES: &[usize] = &[0usize, 111usize];
const FN_266_GLOBALS: &[usize] = &[2usize, 29usize, 30usize];
const FN_266_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_267_GLOBALS: &[usize] = &[2usize];
const FN_267_CALLEES: &[usize] = &[0usize, 180usize, 163usize, 7usize, 4usize, 28usize, 5usize, 2usize, 27usize, 182usize, 1usize];
const FN_268_GLOBALS: &[usize] = &[2usize];
const FN_268_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 5usize, 7usize, 2usize, 114usize, 5usize, 182usize, 7usize];
const FN_269_GLOBALS: &[usize] = &[2usize];
const FN_269_CALLEES: &[usize] = &[0usize, 72usize, 0usize];
const FN_270_GLOBALS: &[usize] = &[2usize];
const FN_270_CALLEES: &[usize] = &[0usize, 0usize];
const FN_271_GLOBALS: &[usize] = &[2usize];
const FN_271_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 182usize];
const FN_272_GLOBALS: &[usize] = &[2usize];
const FN_272_CALLEES: &[usize] = &[0usize, 4usize, 27usize, 180usize, 112usize];
const FN_273_GLOBALS: &[usize] = &[2usize];
const FN_273_CALLEES: &[usize] = &[0usize, 4usize, 27usize, 180usize, 112usize, 13usize, 4usize, 3usize, 182usize, 1usize];
const FN_274_GLOBALS: &[usize] = &[2usize];
const FN_274_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 4usize, 3usize, 182usize];
const FN_275_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_275_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 113usize];
const FN_276_GLOBALS: &[usize] = &[2usize, 29usize, 30usize];
const FN_276_CALLEES: &[usize] = &[0usize, 72usize, 5usize, 3usize];
const FN_277_GLOBALS: &[usize] = &[2usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 178usize, 179usize, 175usize];
const FN_278_GLOBALS: &[usize] = &[2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 180usize, 4usize, 5usize, 2usize, 182usize];
const FN_279_GLOBALS: &[usize] = &[2usize];
const FN_279_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 180usize, 3usize, 183usize, 182usize];
const FN_280_GLOBALS: &[usize] = &[2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 180usize, 120usize];
const FN_281_GLOBALS: &[usize] = &[2usize];
const FN_281_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_282_GLOBALS: &[usize] = &[2usize];
const FN_282_CALLEES: &[usize] = &[0usize, 60usize];
const FN_283_GLOBALS: &[usize] = &[2usize];
const FN_283_CALLEES: &[usize] = &[0usize, 60usize];
const FN_284_GLOBALS: &[usize] = &[2usize];
const FN_284_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_285_GLOBALS: &[usize] = &[2usize];
const FN_285_CALLEES: &[usize] = &[0usize, 2usize, 13usize, 180usize];
const FN_286_GLOBALS: &[usize] = &[2usize];
const FN_286_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 180usize, 4usize, 5usize, 2usize, 182usize, 1usize, 175usize, 12usize, 111usize, 107usize];
const FN_287_GLOBALS: &[usize] = &[2usize];
const FN_287_CALLEES: &[usize] = &[0usize, 180usize, 180usize, 120usize, 0usize, 183usize, 4usize, 13usize, 3usize, 182usize];
const FN_288_GLOBALS: &[usize] = &[2usize];
const FN_288_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_289_GLOBALS: &[usize] = &[2usize, 27usize, 32usize];
const FN_289_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 5usize];
const FN_290_GLOBALS: &[usize] = &[2usize];
const FN_290_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_291_GLOBALS: &[usize] = &[2usize];
const FN_291_CALLEES: &[usize] = &[0usize, 4usize, 74usize];
const FN_292_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_292_CALLEES: &[usize] = &[0usize, 60usize, 77usize];
const FN_293_GLOBALS: &[usize] = &[2usize];
const FN_293_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 180usize, 120usize, 72usize, 113usize];
const FN_294_GLOBALS: &[usize] = &[2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 129usize];
const FN_295_GLOBALS: &[usize] = &[2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize];
const FN_296_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_296_CALLEES: &[usize] = &[0usize, 60usize];
const FN_297_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_297_CALLEES: &[usize] = &[0usize, 60usize, 0usize, 180usize, 0usize, 2usize, 183usize];
const FN_298_GLOBALS: &[usize] = &[2usize];
const FN_298_CALLEES: &[usize] = &[0usize, 4usize, 75usize];
const FN_299_GLOBALS: &[usize] = &[2usize];
const FN_299_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_300_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_300_CALLEES: &[usize] = &[0usize, 60usize, 76usize];
const FN_301_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_301_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 2usize, 0usize, 105usize, 62usize, 106usize];
const FN_302_GLOBALS: &[usize] = &[2usize];
const FN_302_CALLEES: &[usize] = &[0usize, 12usize, 180usize, 186usize];
const FN_303_GLOBALS: &[usize] = &[2usize];
const FN_303_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_304_GLOBALS: &[usize] = &[2usize];
const FN_304_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_305_GLOBALS: &[usize] = &[2usize];
const FN_305_CALLEES: &[usize] = &[0usize, 4usize, 180usize, 183usize, 7usize, 72usize, 4usize, 2usize, 5usize, 2usize, 182usize];
const FN_306_GLOBALS: &[usize] = &[2usize];
const FN_306_CALLEES: &[usize] = &[0usize, 13usize, 60usize, 180usize, 3usize, 182usize];
const FN_307_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_307_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 120usize, 180usize, 62usize, 13usize, 3usize, 182usize];
const FN_308_GLOBALS: &[usize] = &[2usize];
const FN_308_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_309_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 39usize];
const FN_309_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_310_GLOBALS: &[usize] = &[2usize];
const FN_310_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 144usize, 2usize, 4usize, 146usize, 119usize, 182usize];
const FN_311_GLOBALS: &[usize] = &[2usize];
const FN_311_CALLEES: &[usize] = &[0usize, 184usize, 180usize];
const FN_312_GLOBALS: &[usize] = &[2usize];
const FN_312_CALLEES: &[usize] = &[0usize, 180usize, 170usize];
const FN_313_GLOBALS: &[usize] = &[2usize, 28usize];
const FN_313_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 182usize];
const FN_314_GLOBALS: &[usize] = &[2usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 180usize, 183usize, 3usize, 182usize];
const FN_315_GLOBALS: &[usize] = &[2usize];
const FN_315_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_316_GLOBALS: &[usize] = &[2usize];
const FN_316_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 110usize];
const FN_317_GLOBALS: &[usize] = &[2usize];
const FN_317_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 13usize, 4usize, 3usize, 182usize, 1usize];
const FN_318_GLOBALS: &[usize] = &[2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 180usize, 64usize, 84usize, 186usize, 120usize, 65usize, 122usize, 0usize];
const FN_319_GLOBALS: &[usize] = &[2usize];
const FN_319_CALLEES: &[usize] = &[0usize, 180usize, 120usize, 0usize, 183usize, 120usize, 72usize];
const FN_320_GLOBALS: &[usize] = &[2usize];
const FN_320_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 73usize, 183usize, 182usize, 120usize, 0usize, 4usize, 120usize];
const FN_321_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_321_CALLEES: &[usize] = &[0usize, 117usize, 180usize, 13usize, 0usize, 60usize, 3usize, 116usize, 0usize, 175usize, 4usize, 3usize, 13usize, 4usize, 1usize, 182usize];
const FN_322_GLOBALS: &[usize] = &[2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 121usize, 176usize, 180usize, 2usize];
const FN_323_GLOBALS: &[usize] = &[2usize];
const FN_323_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 4usize, 182usize, 120usize, 0usize, 183usize, 180usize, 120usize, 72usize];
const FN_324_GLOBALS: &[usize] = &[2usize];
const FN_324_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 1usize, 4usize, 182usize, 120usize, 0usize, 183usize, 120usize, 72usize, 180usize, 14usize];
const FN_325_GLOBALS: &[usize] = &[2usize];
const FN_325_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 0usize];
const FN_326_GLOBALS: &[usize] = &[2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 180usize];
const FN_327_GLOBALS: &[usize] = &[2usize];
const FN_327_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 13usize, 73usize, 3usize, 182usize];
const FN_328_GLOBALS: &[usize] = &[2usize];
const FN_328_CALLEES: &[usize] = &[0usize, 113usize, 121usize, 175usize, 180usize, 0usize, 183usize, 73usize, 0usize, 0usize];
const FN_329_GLOBALS: &[usize] = &[2usize];
const FN_329_CALLEES: &[usize] = &[0usize, 183usize, 180usize, 72usize, 13usize, 3usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_330_GLOBALS: &[usize] = &[2usize, 28usize];
const FN_330_CALLEES: &[usize] = &[0usize, 13usize, 72usize, 3usize, 180usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_331_GLOBALS: &[usize] = &[2usize];
const FN_331_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 124usize, 72usize, 113usize, 121usize, 175usize, 138usize, 2usize, 133usize, 125usize, 0usize, 60usize];
const FN_332_GLOBALS: &[usize] = &[2usize];
const FN_332_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 180usize, 113usize, 3usize, 124usize, 113usize, 15usize, 175usize];
const FN_333_GLOBALS: &[usize] = &[2usize];
const FN_333_CALLEES: &[usize] = &[0usize, 180usize, 6usize];
const FN_334_GLOBALS: &[usize] = &[2usize];
const FN_334_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 13usize];
const FN_335_GLOBALS: &[usize] = &[2usize, 27usize, 34usize, 29usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 3usize, 74usize, 72usize, 0usize, 175usize, 4usize, 62usize, 75usize, 113usize, 1usize, 5usize, 2usize, 182usize];
const FN_336_GLOBALS: &[usize] = &[2usize];
const FN_336_CALLEES: &[usize] = &[0usize, 148usize, 180usize, 0usize];
const FN_337_GLOBALS: &[usize] = &[2usize];
const FN_337_CALLEES: &[usize] = &[0usize, 10usize, 150usize];
const FN_338_GLOBALS: &[usize] = &[2usize, 27usize, 34usize, 29usize];
const FN_338_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 74usize, 62usize, 75usize, 72usize, 113usize, 5usize, 2usize];
const FN_339_GLOBALS: &[usize] = &[2usize];
const FN_339_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 73usize, 183usize, 182usize, 137usize, 64usize, 84usize, 186usize, 120usize, 12usize, 65usize, 180usize, 71usize];
const FN_340_GLOBALS: &[usize] = &[2usize];
const FN_340_CALLEES: &[usize] = &[0usize, 176usize, 180usize, 65usize, 120usize];
const FN_341_GLOBALS: &[usize] = &[2usize];
const FN_341_CALLEES: &[usize] = &[0usize, 130usize, 150usize];
const FN_342_GLOBALS: &[usize] = &[2usize];
const FN_342_CALLEES: &[usize] = &[0usize, 9usize, 150usize];
const FN_343_GLOBALS: &[usize] = &[2usize];
const FN_343_CALLEES: &[usize] = &[0usize, 84usize, 180usize, 186usize, 120usize, 12usize, 65usize, 180usize, 71usize];
const FN_344_GLOBALS: &[usize] = &[2usize];
const FN_344_CALLEES: &[usize] = &[0usize, 180usize, 65usize, 120usize];
const FN_345_GLOBALS: &[usize] = &[2usize];
const FN_345_CALLEES: &[usize] = &[0usize, 180usize, 102usize, 64usize, 73usize, 13usize, 3usize, 183usize, 182usize, 7usize, 5usize, 130usize];
const FN_346_GLOBALS: &[usize] = &[2usize];
const FN_346_CALLEES: &[usize] = &[0usize, 136usize, 127usize, 180usize, 64usize, 9usize];
const FN_347_GLOBALS: &[usize] = &[2usize];
const FN_347_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 0usize, 72usize, 113usize, 122usize, 175usize, 142usize, 118usize];
const FN_348_GLOBALS: &[usize] = &[2usize];
const FN_348_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 72usize, 113usize, 122usize, 175usize, 142usize, 118usize];
const FN_349_GLOBALS: &[usize] = &[2usize];
const FN_349_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 3usize, 72usize, 113usize, 122usize, 175usize, 119usize, 111usize];
const FN_350_GLOBALS: &[usize] = &[2usize];
const FN_350_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 72usize, 113usize, 11usize];
const FN_351_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_351_CALLEES: &[usize] = &[0usize, 117usize, 180usize, 13usize, 0usize, 60usize, 3usize, 116usize, 72usize, 112usize, 2usize, 175usize, 11usize, 4usize, 182usize];
const FN_352_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_352_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 3usize, 62usize, 182usize];
const FN_353_GLOBALS: &[usize] = &[2usize];
const FN_353_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 180usize, 121usize, 176usize, 0usize, 60usize, 132usize, 127usize, 140usize, 141usize, 113usize, 13usize, 175usize, 14usize];
const FN_354_GLOBALS: &[usize] = &[2usize];
const FN_354_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_355_GLOBALS: &[usize] = &[2usize];
const FN_355_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_356_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 180usize, 0usize, 62usize, 60usize, 0usize];
const FN_357_GLOBALS: &[usize] = &[2usize];
const FN_357_CALLEES: &[usize] = &[0usize, 0usize, 180usize, 0usize];
const FN_358_GLOBALS: &[usize] = &[2usize];
const FN_358_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 76usize, 180usize, 121usize, 176usize, 127usize, 140usize, 141usize, 128usize, 113usize, 2usize];
const FN_359_GLOBALS: &[usize] = &[2usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 72usize, 163usize, 3usize, 182usize];
const FN_360_GLOBALS: &[usize] = &[2usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 124usize, 72usize, 113usize, 122usize, 175usize, 0usize, 163usize, 3usize, 182usize];
const FN_361_GLOBALS: &[usize] = &[2usize];
const FN_361_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 123usize, 113usize, 113usize, 73usize, 0usize, 72usize, 122usize, 175usize, 0usize, 183usize, 124usize, 163usize, 3usize, 182usize];
const FN_362_GLOBALS: &[usize] = &[2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 128usize, 175usize, 180usize, 176usize, 139usize, 65usize, 120usize, 136usize, 2usize, 133usize, 132usize, 134usize, 0usize, 183usize, 6usize];
const FN_363_GLOBALS: &[usize] = &[2usize];
const FN_363_CALLEES: &[usize] = &[0usize, 112usize, 180usize, 120usize, 126usize, 149usize, 176usize, 113usize, 15usize, 0usize];
const FN_364_GLOBALS: &[usize] = &[2usize];
const FN_364_CALLEES: &[usize] = &[0usize, 112usize, 180usize, 120usize, 121usize, 175usize, 176usize, 0usize, 60usize, 113usize, 180usize, 126usize, 149usize, 2usize, 15usize, 0usize];
const FN_365_GLOBALS: &[usize] = &[2usize];
const FN_365_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 4usize, 180usize, 183usize, 116usize, 72usize, 122usize, 175usize, 127usize, 11usize, 121usize, 60usize, 132usize, 117usize, 2usize];
const FN_366_GLOBALS: &[usize] = &[2usize];
const FN_366_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 180usize, 120usize, 0usize, 183usize, 72usize, 2usize, 4usize, 13usize, 3usize, 13usize, 4usize, 182usize, 12usize, 138usize];
const FN_367_GLOBALS: &[usize] = &[2usize, 38usize, 39usize];
const FN_367_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 5usize, 163usize, 0usize];
const FN_368_GLOBALS: &[usize] = &[2usize];
const FN_368_CALLEES: &[usize] = &[0usize, 1usize, 175usize];
const FN_369_GLOBALS: &[usize] = &[2usize];
const FN_369_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 3usize, 72usize, 113usize, 122usize, 175usize, 142usize, 152usize];
const FN_370_GLOBALS: &[usize] = &[2usize, 37usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 180usize, 5usize, 151usize, 0usize, 113usize, 1usize, 135usize];
const FN_371_GLOBALS: &[usize] = &[2usize];
const FN_371_CALLEES: &[usize] = &[0usize, 73usize, 13usize, 180usize, 3usize, 183usize, 4usize, 182usize];
const FN_372_GLOBALS: &[usize] = &[2usize];
const FN_372_CALLEES: &[usize] = &[0usize, 113usize, 180usize, 180usize, 120usize, 147usize, 27usize, 4usize, 163usize];
const FN_373_GLOBALS: &[usize] = &[2usize];
const FN_373_CALLEES: &[usize] = &[0usize, 180usize];
const FN_374_GLOBALS: &[usize] = &[2usize];
const FN_374_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 27usize, 180usize, 5usize, 182usize];
const FN_375_GLOBALS: &[usize] = &[2usize];
const FN_375_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 175usize, 12usize, 180usize, 3usize, 182usize];
const FN_376_GLOBALS: &[usize] = &[2usize];
const FN_376_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 13usize, 4usize, 7usize, 72usize, 5usize, 2usize, 182usize, 3usize];
const FN_377_GLOBALS: &[usize] = &[2usize];
const FN_377_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 174usize, 175usize, 27usize, 4usize, 73usize, 112usize, 102usize, 4usize, 182usize];
const FN_378_GLOBALS: &[usize] = &[2usize];
const FN_378_CALLEES: &[usize] = &[0usize, 13usize, 112usize, 180usize, 102usize, 123usize, 3usize, 182usize, 187usize, 4usize, 113usize];
const FN_379_GLOBALS: &[usize] = &[2usize];
const FN_379_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 72usize];
const FN_380_GLOBALS: &[usize] = &[2usize];
const FN_380_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 17usize];
const FN_381_GLOBALS: &[usize] = &[2usize];
const FN_381_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 0usize, 3usize, 17usize];
const FN_382_GLOBALS: &[usize] = &[2usize];
const FN_382_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 17usize, 163usize, 3usize, 3usize, 4usize, 182usize];
const FN_383_GLOBALS: &[usize] = &[2usize];
const FN_383_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 18usize, 3usize, 3usize];
const FN_384_GLOBALS: &[usize] = &[2usize];
const FN_384_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 1usize, 0usize, 18usize, 3usize, 8usize, 3usize];
const FN_385_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_385_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 105usize, 17usize, 3usize, 62usize, 106usize, 182usize];
const FN_386_GLOBALS: &[usize] = &[2usize];
const FN_386_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 18usize, 3usize, 3usize, 2usize, 0usize, 13usize, 13usize, 4usize, 182usize];
const FN_387_GLOBALS: &[usize] = &[2usize];
const FN_387_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 0usize, 13usize, 16usize, 153usize, 13usize, 3usize, 3usize, 17usize, 7usize, 5usize, 6usize, 182usize];
const FN_388_GLOBALS: &[usize] = &[2usize];
const FN_388_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 180usize, 3usize, 182usize];
const FN_389_GLOBALS: &[usize] = &[2usize];
const FN_389_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 183usize, 1usize, 2usize, 16usize, 0usize, 13usize, 163usize, 19usize, 7usize, 112usize, 113usize, 155usize, 6usize, 5usize];
const FN_390_GLOBALS: &[usize] = &[2usize];
const FN_390_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 13usize, 3usize, 13usize, 4usize, 182usize];
const FN_391_GLOBALS: &[usize] = &[2usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 4usize, 4usize, 182usize];
const FN_392_GLOBALS: &[usize] = &[2usize];
const FN_392_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 180usize, 174usize, 175usize, 2usize, 1usize, 182usize];
const FN_393_GLOBALS: &[usize] = &[2usize];
const FN_393_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 180usize, 0usize, 183usize, 0usize, 13usize, 16usize, 153usize, 111usize, 28usize, 110usize, 3usize, 4usize, 182usize];
const FN_394_GLOBALS: &[usize] = &[2usize];
const FN_394_CALLEES: &[usize] = &[0usize, 153usize, 140usize, 180usize, 13usize, 29usize, 73usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 5usize, 125usize, 60usize, 131usize, 5usize, 3usize, 4usize, 28usize, 112usize, 4usize, 3usize, 182usize, 1usize, 158usize, 118usize, 141usize];
const FN_395_GLOBALS: &[usize] = &[2usize];
const FN_395_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 73usize, 0usize, 72usize, 113usize, 122usize, 175usize, 16usize];
const FN_396_GLOBALS: &[usize] = &[2usize];
const FN_396_CALLEES: &[usize] = &[0usize, 112usize];
const FN_397_GLOBALS: &[usize] = &[2usize];
const FN_397_CALLEES: &[usize] = &[0usize, 156usize, 180usize, 18usize, 164usize, 19usize, 162usize, 20usize];
const FN_398_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_398_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 30usize, 2usize, 60usize, 77usize, 31usize, 182usize, 3usize, 72usize, 113usize, 73usize, 0usize, 122usize, 175usize, 176usize, 132usize, 134usize, 0usize, 183usize, 4usize, 121usize, 28usize, 110usize];
const FN_399_GLOBALS: &[usize] = &[2usize];
const FN_399_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 112usize, 4usize, 66usize, 182usize];
const FN_400_GLOBALS: &[usize] = &[2usize];
const FN_400_CALLEES: &[usize] = &[0usize, 111usize];
const FN_401_GLOBALS: &[usize] = &[2usize];
const FN_401_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 27usize, 4usize, 28usize, 4usize, 182usize, 1usize, 30usize, 14usize, 111usize, 115usize, 145usize, 31usize, 2usize, 0usize, 163usize];
const FN_402_GLOBALS: &[usize] = &[2usize];
const FN_402_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 118usize, 116usize, 3usize, 182usize, 180usize];
const FN_403_GLOBALS: &[usize] = &[2usize];
const FN_403_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 116usize, 157usize, 4usize, 182usize];
const FN_404_GLOBALS: &[usize] = &[2usize];
const FN_404_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize];
const FN_405_GLOBALS: &[usize] = &[2usize];
const FN_405_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize, 2usize, 3usize, 118usize, 7usize, 5usize, 115usize, 182usize, 13usize, 3usize, 66usize, 4usize, 13usize, 67usize];
const FN_406_GLOBALS: &[usize] = &[2usize];
const FN_406_CALLEES: &[usize] = &[0usize, 116usize, 180usize, 73usize, 142usize, 153usize, 5usize, 175usize, 176usize, 125usize, 0usize, 60usize, 113usize, 121usize, 132usize, 5usize, 3usize, 13usize, 7usize, 5usize, 115usize, 182usize, 3usize];
const FN_407_GLOBALS: &[usize] = &[2usize];
const FN_407_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 115usize, 118usize, 3usize, 117usize, 116usize, 28usize, 154usize, 16usize, 111usize, 6usize, 182usize];
const FN_408_GLOBALS: &[usize] = &[2usize];
const FN_408_CALLEES: &[usize] = &[0usize, 30usize, 14usize, 116usize, 27usize, 180usize, 143usize, 31usize, 2usize, 0usize, 4usize, 182usize];
const FN_409_GLOBALS: &[usize] = &[2usize];
const FN_409_CALLEES: &[usize] = &[0usize, 30usize, 14usize, 27usize, 180usize, 31usize, 2usize, 0usize, 4usize, 182usize];
const FN_410_GLOBALS: &[usize] = &[2usize];
const FN_410_CALLEES: &[usize] = &[0usize, 160usize, 7usize, 4usize, 27usize, 180usize, 0usize, 4usize, 0usize, 30usize, 32usize, 2usize, 13usize, 31usize, 3usize, 182usize, 146usize];
const FN_411_GLOBALS: &[usize] = &[2usize];
const FN_411_CALLEES: &[usize] = &[0usize, 160usize, 13usize, 30usize, 2usize, 180usize, 14usize, 0usize, 4usize, 27usize, 31usize, 182usize, 3usize];
const FN_412_GLOBALS: &[usize] = &[2usize];
const FN_412_CALLEES: &[usize] = &[0usize, 161usize, 30usize, 13usize, 31usize, 180usize, 27usize, 14usize, 32usize, 2usize, 0usize, 182usize, 3usize, 118usize, 146usize];
const FN_413_GLOBALS: &[usize] = &[2usize];
const FN_413_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 112usize];
const FN_414_GLOBALS: &[usize] = &[2usize];
const FN_414_CALLEES: &[usize] = &[0usize, 0usize, 148usize, 13usize, 141usize, 147usize, 4usize, 180usize, 3usize, 182usize, 160usize, 30usize, 31usize, 27usize, 2usize, 4usize];
const FN_415_GLOBALS: &[usize] = &[2usize];
const FN_415_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_416_GLOBALS: &[usize] = &[2usize];
const FN_416_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 13usize, 4usize, 155usize, 182usize];
const FN_417_GLOBALS: &[usize] = &[2usize];
const FN_417_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 180usize, 118usize, 4usize, 182usize, 141usize];
const FN_418_GLOBALS: &[usize] = &[2usize];
const FN_418_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 30usize, 13usize, 31usize, 180usize, 27usize, 3usize, 182usize, 111usize, 2usize, 4usize, 8usize];
const FN_419_GLOBALS: &[usize] = &[2usize];
const FN_419_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 67usize, 4usize, 66usize, 182usize];
const FN_420_GLOBALS: &[usize] = &[2usize];
const FN_420_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 4usize, 4usize, 67usize, 66usize, 182usize];
const FN_421_GLOBALS: &[usize] = &[2usize];
const FN_421_CALLEES: &[usize] = &[0usize, 180usize, 140usize, 73usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 131usize, 111usize];
const FN_422_GLOBALS: &[usize] = &[2usize];
const FN_422_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 3usize, 17usize];
const FN_423_GLOBALS: &[usize] = &[2usize];
const FN_423_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_424_GLOBALS: &[usize] = &[2usize];
const FN_424_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_425_GLOBALS: &[usize] = &[2usize];
const FN_425_CALLEES: &[usize] = &[0usize, 7usize, 180usize, 0usize, 13usize, 5usize, 116usize, 117usize, 3usize, 28usize, 73usize, 5usize, 175usize, 125usize, 0usize, 60usize];
const FN_426_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_426_CALLEES: &[usize] = &[0usize, 72usize, 60usize, 62usize, 180usize, 142usize, 113usize, 121usize, 175usize, 125usize, 0usize];
const FN_427_GLOBALS: &[usize] = &[2usize];
const FN_427_CALLEES: &[usize] = &[0usize, 9usize, 10usize];
const FN_428_GLOBALS: &[usize] = &[2usize];
const FN_428_CALLEES: &[usize] = &[0usize, 150usize, 180usize, 3usize, 2usize, 0usize, 183usize, 20usize, 149usize, 0usize];
const FN_429_GLOBALS: &[usize] = &[2usize];
const FN_429_CALLEES: &[usize] = &[0usize, 5usize, 175usize, 180usize, 176usize, 125usize, 0usize, 183usize, 72usize, 2usize, 4usize, 21usize, 2usize, 16usize, 0usize, 13usize, 18usize, 163usize, 3usize, 20usize, 149usize, 0usize];
const FN_430_GLOBALS: &[usize] = &[2usize];
const FN_430_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 156usize];
const FN_431_GLOBALS: &[usize] = &[2usize];
const FN_431_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 17usize];
const FN_432_GLOBALS: &[usize] = &[2usize];
const FN_432_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 17usize, 144usize];
const FN_433_GLOBALS: &[usize] = &[2usize];
const FN_433_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 149usize];
const FN_434_GLOBALS: &[usize] = &[2usize];
const FN_434_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 0usize, 1usize, 151usize];
const FN_435_GLOBALS: &[usize] = &[2usize];
const FN_435_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 0usize, 1usize, 151usize, 175usize, 180usize, 176usize, 159usize, 165usize, 167usize, 166usize];
const FN_436_GLOBALS: &[usize] = &[2usize];
const FN_436_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 2usize, 4usize, 0usize, 113usize, 122usize, 175usize, 126usize, 3usize, 0usize, 183usize, 11usize];
const FN_437_GLOBALS: &[usize] = &[2usize];
const FN_437_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 3usize, 156usize];
const FN_438_GLOBALS: &[usize] = &[2usize];
const FN_438_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 0usize];
const FN_439_GLOBALS: &[usize] = &[2usize];
const FN_439_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 180usize, 2usize, 1usize, 182usize];
const FN_440_GLOBALS: &[usize] = &[2usize];
const FN_440_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 13usize, 72usize, 28usize, 163usize, 3usize, 73usize, 27usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 182usize];
const FN_441_GLOBALS: &[usize] = &[2usize];
const FN_441_CALLEES: &[usize] = &[0usize, 180usize, 125usize, 13usize, 14usize, 3usize, 0usize, 28usize, 163usize, 72usize, 182usize, 1usize, 154usize, 155usize, 172usize, 157usize, 175usize, 112usize, 4usize, 27usize];
const FN_442_GLOBALS: &[usize] = &[2usize];
const FN_442_CALLEES: &[usize] = &[0usize, 180usize, 126usize, 175usize, 5usize];
const FN_443_GLOBALS: &[usize] = &[2usize];
const FN_443_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 13usize, 73usize, 123usize, 116usize, 117usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 60usize, 1usize, 154usize, 3usize, 182usize, 155usize, 172usize, 157usize];
const FN_444_GLOBALS: &[usize] = &[2usize];
const FN_444_CALLEES: &[usize] = &[0usize, 11usize, 176usize, 175usize, 180usize, 180usize, 120usize, 8usize];
const FN_445_GLOBALS: &[usize] = &[2usize];
const FN_445_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize, 17usize, 144usize, 175usize, 8usize, 7usize, 5usize];
const FN_446_GLOBALS: &[usize] = &[2usize];
const FN_446_CALLEES: &[usize] = &[0usize, 175usize, 60usize, 180usize, 173usize, 126usize];
const FN_447_GLOBALS: &[usize] = &[2usize];
const FN_447_CALLEES: &[usize] = &[0usize, 126usize, 175usize, 180usize, 127usize, 64usize, 151usize, 159usize, 165usize, 167usize, 180usize, 120usize, 166usize, 22usize, 173usize, 9usize, 10usize, 23usize, 17usize, 144usize, 9usize, 10usize];
const FN_448_GLOBALS: &[usize] = &[2usize];
const FN_448_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 180usize, 13usize, 3usize, 67usize, 4usize, 68usize, 6usize, 182usize];
const FN_449_GLOBALS: &[usize] = &[2usize];
const FN_449_CALLEES: &[usize] = &[0usize, 180usize, 22usize, 173usize, 9usize, 180usize, 120usize, 10usize];
const FN_450_GLOBALS: &[usize] = &[2usize];
const FN_450_CALLEES: &[usize] = &[0usize, 180usize, 22usize, 173usize, 9usize, 180usize, 120usize, 10usize, 0usize, 183usize, 129usize, 127usize];
const FN_451_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_451_CALLEES: &[usize] = &[0usize, 60usize];
const FN_452_GLOBALS: &[usize] = &[2usize, 32usize, 27usize];
const FN_452_CALLEES: &[usize] = &[0usize, 183usize, 180usize, 72usize, 2usize, 62usize, 4usize];
const FN_453_GLOBALS: &[usize] = &[2usize];
const FN_453_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 110usize];
const FN_454_GLOBALS: &[usize] = &[2usize];
const FN_454_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 182usize];
const FN_455_GLOBALS: &[usize] = &[2usize];
const FN_455_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 120usize, 180usize];
const FN_456_GLOBALS: &[usize] = &[2usize];
const FN_456_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 26usize, 180usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 182usize];
const FN_457_GLOBALS: &[usize] = &[2usize];
const FN_457_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 22usize, 13usize, 26usize, 0usize, 1usize, 0usize, 102usize, 2usize, 0usize, 60usize, 0usize, 7usize];
const FN_458_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_458_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 180usize, 0usize, 175usize, 180usize, 120usize, 1usize, 26usize, 60usize, 0usize, 4usize, 72usize, 2usize, 3usize, 160usize, 21usize, 0usize, 1usize, 0usize, 159usize, 1usize, 11usize, 22usize, 13usize, 182usize];
const FN_459_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_459_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 22usize, 62usize, 13usize, 158usize, 180usize, 120usize];
const FN_460_GLOBALS: &[usize] = &[2usize];
const FN_460_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 180usize, 120usize, 22usize, 1usize, 11usize];
const FN_461_GLOBALS: &[usize] = &[2usize];
const FN_461_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 2usize, 0usize, 26usize, 1usize, 13usize, 4usize, 3usize, 182usize, 13usize];
const FN_462_GLOBALS: &[usize] = &[2usize];
const FN_462_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 13usize, 180usize, 120usize, 1usize, 13usize, 4usize, 3usize, 182usize];
const FN_463_GLOBALS: &[usize] = &[2usize];
const FN_463_CALLEES: &[usize] = &[0usize, 126usize, 175usize, 180usize, 0usize, 13usize, 8usize, 7usize];
const FN_464_GLOBALS: &[usize] = &[2usize];
const FN_464_CALLEES: &[usize] = &[0usize, 180usize, 26usize];
const FN_465_GLOBALS: &[usize] = &[2usize];
const FN_465_CALLEES: &[usize] = &[0usize, 180usize];
const FN_466_GLOBALS: &[usize] = &[2usize];
const FN_466_CALLEES: &[usize] = &[0usize, 180usize, 120usize, 1usize, 0usize, 60usize, 180usize];
const FN_467_GLOBALS: &[usize] = &[2usize];
const FN_467_CALLEES: &[usize] = &[0usize, 180usize, 26usize, 180usize, 120usize];
const FN_468_GLOBALS: &[usize] = &[2usize];
const FN_468_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 13usize, 180usize, 3usize, 112usize, 4usize, 68usize, 182usize];
const FN_469_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_469_CALLEES: &[usize] = &[0usize, 180usize, 112usize, 5usize, 22usize, 173usize, 9usize, 10usize, 0usize, 176usize];
const FN_470_GLOBALS: &[usize] = &[2usize];
const FN_470_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 180usize, 120usize, 0usize, 26usize, 13usize, 3usize, 13usize, 4usize, 182usize, 12usize, 1usize];
const FN_471_GLOBALS: &[usize] = &[2usize];
const FN_471_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 2usize, 26usize, 1usize, 180usize, 120usize, 13usize, 3usize, 4usize, 182usize, 27usize, 133usize, 162usize];
const FN_472_GLOBALS: &[usize] = &[2usize];
const FN_472_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 138usize, 139usize, 2usize, 180usize, 120usize, 1usize, 110usize, 0usize, 60usize, 0usize, 11usize, 175usize, 13usize, 8usize];
const FN_473_GLOBALS: &[usize] = &[2usize, 35usize, 32usize];
const FN_473_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 129usize, 127usize, 126usize, 149usize, 175usize, 125usize, 112usize, 147usize, 180usize, 120usize, 25usize, 5usize, 22usize, 173usize, 9usize, 10usize, 24usize, 0usize, 174usize, 176usize];
const FN_474_GLOBALS: &[usize] = &[2usize];
const FN_474_CALLEES: &[usize] = &[0usize, 180usize];
const FN_475_GLOBALS: &[usize] = &[2usize];
const FN_475_CALLEES: &[usize] = &[0usize, 180usize, 147usize, 27usize, 4usize, 5usize, 139usize, 5usize, 175usize, 11usize, 8usize, 2usize, 138usize];
const FN_476_GLOBALS: &[usize] = &[2usize];
const FN_476_CALLEES: &[usize] = &[0usize, 134usize, 2usize, 13usize, 180usize, 3usize, 102usize, 4usize, 182usize, 27usize, 0usize, 26usize, 161usize, 2usize, 138usize, 139usize, 2usize, 180usize, 120usize, 13usize];
const FN_477_GLOBALS: &[usize] = &[2usize];
const FN_477_CALLEES: &[usize] = &[0usize, 106usize, 178usize, 105usize];
const FN_478_GLOBALS: &[usize] = &[2usize];
const FN_478_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 180usize, 162usize];
const FN_479_GLOBALS: &[usize] = &[2usize];
const FN_479_CALLEES: &[usize] = &[0usize, 108usize, 177usize, 107usize, 180usize];
const FN_480_CALLEES: &[usize] = &[180usize];
const FN_502_CALLEES: &[usize] = &[180usize];
const FN_503_CALLEES: &[usize] = &[180usize];
const FN_506_CALLEES: &[usize] = &[180usize];
const FN_509_CALLEES: &[usize] = &[169usize];
const FN_511_CALLEES: &[usize] = &[180usize];
const FN_514_CALLEES: &[usize] = &[180usize];
const FN_523_CALLEES: &[usize] = &[180usize];
const FN_524_CALLEES: &[usize] = &[180usize];
const FN_527_CALLEES: &[usize] = &[180usize];
const FN_529_CALLEES: &[usize] = &[180usize];
const FN_530_CALLEES: &[usize] = &[180usize];
const FN_532_CALLEES: &[usize] = &[180usize];
const FN_533_CALLEES: &[usize] = &[180usize];
const FN_534_CALLEES: &[usize] = &[183usize];
const FN_536_CALLEES: &[usize] = &[182usize];
const FN_537_CALLEES: &[usize] = &[180usize];
const FN_539_CALLEES: &[usize] = &[180usize];
const FN_543_GLOBALS: &[usize] = &[2usize];
const FN_543_CALLEES: &[usize] = &[180usize, 13usize, 185usize, 3usize, 182usize];
const FN_544_CALLEES: &[usize] = &[180usize];
const FN_545_CALLEES: &[usize] = &[180usize];
const FN_548_CALLEES: &[usize] = &[180usize];
const FN_549_CALLEES: &[usize] = &[180usize];
const FN_551_CALLEES: &[usize] = &[180usize];
const FN_554_CALLEES: &[usize] = &[0usize, 180usize, 179usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b286afceb10e, step: None, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0cb8b035d4ee, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc153244ad17, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc153244ad17_step), globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a543ffb97c6b, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_9edb828502bf, step: None, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_4b66c553bc90, step: None, globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_b9474a5d852f, step: None, globals: FN_444_GLOBALS, callees: FN_444_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_e05a86bbf03f, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a7fa21c6b651, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_a7fa21c6b651_step), globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d83017e8c167, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bbbc25bb27ef, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_e33758686eb1, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_9349aa4c0ed1, step: None, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_7f2a29a35584, step: None, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_39784dba71e5, step: None, globals: FN_408_GLOBALS, callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_d5383ce4afb3, step: None, globals: FN_417_GLOBALS, callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c263bc7ef5af, step: None, globals: FN_441_GLOBALS, callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_f3cf2401be07, step: None, globals: FN_445_GLOBALS, callees: FN_445_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_441339273628, step: None, globals: FN_447_GLOBALS, callees: FN_447_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_22b7987a710f, step: None, globals: FN_469_GLOBALS, callees: FN_469_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_1695cb9053ec, step: None, globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b3cfd8976ec4, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_b3cfd8976ec4_step), globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_737a7159c669, step: None, globals: FN_463_GLOBALS, callees: FN_463_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_8790b17cbbe6, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_8790b17cbbe6_step), globals: FN_466_GLOBALS, callees: FN_466_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b819b47200f2, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d57155ace275, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3be9314f5aca, step: None, globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d89ab09bfa9c, step: None, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_23dc46f4c49c, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_38bc26024f7e, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ac8e1eb939c8, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e_step), globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e_step), globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_324c4adae8b9, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_324c4adae8b9_step), globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_fddc8cf60d63, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_fddc8cf60d63_step), globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc1283976fc1, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0518725c57b2, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_1ec92a617f96, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8ed32075c573, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_9c00ecef3d58, step: None, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_8fc481c972a1, step: None, globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_4930d1b6b671, step: None, globals: FN_397_GLOBALS, callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0e9906df573d, step: None, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_767728a05e18, step: None, globals: FN_410_GLOBALS, callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_90bb2b4df63e, step: None, globals: FN_414_GLOBALS, callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_2b12a4d55e90, step: None, globals: FN_428_GLOBALS, callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8c29445a9d88, step: None, globals: FN_443_GLOBALS, callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_da239eda6724, step: None, globals: FN_446_GLOBALS, callees: FN_446_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_bb76e36939f2, step: None, globals: FN_449_GLOBALS, callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8368e3db23f0, step: None, globals: FN_450_GLOBALS, callees: FN_450_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8089e4296f27, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_8089e4296f27_step), globals: FN_452_GLOBALS, callees: FN_452_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_07e03cb0215c, step: None, globals: FN_475_GLOBALS, callees: FN_475_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_ec47cee85095, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_ec47cee85095_step), globals: FN_458_GLOBALS, callees: FN_458_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_9222c59c9d86, step: None, globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_3d61c6619e82, step: Some(ctb_wasm_sub_85899_99792_12::ChunkFns::f_3d61c6619e82_step), globals: FN_457_GLOBALS, callees: FN_457_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_58b55a9eca4a, step: None, globals: FN_456_GLOBALS, callees: FN_456_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5f823776b2e8, step: None, globals: FN_465_GLOBALS, callees: FN_465_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_d26a3a6d58d6, step: None, globals: FN_470_GLOBALS, callees: FN_470_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_e99717972070, step: None, globals: FN_459_GLOBALS, callees: FN_459_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_6f4f29c38326, step: None, globals: FN_460_GLOBALS, callees: FN_460_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_d32d77aaaf2d, step: None, globals: FN_472_GLOBALS, callees: FN_472_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_c1c774485eff, step: None, globals: FN_471_GLOBALS, callees: FN_471_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8822639a86d5, step: None, globals: FN_461_GLOBALS, callees: FN_461_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_294f42e6d1f6, step: None, globals: FN_462_GLOBALS, callees: FN_462_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_13_GLOBALS, callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_14_GLOBALS, callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a623ce54693e, step: None, globals: FN_15_GLOBALS, callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_16_GLOBALS, callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee_step), globals: FN_17_GLOBALS, callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_18_GLOBALS, callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_879d5483db3a, step: None, globals: FN_19_GLOBALS, callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_658d8272fa95, step: None, globals: FN_20_GLOBALS, callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_01c2d7f9d7b2, step: None, globals: FN_22_GLOBALS, callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_50441a3ea1f3, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_50441a3ea1f3_step), globals: FN_23_GLOBALS, callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214_step), globals: FN_24_GLOBALS, callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e32213dd5acb, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49748d596f79, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7362f3f988fe, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_29_GLOBALS, callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5cd122db01d4, step: None, globals: FN_30_GLOBALS, callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_95a5585336de, step: None, globals: FN_31_GLOBALS, callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6348be1f524a, step: None, globals: FN_32_GLOBALS, callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5b0f332dec4e, step: None, globals: FN_34_GLOBALS, callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ee5e2a2deec5, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6392c815ba74, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6392c815ba74, step: None, globals: FN_37_GLOBALS, callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f_step), globals: FN_38_GLOBALS, callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f_step), globals: FN_39_GLOBALS, callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_27f11c69da99, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a00680d316fe, step: None, globals: FN_45_GLOBALS, callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c00825fc708e, step: None, globals: FN_46_GLOBALS, callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b7baf1d803e9, step: None, globals: FN_47_GLOBALS, callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_48_GLOBALS, callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_49_GLOBALS, callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_50_GLOBALS, callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_51_GLOBALS, callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_52_GLOBALS, callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_53_GLOBALS, callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_54_GLOBALS, callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_55_GLOBALS, callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_56_GLOBALS, callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7a0bb1700b63, step: None, globals: FN_76_GLOBALS, callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee_step), globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_79_GLOBALS, callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b45fc4e4813f, step: None, globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ec22f1389054, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_033b7dcab0ae, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_033b7dcab0ae_step), globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_31c22d459270, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3635f16485dc, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d5ae129c8f0, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ca9846909cec, step: None, globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5cd122db01d4, step: None, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_95a5585336de, step: None, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6348be1f524a, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4fcb11c87883, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fdacc8c8597b, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_110_GLOBALS, callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_075d812c527c, step: None, globals: FN_111_GLOBALS, callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_112_GLOBALS, callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_113_GLOBALS, callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_67af27440d48, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a5da11d16e5a, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_a5da11d16e5a_step), globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fd31424232ab, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f23483e9a19a, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c77d269a0534, step: None, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_12fe37f9b754, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63317674d302, step: None, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f1a9dd9742c, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e3d42f374098, step: None, globals: FN_145_GLOBALS, callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3bd03aaca2b7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_3bd03aaca2b7_step), globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_863c3b5cc01b, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_863c3b5cc01b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f0bc7227c55, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f0bc7227c55_step), globals: FN_148_GLOBALS, callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4bbcad764bb7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4bbcad764bb7_step), globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5370dcb69599, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_5370dcb69599_step), globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1b49964b581e, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3541d3f7f521, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b45a4dffbb10, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_17b3deb46881, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_358dc34d99d0, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f88786f70ec7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_f88786f70ec7_step), globals: FN_156_GLOBALS, callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_157_GLOBALS, callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b55aee4172f6, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_afc5de0ae2c0, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_afc5de0ae2c0_step), globals: FN_184_GLOBALS, callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_96919e74217b, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f93825ff42f2, step: None, globals: FN_205_GLOBALS, callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ae768b44b40e, step: None, globals: FN_206_GLOBALS, callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_adc79bf689eb, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ea4409626d6a, step: None, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c8e4616dfc06, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_789a9f36787d, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214_step), globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_eed5d39f6ecb, step: None, globals: FN_260_GLOBALS, callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ad234cae205c, step: None, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cd04fd23b282, step: None, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_be44db7a9a93, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_be44db7a9a93_step), globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_196f89d3dd73, step: None, globals: FN_273_GLOBALS, callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cd04fd23b282, step: None, globals: FN_274_GLOBALS, callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_723e0b27f8f5, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_e8d055c0121e, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8a93818b885e, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ccb275b3bb84, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_ccb275b3bb84_step), globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_6afc78f65731, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_42a0c42a576c, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_80c729177f83, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_20b4cdc19f6f, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_20b4cdc19f6f_step), globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_c83ded29681a, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_c83ded29681a_step), globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_8a9a7c3c9c87, step: None, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_20f3c4af4e31, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_20f3c4af4e31_step), globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3895981f60b1, step: None, globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_2cb90100e717, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_81dfa39734f2, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0e242a0a6101, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_c69b0f21e104, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_4c06250276f4, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a378c055f012, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_05e18cf757cb, step: None, globals: FN_371_GLOBALS, callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_43b52f547b0a, step: None, globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_c7ce7478b0d6, step: None, globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_91c64be17182, step: None, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_1227703a1efd, step: None, globals: FN_393_GLOBALS, callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_9221547ff8c1, step: None, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ab460377807f, step: Some(ctb_wasm_sub_85899_99792_9::ChunkFns::f_ab460377807f_step), globals: FN_396_GLOBALS, callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_a5e111494bf6, step: None, globals: FN_398_GLOBALS, callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_94ff7ac27c08, step: None, globals: FN_400_GLOBALS, callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0dbfad11de06, step: None, globals: FN_402_GLOBALS, callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_aeba3fd55110, step: None, globals: FN_403_GLOBALS, callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_33b16f4c237f, step: None, globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_7a87af57aff2, step: None, globals: FN_425_GLOBALS, callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_320de2048b75, step: None, globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_2e1bc0ea2fa2, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_2e1bc0ea2fa2_step), globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_42d02082c55d, step: None, globals: FN_431_GLOBALS, callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_1dfd2d447d8d, step: None, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_d018894c76ea, step: None, globals: FN_436_GLOBALS, callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_a8b7481f3a02, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_b582a55a6775, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_b582a55a6775_step), globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c27891288671, step: None, globals: FN_442_GLOBALS, callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_f1839448b75b, step: None, globals: FN_453_GLOBALS, callees: FN_453_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_e677dd599593, step: None, globals: FN_464_GLOBALS, callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ea8e9527d6f7, step: None, globals: FN_467_GLOBALS, callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_7eacdc5611e5, step: Some(ctb_wasm_sub_85899_99792_12::ChunkFns::f_7eacdc5611e5_step), globals: FN_473_GLOBALS, callees: FN_473_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_1cbc5dda1f23, step: Some(ctb_wasm_sub_85899_99792_12::ChunkFns::f_1cbc5dda1f23_step), globals: FN_476_GLOBALS, callees: FN_476_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_509_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_530_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_534_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_536_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_539_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_494cd64e3194, step: None, globals: FN_543_GLOBALS, callees: FN_543_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_adf501fd7ced, step: None, globals: FN_43_GLOBALS, callees: FN_43_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9ebdc246b26f, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_506_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_514_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_524_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_527_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_532_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3016506ff29e, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_04d06a20fb22, step: None, globals: FN_387_GLOBALS, callees: FN_387_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_36ec8dca3a2e, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_36ec8dca3a2e_step), globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c80f0c9f4aff, step: None, globals: FN_257_GLOBALS, callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cfebf1ec7ebd, step: None, globals: FN_258_GLOBALS, callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_5ac996ab1fa8, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_f56bbc17df1f, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_f12144a4acdb, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_102ee4f69e71, step: None, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_88f7c6a45398, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_531cb428cdfd, step: None, globals: FN_204_GLOBALS, callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9b294a19f372, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5ea1e25cd530, step: None, globals: FN_227_GLOBALS, callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_deb32ee3b05d, step: None, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a61d2127205a, step: None, globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_d0c080b7bdb2, step: None, globals: FN_382_GLOBALS, callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_72016b625000, step: None, globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5d042f3955db, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_dd326bd32986, step: None, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_1b5a4b3ee4dd, step: None, globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_302a560dd24e, step: None, globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_502_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_529_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_533_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8339532bc289, step: None, globals: FN_200_GLOBALS, callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_79710f45bed5, step: None, globals: FN_415_GLOBALS, callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7670c2866977, step: None, globals: FN_181_GLOBALS, callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_102946209b82, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_102946209b82_step), globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c8b50638867e, step: None, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0a19fc28bed2, step: None, globals: FN_195_GLOBALS, callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ecc15cf6dafc, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07dac6429a40, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_4681c8b92e26, step: None, globals: FN_199_GLOBALS, callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0c8f0acb46f8, step: None, globals: FN_203_GLOBALS, callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bd17cf8c1d6d, step: None, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_619aebf7594c, step: None, globals: FN_238_GLOBALS, callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_06e18e3ee2ac, step: None, globals: FN_239_GLOBALS, callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_6cd958f5a37a, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9f9d3cf839e3, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3518150c1b9e, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_536d38c99ef0, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_020eb786c566, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_3674b1816d48, step: None, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_700cc0ff6f1d, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_367c27ea6383, step: Some(ctb_wasm_sub_85899_99792_9::ChunkFns::f_367c27ea6383_step), globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ff22f5c8fd4d, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_be40be40de36, step: None, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_110cd55eaa7a, step: None, globals: FN_454_GLOBALS, callees: FN_454_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_ce2b16679f95, step: None, globals: FN_455_GLOBALS, callees: FN_455_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_511_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_544_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_545_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07978c2d51c1, step: None, globals: FN_192_GLOBALS, callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_50f50d9023b5, step: None, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5c1fc1d3a7c5, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ac53e25ffe97, step: None, globals: FN_381_GLOBALS, callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_549_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_65342b9df68a, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_4_GLOBALS, callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b3cea375d804, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f033f11b6e28, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63812f0c342e, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a092cf89e7f0, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a389100af5da, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9e345d67406c, step: None, globals: FN_12_GLOBALS, callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_33_GLOBALS, callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c28a8614cf4c, step: None, globals: FN_40_GLOBALS, callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_df7ae99ccb4e, step: None, globals: FN_41_GLOBALS, callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_57a59ae1d73c, step: None, globals: FN_42_GLOBALS, callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d5a37d12018f, step: None, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544_step), globals: FN_60_GLOBALS, callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_38165b4e9977, step: None, globals: FN_61_GLOBALS, callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab_step), globals: FN_63_GLOBALS, callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b3cea375d804, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_765986c3ab42, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1b7182ea67f6, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_dfa72274294b, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8719118dd87a, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f033f11b6e28, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63812f0c342e, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_73_GLOBALS, callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fa8f8ae09d49, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_fa8f8ae09d49_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_46cd4afef186, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_46cd4afef186_step), globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2f0187f188b1, step: None, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1d52d09412ed, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6a7120350e86, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bfebf3c39110, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7a999835efd8, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0f40370ab253, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2d37d0151a4b, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2d37d0151a4b_step), globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_64f6ae16f379, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_64f6ae16f379_step), globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8db473972ef2, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_8db473972ef2_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab_step), globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9f51cd0c4bd5, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f6747987ab99, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9eba63cf7ced, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9eba63cf7ced_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b56c6eb9e6b2, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_b56c6eb9e6b2_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e_step), globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c679114596bc, step: None, globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ed4d037da3c, step: None, globals: FN_144_GLOBALS, callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ed3f91e23729, step: None, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d5a37d12018f, step: None, globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3928a3ae449e, step: None, globals: FN_169_GLOBALS, callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9389bb02341d, step: None, globals: FN_170_GLOBALS, callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_171_GLOBALS, callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dee4d2c2a7f3, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_dee4d2c2a7f3_step), globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3eeee9cae650, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_37e9724b6bc6, step: None, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_af6e6b4be306, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_755fd49ff3f8, step: None, globals: FN_176_GLOBALS, callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_acffd3f931d9, step: None, globals: FN_179_GLOBALS, callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_04c09b9e4e8d, step: None, globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e0dbb4c25749, step: None, globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_30ccbe40b7ca, step: None, globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07f028410d83, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_1f267af7a814, step: None, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_53f314924573, step: None, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b7d80c9b5096, step: None, globals: FN_198_GLOBALS, callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e3398a772713, step: None, globals: FN_201_GLOBALS, callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_202_GLOBALS, callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e809547ae09e, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2023b3c2910a, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_08c8377fcf43, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8fa8a13185b5, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8926cbb3f89b, step: None, globals: FN_215_GLOBALS, callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b94e7b5712d6, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2e789e4b6941, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_be2793a0cf3d, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b628ba0d8a8a, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_b628ba0d8a8a_step), globals: FN_225_GLOBALS, callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f26a1a69752e, step: None, globals: FN_226_GLOBALS, callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9ff16aba9fb7, step: None, globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_05ca1b50312b, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_05ca1b50312b_step), globals: FN_229_GLOBALS, callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bfcb5566f397, step: None, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_110dbc0ca747, step: None, globals: FN_231_GLOBALS, callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_192b42f39b91, step: None, globals: FN_232_GLOBALS, callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3951301054cf, step: None, globals: FN_233_GLOBALS, callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_57cef4532dcc, step: None, globals: FN_234_GLOBALS, callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_1edc2f5fef64, step: None, globals: FN_235_GLOBALS, callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9d83e1a2f3b9, step: None, globals: FN_236_GLOBALS, callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f55db4d3b2ec, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_f55db4d3b2ec_step), globals: FN_237_GLOBALS, callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8ab902086435, step: None, globals: FN_240_GLOBALS, callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ed57a825b057, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_ed57a825b057_step), globals: FN_241_GLOBALS, callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bed4f4528c3a, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bed4f4528c3a_step), globals: FN_242_GLOBALS, callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_923b22a31195, step: None, globals: FN_243_GLOBALS, callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_244_GLOBALS, callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c6d7c5850211, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c6d7c5850211_step), globals: FN_245_GLOBALS, callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_a9f78c6a20d1, step: None, globals: FN_246_GLOBALS, callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_247_GLOBALS, callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_134bec651ac3, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_134bec651ac3_step), globals: FN_248_GLOBALS, callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_587b8ce74919, step: None, globals: FN_249_GLOBALS, callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_250_GLOBALS, callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_251_GLOBALS, callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2045b80cdba1, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1_step), globals: FN_254_GLOBALS, callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1_step), globals: FN_255_GLOBALS, callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_87ade5bad1e2, step: None, globals: FN_256_GLOBALS, callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b3696505904c, step: None, globals: FN_259_GLOBALS, callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e23bb380a6b7, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7a91a463d4c6, step: None, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c1d1f3f34f9d, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c1d1f3f34f9d_step), globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_96fd90c2bc60, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_96fd90c2bc60_step), globals: FN_275_GLOBALS, callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e1088f2ddcca, step: None, globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_6678894ce4fa, step: None, globals: FN_277_GLOBALS, callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_73eb0b7207e9, step: None, globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d6dccb767068, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_862adaffa1c9, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_92c7f4d59ec7, step: None, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cf73a91c8978, step: None, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0e5b68203f91, step: None, globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_653f8e493d5c, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_84700a2e8e7e, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_faebe3f3a54b, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_4858055100c5, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_71640988240d, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68_step), globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_624f4c68ca6c, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_624f4c68ca6c_step), globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d92de55d0306, step: None, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_fd08228614ed, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be_step), globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc04a807032e, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_3dc1ada42e50, step: None, globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d9c9f8270b7d, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_54ef300c235b, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_342697da796f, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_95c123c05a4e, step: None, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_13b7391674cd, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8fd9aa5e91eb, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_51b8db2f2f52, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3706e44a46e0, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_51880c28d0e7, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_facaaf664eb7, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ddf1989c87d3, step: None, globals: FN_340_GLOBALS, callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_09ed45fe95a6, step: None, globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b72fac9e6c53, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_7b7ae0943e02, step: None, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bf21c54646c8, step: None, globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a0eca323df9a, step: None, globals: FN_375_GLOBALS, callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_03084a5de02a, step: None, globals: FN_386_GLOBALS, callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_573be3cb8ece, step: None, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_465786355d6e, step: None, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_2ba8964dd740, step: None, globals: FN_392_GLOBALS, callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_23ef1daf59a8, step: None, globals: FN_399_GLOBALS, callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_7adad165e250, step: None, globals: FN_401_GLOBALS, callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_13ecf901dd51, step: None, globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_e3a9a504bbe9, step: None, globals: FN_412_GLOBALS, callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_8be9a98c2b1e, step: None, globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_db945305a864, step: None, globals: FN_418_GLOBALS, callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_672c77423a30, step: None, globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_43b2d76d2f87, step: None, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_495206023c8b, step: None, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ff5c78dfbcb4, step: None, globals: FN_430_GLOBALS, callees: FN_430_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_cc20ba712f06, step: None, globals: FN_432_GLOBALS, callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5e1fdf1672b9, step: None, globals: FN_433_GLOBALS, callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ea8c01f38f2c, step: None, globals: FN_434_GLOBALS, callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c3eda34473ba, step: None, globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_d59eb513b450, step: None, globals: FN_440_GLOBALS, callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_a90e88f74d5a, step: None, globals: FN_448_GLOBALS, callees: FN_448_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_74359a6f2c85, step: None, globals: FN_451_GLOBALS, callees: FN_451_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0655e35bb51a, step: None, globals: FN_468_GLOBALS, callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_4484e7643202, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_4484e7643202_step), globals: FN_477_GLOBALS, callees: FN_477_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_074b80a60f8b, step: None, globals: FN_478_GLOBALS, callees: FN_478_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0718394f7069, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_0718394f7069_step), globals: FN_479_GLOBALS, callees: FN_479_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_537_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_75730cc396b6, step: None, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ca43eec73f7b, step: None, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2d73c45aa1b0, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dada9c9b0c26, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f610a02547cc, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_0714c6d49273, step: None, globals: FN_409_GLOBALS, callees: FN_409_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_2_GLOBALS, callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b114806432b8, step: None, globals: FN_21_GLOBALS, callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_551_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_3_GLOBALS, callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f49caf54cdeb, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_89fe9b71c539, step: None, globals: FN_62_GLOBALS, callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d8fbbc8ebc77, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_beebc4230884, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_beebc4230884_step), globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c70e885f7826, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c70e885f7826_step), globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_480_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_503_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_523_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_548_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_a706929eb508, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ab4ad25cd8b8, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_bff5e93963b4, step: None, globals: FN_474_GLOBALS, callees: FN_474_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_554_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5c8b97ad7d53, step: None, globals: FN_1_GLOBALS, callees: FN_1_CALLEES },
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
    sig_p_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I64_I32_RET_I32,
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
    (1116720u128, [0x3b, 0x5c, 0xc1, 0xe5, 0xad, 0x88, 0x02, 0x1f, 0x94, 0x6a, 0x6f, 0xa5, 0x06, 0x30, 0xe4, 0xc0, 0x12, 0xfe, 0xff, 0x1f, 0x4e, 0x24, 0x3e, 0xde, 0xdd, 0xdc, 0x59, 0xfa, 0x9e, 0x20, 0x83, 0x4d]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590029530",
    accounting_version: 2u32,
    wasm_sha256: [0xa9, 0x57, 0x31, 0x25, 0x9f, 0xcd, 0x1e, 0x0e, 0xed, 0x23, 0x11, 0x56, 0x63, 0xbc, 0x09, 0xef, 0xf2, 0xf4, 0xc2, 0x9a, 0x47, 0xf9, 0xf9, 0x6b, 0x21, 0x0c, 0x5d, 0xf0, 0xe0, 0xce, 0x30, 0xc4],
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
    let g37: i32 = 0i32;
    let g38: i32 = 0i32;
    let g39: i32 = 0i32;
    let g40: i32 = 256i32;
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
    vm.heap_ptr = g40;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39];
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
            "__shadow_base" => self.vm.globals_i32.get(0usize).copied(),
            "__shadow_limit" => self.vm.globals_i32.get(1usize).copied(),
            "__shadow_sp" => self.vm.globals_i32.get(2usize).copied(),
            "__sl_inited" => self.vm.globals_i32.get(3usize).copied(),
            "__c_0" => self.vm.globals_i32.get(4usize).copied(),
            "__c_1" => self.vm.globals_i32.get(5usize).copied(),
            "__c_2" => self.vm.globals_i32.get(6usize).copied(),
            "__c_3" => self.vm.globals_i32.get(7usize).copied(),
            "__c_4" => self.vm.globals_i32.get(8usize).copied(),
            "__c_5" => self.vm.globals_i32.get(9usize).copied(),
            "__c_6" => self.vm.globals_i32.get(10usize).copied(),
            "__c_7" => self.vm.globals_i32.get(11usize).copied(),
            "__c_8" => self.vm.globals_i32.get(12usize).copied(),
            "__c_9" => self.vm.globals_i32.get(13usize).copied(),
            "__c_10" => self.vm.globals_i32.get(14usize).copied(),
            "__c_11" => self.vm.globals_i32.get(15usize).copied(),
            "__c_12" => self.vm.globals_i32.get(16usize).copied(),
            "__c_13" => self.vm.globals_i32.get(17usize).copied(),
            "__c_14" => self.vm.globals_i32.get(18usize).copied(),
            "__c_15" => self.vm.globals_i32.get(19usize).copied(),
            "__c_16" => self.vm.globals_i32.get(20usize).copied(),
            "__c_17" => self.vm.globals_i32.get(21usize).copied(),
            "__c_18" => self.vm.globals_i32.get(22usize).copied(),
            "__c_19" => self.vm.globals_i32.get(23usize).copied(),
            "__c_20" => self.vm.globals_i32.get(24usize).copied(),
            "__c_21" => self.vm.globals_i32.get(25usize).copied(),
            "__c_22" => self.vm.globals_i32.get(26usize).copied(),
            "__c_23" => self.vm.globals_i32.get(27usize).copied(),
            "__c_24" => self.vm.globals_i32.get(28usize).copied(),
            "__c_25" => self.vm.globals_i32.get(29usize).copied(),
            "__c_26" => self.vm.globals_i32.get(30usize).copied(),
            "__c_27" => self.vm.globals_i32.get(31usize).copied(),
            "__c_28" => self.vm.globals_i32.get(32usize).copied(),
            "__c_29" => self.vm.globals_i32.get(33usize).copied(),
            "__c_30" => self.vm.globals_i32.get(34usize).copied(),
            "__c_31" => self.vm.globals_i32.get(35usize).copied(),
            "__c_32" => self.vm.globals_i32.get(36usize).copied(),
            "__c_33" => self.vm.globals_i32.get(37usize).copied(),
            "__c_34" => self.vm.globals_i32.get(38usize).copied(),
            "__c_35" => self.vm.globals_i32.get(39usize).copied(),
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

const FN_0_GLOBALS: &[usize] = &[0usize, 2usize, 1usize];
const FN_0_CALLEES: &[usize] = &[180usize];
const FN_1_GLOBALS: &[usize] = &[3usize, 2usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize];
const FN_1_CALLEES: &[usize] = &[180usize];
const FN_2_GLOBALS: &[usize] = &[2usize];
const FN_2_CALLEES: &[usize] = &[0usize, 180usize];
const FN_3_GLOBALS: &[usize] = &[2usize];
const FN_3_CALLEES: &[usize] = &[0usize, 180usize];
const FN_4_GLOBALS: &[usize] = &[2usize];
const FN_4_CALLEES: &[usize] = &[0usize, 180usize];
const FN_5_GLOBALS: &[usize] = &[2usize];
const FN_5_CALLEES: &[usize] = &[0usize, 180usize];
const FN_6_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_6_CALLEES: &[usize] = &[0usize, 180usize];
const FN_7_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_7_CALLEES: &[usize] = &[0usize, 8usize, 180usize];
const FN_8_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_8_CALLEES: &[usize] = &[0usize, 9usize, 180usize];
const FN_9_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_9_CALLEES: &[usize] = &[0usize, 0usize, 180usize];
const FN_10_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_10_CALLEES: &[usize] = &[0usize, 10usize, 180usize];
const FN_11_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_11_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_12_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_12_CALLEES: &[usize] = &[0usize, 5usize, 180usize];
const FN_13_GLOBALS: &[usize] = &[2usize];
const FN_13_CALLEES: &[usize] = &[0usize, 163usize];
const FN_14_GLOBALS: &[usize] = &[2usize];
const FN_14_CALLEES: &[usize] = &[0usize, 163usize];
const FN_15_GLOBALS: &[usize] = &[2usize];
const FN_15_CALLEES: &[usize] = &[0usize];
const FN_16_GLOBALS: &[usize] = &[2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_GLOBALS: &[usize] = &[2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_GLOBALS: &[usize] = &[2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 2usize];
const FN_19_GLOBALS: &[usize] = &[2usize];
const FN_19_CALLEES: &[usize] = &[0usize, 180usize];
const FN_20_GLOBALS: &[usize] = &[2usize];
const FN_20_CALLEES: &[usize] = &[0usize, 180usize];
const FN_21_GLOBALS: &[usize] = &[2usize];
const FN_21_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 180usize];
const FN_22_GLOBALS: &[usize] = &[2usize];
const FN_22_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_23_GLOBALS: &[usize] = &[2usize];
const FN_23_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_24_GLOBALS: &[usize] = &[2usize];
const FN_24_CALLEES: &[usize] = &[0usize, 5usize];
const FN_25_GLOBALS: &[usize] = &[2usize];
const FN_25_CALLEES: &[usize] = &[0usize, 1usize];
const FN_26_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_26_CALLEES: &[usize] = &[0usize, 163usize];
const FN_27_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_27_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 180usize];
const FN_28_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_28_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 180usize];
const FN_29_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_29_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 180usize];
const FN_30_GLOBALS: &[usize] = &[2usize];
const FN_30_CALLEES: &[usize] = &[0usize, 180usize];
const FN_31_GLOBALS: &[usize] = &[2usize];
const FN_31_CALLEES: &[usize] = &[0usize, 180usize];
const FN_32_GLOBALS: &[usize] = &[2usize];
const FN_32_CALLEES: &[usize] = &[0usize, 180usize];
const FN_33_GLOBALS: &[usize] = &[2usize];
const FN_33_CALLEES: &[usize] = &[0usize, 180usize];
const FN_34_GLOBALS: &[usize] = &[2usize];
const FN_34_CALLEES: &[usize] = &[0usize, 1usize, 164usize, 0usize, 180usize];
const FN_35_GLOBALS: &[usize] = &[2usize];
const FN_35_CALLEES: &[usize] = &[0usize, 0usize, 164usize, 1usize, 180usize];
const FN_36_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_36_CALLEES: &[usize] = &[0usize, 180usize, 19usize];
const FN_37_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_37_CALLEES: &[usize] = &[0usize, 180usize, 20usize];
const FN_38_GLOBALS: &[usize] = &[2usize];
const FN_38_CALLEES: &[usize] = &[0usize, 19usize, 164usize, 20usize, 17usize];
const FN_39_GLOBALS: &[usize] = &[2usize];
const FN_39_CALLEES: &[usize] = &[0usize, 20usize, 164usize, 19usize, 17usize];
const FN_40_GLOBALS: &[usize] = &[2usize];
const FN_40_CALLEES: &[usize] = &[0usize, 165usize];
const FN_41_GLOBALS: &[usize] = &[2usize];
const FN_41_CALLEES: &[usize] = &[0usize, 165usize];
const FN_42_GLOBALS: &[usize] = &[2usize];
const FN_42_CALLEES: &[usize] = &[0usize, 165usize];
const FN_43_GLOBALS: &[usize] = &[2usize];
const FN_43_CALLEES: &[usize] = &[0usize, 0usize, 164usize];
const FN_44_GLOBALS: &[usize] = &[2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 1usize, 180usize, 164usize];
const FN_45_GLOBALS: &[usize] = &[2usize, 11usize, 5usize];
const FN_45_CALLEES: &[usize] = &[0usize, 163usize, 180usize, 2usize, 181usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 166usize];
const FN_46_GLOBALS: &[usize] = &[2usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 180usize];
const FN_47_GLOBALS: &[usize] = &[2usize];
const FN_47_CALLEES: &[usize] = &[0usize, 26usize, 180usize];
const FN_48_GLOBALS: &[usize] = &[2usize];
const FN_48_CALLEES: &[usize] = &[0usize, 13usize];
const FN_49_GLOBALS: &[usize] = &[2usize];
const FN_49_CALLEES: &[usize] = &[0usize, 14usize];
const FN_50_GLOBALS: &[usize] = &[2usize];
const FN_50_CALLEES: &[usize] = &[0usize, 15usize];
const FN_51_GLOBALS: &[usize] = &[2usize];
const FN_51_CALLEES: &[usize] = &[0usize, 27usize];
const FN_52_GLOBALS: &[usize] = &[2usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_GLOBALS: &[usize] = &[2usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_GLOBALS: &[usize] = &[2usize];
const FN_54_CALLEES: &[usize] = &[0usize, 28usize];
const FN_55_GLOBALS: &[usize] = &[2usize];
const FN_55_CALLEES: &[usize] = &[0usize, 21usize];
const FN_56_GLOBALS: &[usize] = &[2usize];
const FN_56_CALLEES: &[usize] = &[0usize, 22usize];
const FN_57_GLOBALS: &[usize] = &[2usize];
const FN_57_CALLEES: &[usize] = &[0usize];
const FN_58_GLOBALS: &[usize] = &[2usize];
const FN_58_CALLEES: &[usize] = &[0usize, 180usize];
const FN_59_GLOBALS: &[usize] = &[2usize];
const FN_59_CALLEES: &[usize] = &[0usize, 180usize];
const FN_60_GLOBALS: &[usize] = &[2usize];
const FN_60_CALLEES: &[usize] = &[0usize, 0usize];
const FN_61_GLOBALS: &[usize] = &[2usize];
const FN_61_CALLEES: &[usize] = &[0usize];
const FN_62_GLOBALS: &[usize] = &[2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 180usize];
const FN_63_GLOBALS: &[usize] = &[2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 2usize];
const FN_64_GLOBALS: &[usize] = &[2usize];
const FN_64_CALLEES: &[usize] = &[0usize, 180usize];
const FN_65_GLOBALS: &[usize] = &[2usize];
const FN_65_CALLEES: &[usize] = &[0usize, 180usize];
const FN_66_GLOBALS: &[usize] = &[2usize];
const FN_66_CALLEES: &[usize] = &[0usize, 180usize];
const FN_67_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_67_CALLEES: &[usize] = &[0usize, 13usize, 180usize];
const FN_68_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 15usize, 180usize, 14usize];
const FN_69_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_69_CALLEES: &[usize] = &[0usize, 180usize];
const FN_70_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_70_CALLEES: &[usize] = &[0usize, 21usize, 180usize, 11usize];
const FN_71_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_71_CALLEES: &[usize] = &[0usize, 180usize];
const FN_72_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_72_CALLEES: &[usize] = &[0usize, 8usize, 180usize];
const FN_73_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_73_CALLEES: &[usize] = &[0usize, 9usize, 180usize];
const FN_74_GLOBALS: &[usize] = &[2usize];
const FN_74_CALLEES: &[usize] = &[0usize, 167usize];
const FN_75_GLOBALS: &[usize] = &[2usize];
const FN_75_CALLEES: &[usize] = &[0usize, 167usize];
const FN_76_GLOBALS: &[usize] = &[2usize];
const FN_76_CALLEES: &[usize] = &[0usize];
const FN_77_GLOBALS: &[usize] = &[2usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_GLOBALS: &[usize] = &[2usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_GLOBALS: &[usize] = &[2usize];
const FN_79_CALLEES: &[usize] = &[0usize, 40usize];
const FN_80_GLOBALS: &[usize] = &[2usize];
const FN_80_CALLEES: &[usize] = &[0usize, 14usize, 6usize, 13usize];
const FN_81_GLOBALS: &[usize] = &[2usize];
const FN_81_CALLEES: &[usize] = &[0usize, 14usize, 7usize, 13usize];
const FN_82_GLOBALS: &[usize] = &[2usize];
const FN_82_CALLEES: &[usize] = &[0usize, 14usize, 8usize, 13usize];
const FN_83_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_83_CALLEES: &[usize] = &[0usize, 45usize];
const FN_84_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_84_CALLEES: &[usize] = &[0usize, 15usize, 14usize, 7usize];
const FN_85_GLOBALS: &[usize] = &[2usize, 21usize, 18usize, 4usize];
const FN_85_CALLEES: &[usize] = &[0usize, 167usize, 180usize, 26usize];
const FN_86_GLOBALS: &[usize] = &[2usize];
const FN_86_CALLEES: &[usize] = &[0usize, 44usize];
const FN_87_GLOBALS: &[usize] = &[2usize];
const FN_87_CALLEES: &[usize] = &[0usize, 45usize];
const FN_88_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_88_CALLEES: &[usize] = &[0usize, 167usize, 27usize, 11usize, 8usize, 15usize, 0usize, 3usize];
const FN_89_GLOBALS: &[usize] = &[2usize, 18usize, 21usize, 20usize];
const FN_89_CALLEES: &[usize] = &[0usize, 167usize];
const FN_90_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_90_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 180usize];
const FN_91_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_91_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 180usize];
const FN_92_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_92_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 180usize];
const FN_93_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize, 4usize];
const FN_93_CALLEES: &[usize] = &[0usize, 167usize, 180usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_94_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize];
const FN_94_CALLEES: &[usize] = &[0usize, 167usize, 180usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_95_GLOBALS: &[usize] = &[2usize];
const FN_95_CALLEES: &[usize] = &[0usize, 55usize, 15usize, 180usize, 44usize, 45usize];
const FN_96_GLOBALS: &[usize] = &[2usize];
const FN_96_CALLEES: &[usize] = &[0usize, 180usize];
const FN_97_GLOBALS: &[usize] = &[2usize];
const FN_97_CALLEES: &[usize] = &[0usize, 180usize];
const FN_98_GLOBALS: &[usize] = &[2usize];
const FN_98_CALLEES: &[usize] = &[0usize, 180usize];
const FN_99_GLOBALS: &[usize] = &[2usize];
const FN_99_CALLEES: &[usize] = &[0usize, 180usize];
const FN_100_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_100_CALLEES: &[usize] = &[0usize, 180usize, 14usize, 19usize, 13usize];
const FN_101_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_101_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 164usize, 1usize, 2usize];
const FN_102_GLOBALS: &[usize] = &[2usize];
const FN_102_CALLEES: &[usize] = &[0usize, 14usize, 10usize];
const FN_103_GLOBALS: &[usize] = &[2usize];
const FN_103_CALLEES: &[usize] = &[0usize, 14usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[2usize];
const FN_104_CALLEES: &[usize] = &[0usize, 14usize, 12usize];
const FN_105_GLOBALS: &[usize] = &[2usize, 21usize];
const FN_105_CALLEES: &[usize] = &[0usize, 167usize];
const FN_106_GLOBALS: &[usize] = &[2usize];
const FN_106_CALLEES: &[usize] = &[0usize, 28usize];
const FN_107_GLOBALS: &[usize] = &[2usize];
const FN_107_CALLEES: &[usize] = &[0usize, 51usize];
const FN_108_GLOBALS: &[usize] = &[2usize];
const FN_108_CALLEES: &[usize] = &[0usize, 52usize];
const FN_109_GLOBALS: &[usize] = &[2usize];
const FN_109_CALLEES: &[usize] = &[0usize, 53usize];
const FN_110_GLOBALS: &[usize] = &[2usize];
const FN_110_CALLEES: &[usize] = &[0usize, 54usize];
const FN_111_GLOBALS: &[usize] = &[2usize];
const FN_111_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_112_GLOBALS: &[usize] = &[2usize];
const FN_112_CALLEES: &[usize] = &[0usize, 55usize];
const FN_113_GLOBALS: &[usize] = &[2usize];
const FN_113_CALLEES: &[usize] = &[0usize, 56usize];
const FN_114_GLOBALS: &[usize] = &[2usize];
const FN_114_CALLEES: &[usize] = &[0usize, 60usize];
const FN_115_GLOBALS: &[usize] = &[2usize];
const FN_115_CALLEES: &[usize] = &[0usize, 61usize];
const FN_116_GLOBALS: &[usize] = &[2usize];
const FN_116_CALLEES: &[usize] = &[0usize, 2usize, 23usize, 11usize];
const FN_117_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_117_CALLEES: &[usize] = &[0usize, 35usize, 180usize];
const FN_118_GLOBALS: &[usize] = &[2usize];
const FN_118_CALLEES: &[usize] = &[0usize];
const FN_119_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_119_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 180usize];
const FN_120_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_120_CALLEES: &[usize] = &[0usize, 180usize];
const FN_121_GLOBALS: &[usize] = &[2usize];
const FN_121_CALLEES: &[usize] = &[0usize, 37usize];
const FN_122_GLOBALS: &[usize] = &[2usize];
const FN_122_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 180usize, 71usize];
const FN_123_GLOBALS: &[usize] = &[2usize];
const FN_123_CALLEES: &[usize] = &[0usize, 27usize, 39usize, 15usize, 71usize];
const FN_124_GLOBALS: &[usize] = &[2usize];
const FN_124_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_125_GLOBALS: &[usize] = &[2usize];
const FN_125_CALLEES: &[usize] = &[0usize, 5usize];
const FN_126_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_126_CALLEES: &[usize] = &[0usize, 180usize, 23usize, 1usize, 0usize];
const FN_127_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_127_CALLEES: &[usize] = &[0usize, 180usize, 42usize];
const FN_128_GLOBALS: &[usize] = &[2usize, 18usize, 4usize, 21usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 180usize, 0usize, 163usize, 19usize, 28usize];
const FN_129_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_129_CALLEES: &[usize] = &[0usize, 43usize, 180usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_130_CALLEES: &[usize] = &[0usize, 43usize, 180usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 180usize, 5usize];
const FN_132_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_132_CALLEES: &[usize] = &[0usize, 44usize, 180usize, 21usize];
const FN_133_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_133_CALLEES: &[usize] = &[0usize, 44usize, 180usize, 22usize];
const FN_134_GLOBALS: &[usize] = &[2usize];
const FN_134_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 24usize, 1usize, 8usize, 0usize, 0usize, 1usize, 182usize, 71usize];
const FN_135_GLOBALS: &[usize] = &[2usize];
const FN_135_CALLEES: &[usize] = &[0usize, 2usize, 23usize];
const FN_136_GLOBALS: &[usize] = &[2usize];
const FN_136_CALLEES: &[usize] = &[0usize, 73usize, 183usize];
const FN_137_GLOBALS: &[usize] = &[2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 168usize];
const FN_138_GLOBALS: &[usize] = &[2usize];
const FN_138_CALLEES: &[usize] = &[0usize, 168usize];
const FN_139_GLOBALS: &[usize] = &[2usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_GLOBALS: &[usize] = &[2usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_GLOBALS: &[usize] = &[2usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[2usize];
const FN_142_CALLEES: &[usize] = &[0usize, 74usize];
const FN_143_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_143_CALLEES: &[usize] = &[0usize, 36usize, 180usize];
const FN_144_GLOBALS: &[usize] = &[2usize];
const FN_144_CALLEES: &[usize] = &[0usize, 180usize];
const FN_145_GLOBALS: &[usize] = &[2usize];
const FN_145_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 8usize, 1usize, 0usize, 182usize];
const FN_146_GLOBALS: &[usize] = &[2usize];
const FN_146_CALLEES: &[usize] = &[0usize, 12usize, 23usize, 1usize, 2usize, 8usize, 1usize, 182usize, 35usize];
const FN_147_GLOBALS: &[usize] = &[2usize];
const FN_147_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 25usize, 23usize, 24usize, 0usize, 8usize, 0usize, 0usize, 182usize, 35usize];
const FN_148_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_148_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_149_GLOBALS: &[usize] = &[2usize];
const FN_149_CALLEES: &[usize] = &[0usize, 50usize, 84usize];
const FN_150_GLOBALS: &[usize] = &[2usize];
const FN_150_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_151_GLOBALS: &[usize] = &[2usize];
const FN_151_CALLEES: &[usize] = &[0usize, 24usize, 2usize, 23usize];
const FN_152_GLOBALS: &[usize] = &[2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 23usize, 25usize, 2usize, 1usize, 8usize, 0usize, 182usize, 35usize, 1usize, 164usize, 0usize, 0usize, 170usize, 24usize, 171usize, 87usize];
const FN_153_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_153_CALLEES: &[usize] = &[0usize, 36usize, 180usize, 88usize, 71usize];
const FN_154_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_154_CALLEES: &[usize] = &[0usize, 36usize, 180usize, 88usize, 71usize];
const FN_155_GLOBALS: &[usize] = &[2usize];
const FN_155_CALLEES: &[usize] = &[0usize, 90usize, 51usize, 84usize, 180usize];
const FN_156_GLOBALS: &[usize] = &[2usize];
const FN_156_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_157_GLOBALS: &[usize] = &[2usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_GLOBALS: &[usize] = &[2usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_GLOBALS: &[usize] = &[2usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_GLOBALS: &[usize] = &[2usize];
const FN_160_CALLEES: &[usize] = &[0usize];
const FN_161_GLOBALS: &[usize] = &[2usize];
const FN_161_CALLEES: &[usize] = &[0usize, 36usize];
const FN_162_GLOBALS: &[usize] = &[2usize];
const FN_162_CALLEES: &[usize] = &[0usize, 89usize];
const FN_163_GLOBALS: &[usize] = &[2usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_GLOBALS: &[usize] = &[2usize];
const FN_164_CALLEES: &[usize] = &[0usize, 90usize];
const FN_165_GLOBALS: &[usize] = &[2usize];
const FN_165_CALLEES: &[usize] = &[0usize, 91usize];
const FN_166_GLOBALS: &[usize] = &[2usize];
const FN_166_CALLEES: &[usize] = &[0usize, 180usize];
const FN_167_GLOBALS: &[usize] = &[2usize];
const FN_167_CALLEES: &[usize] = &[0usize, 180usize];
const FN_168_GLOBALS: &[usize] = &[2usize];
const FN_168_CALLEES: &[usize] = &[0usize, 0usize];
const FN_169_GLOBALS: &[usize] = &[2usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_170_GLOBALS: &[usize] = &[2usize];
const FN_170_CALLEES: &[usize] = &[0usize, 1usize, 180usize];
const FN_171_GLOBALS: &[usize] = &[2usize];
const FN_171_CALLEES: &[usize] = &[0usize, 180usize];
const FN_172_GLOBALS: &[usize] = &[2usize];
const FN_172_CALLEES: &[usize] = &[0usize, 55usize];
const FN_173_GLOBALS: &[usize] = &[2usize];
const FN_173_CALLEES: &[usize] = &[0usize];
const FN_174_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_174_CALLEES: &[usize] = &[0usize, 59usize, 2usize, 8usize];
const FN_175_GLOBALS: &[usize] = &[2usize];
const FN_175_CALLEES: &[usize] = &[0usize];
const FN_176_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_176_CALLEES: &[usize] = &[0usize, 61usize, 2usize, 8usize];
const FN_177_GLOBALS: &[usize] = &[2usize];
const FN_177_CALLEES: &[usize] = &[0usize, 54usize, 10usize, 164usize, 165usize, 1usize];
const FN_178_GLOBALS: &[usize] = &[2usize];
const FN_178_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 172usize, 0usize, 164usize, 165usize, 54usize, 10usize, 20usize, 184usize, 173usize];
const FN_179_GLOBALS: &[usize] = &[2usize];
const FN_179_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 182usize];
const FN_180_GLOBALS: &[usize] = &[2usize];
const FN_180_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 182usize];
const FN_181_GLOBALS: &[usize] = &[2usize];
const FN_181_CALLEES: &[usize] = &[0usize, 3usize, 180usize, 26usize, 174usize, 1usize, 175usize, 176usize, 177usize, 0usize, 19usize, 17usize, 172usize, 165usize, 2usize, 53usize, 1usize];
const FN_182_GLOBALS: &[usize] = &[2usize];
const FN_182_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 174usize, 180usize, 3usize, 178usize, 179usize, 176usize, 1usize, 0usize, 182usize];
const FN_183_GLOBALS: &[usize] = &[2usize];
const FN_183_CALLEES: &[usize] = &[0usize, 60usize, 55usize, 180usize];
const FN_184_GLOBALS: &[usize] = &[2usize];
const FN_184_CALLEES: &[usize] = &[0usize, 66usize, 55usize, 180usize];
const FN_185_GLOBALS: &[usize] = &[2usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 55usize, 3usize, 26usize, 57usize, 60usize, 61usize, 182usize];
const FN_186_GLOBALS: &[usize] = &[2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 55usize, 3usize, 60usize, 182usize];
const FN_187_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_187_CALLEES: &[usize] = &[0usize, 163usize, 55usize, 56usize, 180usize, 13usize, 3usize, 12usize, 8usize, 165usize, 1usize, 20usize, 2usize, 24usize, 182usize];
const FN_188_GLOBALS: &[usize] = &[2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_GLOBALS: &[usize] = &[2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_190_GLOBALS: &[usize] = &[2usize];
const FN_190_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 55usize, 3usize, 6usize, 4usize, 26usize, 177usize, 165usize, 173usize, 2usize, 182usize];
const FN_191_GLOBALS: &[usize] = &[2usize];
const FN_191_CALLEES: &[usize] = &[0usize, 60usize];
const FN_192_GLOBALS: &[usize] = &[2usize];
const FN_192_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize];
const FN_193_GLOBALS: &[usize] = &[2usize];
const FN_193_CALLEES: &[usize] = &[0usize, 27usize, 69usize, 0usize];
const FN_194_GLOBALS: &[usize] = &[2usize];
const FN_194_CALLEES: &[usize] = &[0usize, 3usize, 180usize, 27usize, 60usize, 1usize];
const FN_195_GLOBALS: &[usize] = &[2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 180usize, 7usize, 1usize, 182usize, 9usize, 2usize];
const FN_196_GLOBALS: &[usize] = &[2usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 180usize, 27usize, 60usize, 13usize, 182usize, 3usize];
const FN_197_GLOBALS: &[usize] = &[2usize];
const FN_197_CALLEES: &[usize] = &[0usize, 1usize, 180usize, 27usize, 60usize, 61usize, 62usize, 7usize, 182usize, 164usize, 184usize, 2usize];
const FN_198_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_198_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 180usize, 19usize, 0usize, 17usize];
const FN_199_GLOBALS: &[usize] = &[2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 180usize, 1usize, 5usize, 70usize, 7usize, 182usize, 164usize, 184usize, 173usize, 177usize, 2usize];
const FN_200_GLOBALS: &[usize] = &[2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 26usize, 174usize, 175usize, 176usize, 177usize];
const FN_201_GLOBALS: &[usize] = &[2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 180usize, 12usize, 180usize, 181usize, 7usize, 26usize, 5usize, 0usize, 182usize];
const FN_202_GLOBALS: &[usize] = &[2usize];
const FN_202_CALLEES: &[usize] = &[0usize, 54usize];
const FN_203_GLOBALS: &[usize] = &[2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 3usize];
const FN_204_GLOBALS: &[usize] = &[2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 13usize, 180usize];
const FN_205_GLOBALS: &[usize] = &[2usize];
const FN_205_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 27usize, 3usize, 1usize, 182usize, 2usize, 13usize, 182usize];
const FN_206_GLOBALS: &[usize] = &[2usize];
const FN_206_CALLEES: &[usize] = &[0usize, 180usize, 2usize, 0usize, 1usize, 13usize, 4usize, 27usize, 182usize];
const FN_207_GLOBALS: &[usize] = &[2usize];
const FN_207_CALLEES: &[usize] = &[0usize, 53usize];
const FN_208_GLOBALS: &[usize] = &[2usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_GLOBALS: &[usize] = &[2usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_GLOBALS: &[usize] = &[2usize];
const FN_210_CALLEES: &[usize] = &[0usize];
const FN_211_GLOBALS: &[usize] = &[2usize];
const FN_211_CALLEES: &[usize] = &[0usize];
const FN_212_GLOBALS: &[usize] = &[2usize];
const FN_212_CALLEES: &[usize] = &[0usize];
const FN_213_GLOBALS: &[usize] = &[2usize];
const FN_213_CALLEES: &[usize] = &[0usize];
const FN_214_GLOBALS: &[usize] = &[2usize];
const FN_214_CALLEES: &[usize] = &[0usize, 178usize, 179usize, 175usize];
const FN_215_GLOBALS: &[usize] = &[2usize];
const FN_215_CALLEES: &[usize] = &[0usize, 60usize];
const FN_216_GLOBALS: &[usize] = &[2usize];
const FN_216_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 1usize, 27usize, 60usize];
const FN_217_GLOBALS: &[usize] = &[2usize];
const FN_217_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize, 1usize, 8usize];
const FN_218_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 180usize, 3usize, 2usize, 13usize, 4usize, 182usize];
const FN_219_GLOBALS: &[usize] = &[2usize];
const FN_219_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 3usize, 55usize, 2usize, 13usize, 4usize, 182usize];
const FN_220_GLOBALS: &[usize] = &[2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 13usize, 3usize, 8usize, 180usize, 182usize];
const FN_221_GLOBALS: &[usize] = &[2usize];
const FN_221_CALLEES: &[usize] = &[0usize, 27usize, 1usize, 13usize, 4usize, 182usize];
const FN_222_GLOBALS: &[usize] = &[2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 81usize, 13usize, 2usize, 1usize, 3usize, 182usize, 1usize, 13usize, 184usize, 180usize];
const FN_223_GLOBALS: &[usize] = &[2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 104usize];
const FN_224_GLOBALS: &[usize] = &[2usize];
const FN_224_CALLEES: &[usize] = &[0usize];
const FN_225_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_225_CALLEES: &[usize] = &[0usize, 64usize, 185usize, 65usize, 180usize, 79usize];
const FN_226_GLOBALS: &[usize] = &[2usize];
const FN_226_CALLEES: &[usize] = &[0usize, 185usize];
const FN_227_GLOBALS: &[usize] = &[2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 27usize, 60usize, 1usize, 78usize, 0usize, 0usize, 2usize];
const FN_228_GLOBALS: &[usize] = &[2usize];
const FN_228_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 3usize, 4usize, 7usize];
const FN_229_GLOBALS: &[usize] = &[2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 3usize];
const FN_230_GLOBALS: &[usize] = &[2usize];
const FN_230_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_231_GLOBALS: &[usize] = &[2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_232_GLOBALS: &[usize] = &[2usize];
const FN_232_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_233_GLOBALS: &[usize] = &[2usize];
const FN_233_CALLEES: &[usize] = &[0usize, 85usize, 180usize];
const FN_234_GLOBALS: &[usize] = &[2usize];
const FN_234_CALLEES: &[usize] = &[0usize, 43usize, 73usize, 180usize];
const FN_235_GLOBALS: &[usize] = &[2usize];
const FN_235_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 73usize];
const FN_236_GLOBALS: &[usize] = &[2usize];
const FN_236_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 13usize, 73usize];
const FN_237_GLOBALS: &[usize] = &[2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 6usize, 73usize];
const FN_238_GLOBALS: &[usize] = &[2usize];
const FN_238_CALLEES: &[usize] = &[0usize, 180usize, 7usize, 72usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_239_GLOBALS: &[usize] = &[2usize];
const FN_239_CALLEES: &[usize] = &[0usize, 180usize, 7usize, 72usize, 5usize, 3usize, 7usize, 4usize, 0usize, 8usize];
const FN_240_GLOBALS: &[usize] = &[2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 180usize, 3usize, 182usize];
const FN_241_GLOBALS: &[usize] = &[2usize];
const FN_241_CALLEES: &[usize] = &[0usize, 180usize, 163usize, 73usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 182usize, 95usize];
const FN_242_GLOBALS: &[usize] = &[2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 13usize, 1usize, 3usize, 182usize, 95usize];
const FN_243_GLOBALS: &[usize] = &[2usize];
const FN_243_CALLEES: &[usize] = &[0usize, 7usize, 180usize, 72usize, 163usize, 9usize, 4usize, 4usize];
const FN_244_GLOBALS: &[usize] = &[2usize];
const FN_244_CALLEES: &[usize] = &[0usize, 82usize, 98usize];
const FN_245_GLOBALS: &[usize] = &[2usize];
const FN_245_CALLEES: &[usize] = &[0usize, 180usize, 1usize, 96usize, 185usize, 80usize];
const FN_246_GLOBALS: &[usize] = &[2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 180usize, 72usize, 163usize, 9usize, 4usize, 13usize, 73usize, 10usize, 1usize];
const FN_247_GLOBALS: &[usize] = &[2usize];
const FN_247_CALLEES: &[usize] = &[0usize, 82usize, 101usize];
const FN_248_GLOBALS: &[usize] = &[2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 85usize, 180usize, 97usize, 185usize, 1usize, 96usize, 80usize];
const FN_249_GLOBALS: &[usize] = &[2usize];
const FN_249_CALLEES: &[usize] = &[0usize, 180usize];
const FN_250_GLOBALS: &[usize] = &[2usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_GLOBALS: &[usize] = &[2usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_GLOBALS: &[usize] = &[2usize];
const FN_252_CALLEES: &[usize] = &[0usize, 64usize];
const FN_253_GLOBALS: &[usize] = &[2usize];
const FN_253_CALLEES: &[usize] = &[0usize, 65usize, 180usize];
const FN_254_GLOBALS: &[usize] = &[2usize];
const FN_254_CALLEES: &[usize] = &[0usize, 180usize, 109usize];
const FN_255_GLOBALS: &[usize] = &[2usize];
const FN_255_CALLEES: &[usize] = &[0usize, 180usize, 104usize];
const FN_256_GLOBALS: &[usize] = &[2usize];
const FN_256_CALLEES: &[usize] = &[0usize, 180usize, 7usize, 5usize, 27usize, 1usize, 182usize];
const FN_257_GLOBALS: &[usize] = &[2usize];
const FN_257_CALLEES: &[usize] = &[0usize, 27usize, 180usize];
const FN_258_GLOBALS: &[usize] = &[2usize];
const FN_258_CALLEES: &[usize] = &[0usize, 26usize, 180usize];
const FN_259_GLOBALS: &[usize] = &[2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 13usize, 92usize, 3usize, 182usize];
const FN_260_GLOBALS: &[usize] = &[2usize];
const FN_260_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_261_GLOBALS: &[usize] = &[2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 176usize];
const FN_262_GLOBALS: &[usize] = &[2usize];
const FN_262_CALLEES: &[usize] = &[0usize, 163usize];
const FN_263_GLOBALS: &[usize] = &[2usize];
const FN_263_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 182usize];
const FN_264_GLOBALS: &[usize] = &[2usize];
const FN_264_CALLEES: &[usize] = &[0usize, 183usize];
const FN_265_GLOBALS: &[usize] = &[2usize];
const FN_265_CALLEES: &[usize] = &[0usize, 111usize];
const FN_266_GLOBALS: &[usize] = &[2usize, 29usize, 30usize];
const FN_266_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_267_GLOBALS: &[usize] = &[2usize];
const FN_267_CALLEES: &[usize] = &[0usize, 180usize, 163usize, 7usize, 4usize, 28usize, 5usize, 2usize, 27usize, 182usize, 1usize];
const FN_268_GLOBALS: &[usize] = &[2usize];
const FN_268_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 5usize, 7usize, 2usize, 114usize, 5usize, 182usize, 7usize];
const FN_269_GLOBALS: &[usize] = &[2usize];
const FN_269_CALLEES: &[usize] = &[0usize, 72usize, 0usize];
const FN_270_GLOBALS: &[usize] = &[2usize];
const FN_270_CALLEES: &[usize] = &[0usize, 0usize];
const FN_271_GLOBALS: &[usize] = &[2usize];
const FN_271_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 182usize];
const FN_272_GLOBALS: &[usize] = &[2usize];
const FN_272_CALLEES: &[usize] = &[0usize, 4usize, 27usize, 180usize, 112usize];
const FN_273_GLOBALS: &[usize] = &[2usize];
const FN_273_CALLEES: &[usize] = &[0usize, 4usize, 27usize, 180usize, 112usize, 13usize, 4usize, 3usize, 182usize, 1usize];
const FN_274_GLOBALS: &[usize] = &[2usize];
const FN_274_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 4usize, 3usize, 182usize];
const FN_275_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_275_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 113usize];
const FN_276_GLOBALS: &[usize] = &[2usize, 29usize, 30usize];
const FN_276_CALLEES: &[usize] = &[0usize, 72usize, 5usize, 3usize];
const FN_277_GLOBALS: &[usize] = &[2usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 178usize, 179usize, 175usize];
const FN_278_GLOBALS: &[usize] = &[2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 180usize, 4usize, 5usize, 2usize, 182usize];
const FN_279_GLOBALS: &[usize] = &[2usize];
const FN_279_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 180usize, 3usize, 183usize, 182usize];
const FN_280_GLOBALS: &[usize] = &[2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 180usize, 120usize];
const FN_281_GLOBALS: &[usize] = &[2usize];
const FN_281_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_282_GLOBALS: &[usize] = &[2usize];
const FN_282_CALLEES: &[usize] = &[0usize, 60usize];
const FN_283_GLOBALS: &[usize] = &[2usize];
const FN_283_CALLEES: &[usize] = &[0usize, 60usize];
const FN_284_GLOBALS: &[usize] = &[2usize];
const FN_284_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_285_GLOBALS: &[usize] = &[2usize];
const FN_285_CALLEES: &[usize] = &[0usize, 2usize, 13usize, 180usize];
const FN_286_GLOBALS: &[usize] = &[2usize];
const FN_286_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 180usize, 4usize, 5usize, 2usize, 182usize, 1usize, 175usize, 12usize, 111usize, 107usize];
const FN_287_GLOBALS: &[usize] = &[2usize];
const FN_287_CALLEES: &[usize] = &[0usize, 180usize, 180usize, 120usize, 0usize, 183usize, 4usize, 13usize, 3usize, 182usize];
const FN_288_GLOBALS: &[usize] = &[2usize];
const FN_288_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_289_GLOBALS: &[usize] = &[2usize, 27usize, 32usize];
const FN_289_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 5usize];
const FN_290_GLOBALS: &[usize] = &[2usize];
const FN_290_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_291_GLOBALS: &[usize] = &[2usize];
const FN_291_CALLEES: &[usize] = &[0usize, 4usize, 74usize];
const FN_292_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_292_CALLEES: &[usize] = &[0usize, 60usize, 77usize];
const FN_293_GLOBALS: &[usize] = &[2usize];
const FN_293_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 180usize, 120usize, 72usize, 113usize];
const FN_294_GLOBALS: &[usize] = &[2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 129usize];
const FN_295_GLOBALS: &[usize] = &[2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize];
const FN_296_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_296_CALLEES: &[usize] = &[0usize, 60usize];
const FN_297_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_297_CALLEES: &[usize] = &[0usize, 60usize, 0usize, 180usize, 0usize, 2usize, 183usize];
const FN_298_GLOBALS: &[usize] = &[2usize];
const FN_298_CALLEES: &[usize] = &[0usize, 4usize, 75usize];
const FN_299_GLOBALS: &[usize] = &[2usize];
const FN_299_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_300_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_300_CALLEES: &[usize] = &[0usize, 60usize, 76usize];
const FN_301_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_301_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 2usize, 0usize, 105usize, 62usize, 106usize];
const FN_302_GLOBALS: &[usize] = &[2usize];
const FN_302_CALLEES: &[usize] = &[0usize, 12usize, 180usize, 186usize];
const FN_303_GLOBALS: &[usize] = &[2usize];
const FN_303_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_304_GLOBALS: &[usize] = &[2usize];
const FN_304_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_305_GLOBALS: &[usize] = &[2usize];
const FN_305_CALLEES: &[usize] = &[0usize, 4usize, 180usize, 183usize, 7usize, 72usize, 4usize, 2usize, 5usize, 2usize, 182usize];
const FN_306_GLOBALS: &[usize] = &[2usize];
const FN_306_CALLEES: &[usize] = &[0usize, 13usize, 60usize, 180usize, 3usize, 182usize];
const FN_307_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_307_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 120usize, 180usize, 62usize, 13usize, 3usize, 182usize];
const FN_308_GLOBALS: &[usize] = &[2usize];
const FN_308_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_309_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 39usize];
const FN_309_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_310_GLOBALS: &[usize] = &[2usize];
const FN_310_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 144usize, 2usize, 4usize, 146usize, 119usize, 182usize];
const FN_311_GLOBALS: &[usize] = &[2usize];
const FN_311_CALLEES: &[usize] = &[0usize, 184usize, 180usize];
const FN_312_GLOBALS: &[usize] = &[2usize];
const FN_312_CALLEES: &[usize] = &[0usize, 180usize, 170usize];
const FN_313_GLOBALS: &[usize] = &[2usize, 28usize];
const FN_313_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 182usize];
const FN_314_GLOBALS: &[usize] = &[2usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 180usize, 183usize, 3usize, 182usize];
const FN_315_GLOBALS: &[usize] = &[2usize];
const FN_315_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_316_GLOBALS: &[usize] = &[2usize];
const FN_316_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 110usize];
const FN_317_GLOBALS: &[usize] = &[2usize];
const FN_317_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 13usize, 4usize, 3usize, 182usize, 1usize];
const FN_318_GLOBALS: &[usize] = &[2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 180usize, 64usize, 84usize, 186usize, 120usize, 65usize, 122usize, 0usize];
const FN_319_GLOBALS: &[usize] = &[2usize];
const FN_319_CALLEES: &[usize] = &[0usize, 180usize, 120usize, 0usize, 183usize, 120usize, 72usize];
const FN_320_GLOBALS: &[usize] = &[2usize];
const FN_320_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 73usize, 183usize, 182usize, 120usize, 0usize, 4usize, 120usize];
const FN_321_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_321_CALLEES: &[usize] = &[0usize, 117usize, 180usize, 13usize, 0usize, 60usize, 3usize, 116usize, 0usize, 175usize, 4usize, 3usize, 13usize, 4usize, 1usize, 182usize];
const FN_322_GLOBALS: &[usize] = &[2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 121usize, 176usize, 180usize, 2usize];
const FN_323_GLOBALS: &[usize] = &[2usize];
const FN_323_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 4usize, 182usize, 120usize, 0usize, 183usize, 180usize, 120usize, 72usize];
const FN_324_GLOBALS: &[usize] = &[2usize];
const FN_324_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 1usize, 4usize, 182usize, 120usize, 0usize, 183usize, 120usize, 72usize, 180usize, 14usize];
const FN_325_GLOBALS: &[usize] = &[2usize];
const FN_325_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 0usize];
const FN_326_GLOBALS: &[usize] = &[2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 180usize];
const FN_327_GLOBALS: &[usize] = &[2usize];
const FN_327_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 13usize, 73usize, 3usize, 182usize];
const FN_328_GLOBALS: &[usize] = &[2usize];
const FN_328_CALLEES: &[usize] = &[0usize, 113usize, 121usize, 175usize, 180usize, 0usize, 183usize, 73usize, 0usize, 0usize];
const FN_329_GLOBALS: &[usize] = &[2usize];
const FN_329_CALLEES: &[usize] = &[0usize, 183usize, 180usize, 72usize, 13usize, 3usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_330_GLOBALS: &[usize] = &[2usize, 28usize];
const FN_330_CALLEES: &[usize] = &[0usize, 13usize, 72usize, 3usize, 180usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_331_GLOBALS: &[usize] = &[2usize];
const FN_331_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 124usize, 72usize, 113usize, 121usize, 175usize, 138usize, 2usize, 133usize, 125usize, 0usize, 60usize];
const FN_332_GLOBALS: &[usize] = &[2usize];
const FN_332_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 180usize, 113usize, 3usize, 124usize, 113usize, 15usize, 175usize];
const FN_333_GLOBALS: &[usize] = &[2usize];
const FN_333_CALLEES: &[usize] = &[0usize, 180usize, 6usize];
const FN_334_GLOBALS: &[usize] = &[2usize];
const FN_334_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 13usize];
const FN_335_GLOBALS: &[usize] = &[2usize, 27usize, 34usize, 29usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 3usize, 74usize, 72usize, 0usize, 175usize, 4usize, 62usize, 75usize, 113usize, 1usize, 5usize, 2usize, 182usize];
const FN_336_GLOBALS: &[usize] = &[2usize];
const FN_336_CALLEES: &[usize] = &[0usize, 148usize, 180usize, 0usize];
const FN_337_GLOBALS: &[usize] = &[2usize];
const FN_337_CALLEES: &[usize] = &[0usize, 10usize, 150usize];
const FN_338_GLOBALS: &[usize] = &[2usize, 27usize, 34usize, 29usize];
const FN_338_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 74usize, 62usize, 75usize, 72usize, 113usize, 5usize, 2usize];
const FN_339_GLOBALS: &[usize] = &[2usize];
const FN_339_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 73usize, 183usize, 182usize, 137usize, 64usize, 84usize, 186usize, 120usize, 12usize, 65usize, 180usize, 71usize];
const FN_340_GLOBALS: &[usize] = &[2usize];
const FN_340_CALLEES: &[usize] = &[0usize, 176usize, 180usize, 65usize, 120usize];
const FN_341_GLOBALS: &[usize] = &[2usize];
const FN_341_CALLEES: &[usize] = &[0usize, 130usize, 150usize];
const FN_342_GLOBALS: &[usize] = &[2usize];
const FN_342_CALLEES: &[usize] = &[0usize, 9usize, 150usize];
const FN_343_GLOBALS: &[usize] = &[2usize];
const FN_343_CALLEES: &[usize] = &[0usize, 84usize, 180usize, 186usize, 120usize, 12usize, 65usize, 180usize, 71usize];
const FN_344_GLOBALS: &[usize] = &[2usize];
const FN_344_CALLEES: &[usize] = &[0usize, 180usize, 65usize, 120usize];
const FN_345_GLOBALS: &[usize] = &[2usize];
const FN_345_CALLEES: &[usize] = &[0usize, 180usize, 102usize, 64usize, 73usize, 13usize, 3usize, 183usize, 182usize, 7usize, 5usize, 130usize];
const FN_346_GLOBALS: &[usize] = &[2usize];
const FN_346_CALLEES: &[usize] = &[0usize, 136usize, 127usize, 180usize, 64usize, 9usize];
const FN_347_GLOBALS: &[usize] = &[2usize];
const FN_347_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 0usize, 72usize, 113usize, 122usize, 175usize, 142usize, 118usize];
const FN_348_GLOBALS: &[usize] = &[2usize];
const FN_348_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 72usize, 113usize, 122usize, 175usize, 142usize, 118usize];
const FN_349_GLOBALS: &[usize] = &[2usize];
const FN_349_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 3usize, 72usize, 113usize, 122usize, 175usize, 119usize, 111usize];
const FN_350_GLOBALS: &[usize] = &[2usize];
const FN_350_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 72usize, 113usize, 11usize];
const FN_351_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_351_CALLEES: &[usize] = &[0usize, 117usize, 180usize, 13usize, 0usize, 60usize, 3usize, 116usize, 72usize, 112usize, 2usize, 175usize, 11usize, 4usize, 182usize];
const FN_352_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_352_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 3usize, 62usize, 182usize];
const FN_353_GLOBALS: &[usize] = &[2usize];
const FN_353_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 180usize, 121usize, 176usize, 0usize, 60usize, 132usize, 127usize, 140usize, 141usize, 113usize, 13usize, 175usize, 14usize];
const FN_354_GLOBALS: &[usize] = &[2usize];
const FN_354_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_355_GLOBALS: &[usize] = &[2usize];
const FN_355_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_356_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 180usize, 0usize, 62usize, 60usize, 0usize];
const FN_357_GLOBALS: &[usize] = &[2usize];
const FN_357_CALLEES: &[usize] = &[0usize, 0usize, 180usize, 0usize];
const FN_358_GLOBALS: &[usize] = &[2usize];
const FN_358_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 76usize, 180usize, 121usize, 176usize, 127usize, 140usize, 141usize, 128usize, 113usize, 2usize];
const FN_359_GLOBALS: &[usize] = &[2usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 72usize, 163usize, 3usize, 182usize];
const FN_360_GLOBALS: &[usize] = &[2usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 124usize, 72usize, 113usize, 122usize, 175usize, 0usize, 163usize, 3usize, 182usize];
const FN_361_GLOBALS: &[usize] = &[2usize];
const FN_361_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 123usize, 113usize, 113usize, 73usize, 0usize, 72usize, 122usize, 175usize, 0usize, 183usize, 124usize, 163usize, 3usize, 182usize];
const FN_362_GLOBALS: &[usize] = &[2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 128usize, 175usize, 180usize, 176usize, 139usize, 65usize, 120usize, 136usize, 2usize, 133usize, 132usize, 134usize, 0usize, 183usize, 6usize];
const FN_363_GLOBALS: &[usize] = &[2usize];
const FN_363_CALLEES: &[usize] = &[0usize, 112usize, 180usize, 120usize, 126usize, 149usize, 176usize, 113usize, 15usize, 0usize];
const FN_364_GLOBALS: &[usize] = &[2usize];
const FN_364_CALLEES: &[usize] = &[0usize, 112usize, 180usize, 120usize, 121usize, 175usize, 176usize, 0usize, 60usize, 113usize, 180usize, 126usize, 149usize, 2usize, 15usize, 0usize];
const FN_365_GLOBALS: &[usize] = &[2usize];
const FN_365_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 4usize, 180usize, 183usize, 116usize, 72usize, 122usize, 175usize, 127usize, 11usize, 121usize, 60usize, 132usize, 117usize, 2usize];
const FN_366_GLOBALS: &[usize] = &[2usize];
const FN_366_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 180usize, 120usize, 0usize, 183usize, 72usize, 2usize, 4usize, 13usize, 3usize, 13usize, 4usize, 182usize, 12usize, 138usize];
const FN_367_GLOBALS: &[usize] = &[2usize, 38usize, 39usize];
const FN_367_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 5usize, 163usize, 0usize];
const FN_368_GLOBALS: &[usize] = &[2usize];
const FN_368_CALLEES: &[usize] = &[0usize, 1usize, 175usize];
const FN_369_GLOBALS: &[usize] = &[2usize];
const FN_369_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 3usize, 72usize, 113usize, 122usize, 175usize, 142usize, 152usize];
const FN_370_GLOBALS: &[usize] = &[2usize, 37usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 180usize, 5usize, 151usize, 0usize, 113usize, 1usize, 135usize];
const FN_371_GLOBALS: &[usize] = &[2usize];
const FN_371_CALLEES: &[usize] = &[0usize, 73usize, 13usize, 180usize, 3usize, 183usize, 4usize, 182usize];
const FN_372_GLOBALS: &[usize] = &[2usize];
const FN_372_CALLEES: &[usize] = &[0usize, 113usize, 180usize, 180usize, 120usize, 147usize, 27usize, 4usize, 163usize];
const FN_373_GLOBALS: &[usize] = &[2usize];
const FN_373_CALLEES: &[usize] = &[0usize, 180usize];
const FN_374_GLOBALS: &[usize] = &[2usize];
const FN_374_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 27usize, 180usize, 5usize, 182usize];
const FN_375_GLOBALS: &[usize] = &[2usize];
const FN_375_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 175usize, 12usize, 180usize, 3usize, 182usize];
const FN_376_GLOBALS: &[usize] = &[2usize];
const FN_376_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 13usize, 4usize, 7usize, 72usize, 5usize, 2usize, 182usize, 3usize];
const FN_377_GLOBALS: &[usize] = &[2usize];
const FN_377_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 174usize, 175usize, 27usize, 4usize, 73usize, 112usize, 102usize, 4usize, 182usize];
const FN_378_GLOBALS: &[usize] = &[2usize];
const FN_378_CALLEES: &[usize] = &[0usize, 13usize, 112usize, 180usize, 102usize, 123usize, 3usize, 182usize, 187usize, 4usize, 113usize];
const FN_379_GLOBALS: &[usize] = &[2usize];
const FN_379_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 72usize];
const FN_380_GLOBALS: &[usize] = &[2usize];
const FN_380_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 17usize];
const FN_381_GLOBALS: &[usize] = &[2usize];
const FN_381_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 0usize, 3usize, 17usize];
const FN_382_GLOBALS: &[usize] = &[2usize];
const FN_382_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 17usize, 163usize, 3usize, 3usize, 4usize, 182usize];
const FN_383_GLOBALS: &[usize] = &[2usize];
const FN_383_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 18usize, 3usize, 3usize];
const FN_384_GLOBALS: &[usize] = &[2usize];
const FN_384_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 1usize, 0usize, 18usize, 3usize, 8usize, 3usize];
const FN_385_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_385_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 105usize, 17usize, 3usize, 62usize, 106usize, 182usize];
const FN_386_GLOBALS: &[usize] = &[2usize];
const FN_386_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 18usize, 3usize, 3usize, 2usize, 0usize, 13usize, 13usize, 4usize, 182usize];
const FN_387_GLOBALS: &[usize] = &[2usize];
const FN_387_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 0usize, 13usize, 16usize, 153usize, 13usize, 3usize, 3usize, 17usize, 7usize, 5usize, 6usize, 182usize];
const FN_388_GLOBALS: &[usize] = &[2usize];
const FN_388_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 180usize, 3usize, 182usize];
const FN_389_GLOBALS: &[usize] = &[2usize];
const FN_389_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 183usize, 1usize, 2usize, 16usize, 0usize, 13usize, 163usize, 19usize, 7usize, 112usize, 113usize, 155usize, 6usize, 5usize];
const FN_390_GLOBALS: &[usize] = &[2usize];
const FN_390_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 13usize, 3usize, 13usize, 4usize, 182usize];
const FN_391_GLOBALS: &[usize] = &[2usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 4usize, 4usize, 182usize];
const FN_392_GLOBALS: &[usize] = &[2usize];
const FN_392_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 180usize, 174usize, 175usize, 2usize, 1usize, 182usize];
const FN_393_GLOBALS: &[usize] = &[2usize];
const FN_393_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 180usize, 0usize, 183usize, 0usize, 13usize, 16usize, 153usize, 111usize, 28usize, 110usize, 3usize, 4usize, 182usize];
const FN_394_GLOBALS: &[usize] = &[2usize];
const FN_394_CALLEES: &[usize] = &[0usize, 153usize, 140usize, 180usize, 13usize, 29usize, 73usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 5usize, 125usize, 60usize, 131usize, 5usize, 3usize, 4usize, 28usize, 112usize, 4usize, 3usize, 182usize, 1usize, 158usize, 118usize, 141usize];
const FN_395_GLOBALS: &[usize] = &[2usize];
const FN_395_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 73usize, 0usize, 72usize, 113usize, 122usize, 175usize, 16usize];
const FN_396_GLOBALS: &[usize] = &[2usize];
const FN_396_CALLEES: &[usize] = &[0usize, 112usize];
const FN_397_GLOBALS: &[usize] = &[2usize];
const FN_397_CALLEES: &[usize] = &[0usize, 156usize, 180usize, 18usize, 164usize, 19usize, 162usize, 20usize];
const FN_398_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_398_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 30usize, 2usize, 60usize, 77usize, 31usize, 182usize, 3usize, 72usize, 113usize, 73usize, 0usize, 122usize, 175usize, 176usize, 132usize, 134usize, 0usize, 183usize, 4usize, 121usize, 28usize, 110usize];
const FN_399_GLOBALS: &[usize] = &[2usize];
const FN_399_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 112usize, 4usize, 66usize, 182usize];
const FN_400_GLOBALS: &[usize] = &[2usize];
const FN_400_CALLEES: &[usize] = &[0usize, 111usize];
const FN_401_GLOBALS: &[usize] = &[2usize];
const FN_401_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 27usize, 4usize, 28usize, 4usize, 182usize, 1usize, 30usize, 14usize, 111usize, 115usize, 145usize, 31usize, 2usize, 0usize, 163usize];
const FN_402_GLOBALS: &[usize] = &[2usize];
const FN_402_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 118usize, 116usize, 3usize, 182usize, 180usize];
const FN_403_GLOBALS: &[usize] = &[2usize];
const FN_403_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 116usize, 157usize, 4usize, 182usize];
const FN_404_GLOBALS: &[usize] = &[2usize];
const FN_404_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize];
const FN_405_GLOBALS: &[usize] = &[2usize];
const FN_405_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize, 2usize, 3usize, 118usize, 7usize, 5usize, 115usize, 182usize, 13usize, 3usize, 66usize, 4usize, 13usize, 67usize];
const FN_406_GLOBALS: &[usize] = &[2usize];
const FN_406_CALLEES: &[usize] = &[0usize, 116usize, 180usize, 73usize, 142usize, 153usize, 5usize, 175usize, 176usize, 125usize, 0usize, 60usize, 113usize, 121usize, 132usize, 5usize, 3usize, 13usize, 7usize, 5usize, 115usize, 182usize, 3usize];
const FN_407_GLOBALS: &[usize] = &[2usize];
const FN_407_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 115usize, 118usize, 3usize, 117usize, 116usize, 28usize, 154usize, 16usize, 111usize, 6usize, 182usize];
const FN_408_GLOBALS: &[usize] = &[2usize];
const FN_408_CALLEES: &[usize] = &[0usize, 30usize, 14usize, 116usize, 27usize, 180usize, 143usize, 31usize, 2usize, 0usize, 4usize, 182usize];
const FN_409_GLOBALS: &[usize] = &[2usize];
const FN_409_CALLEES: &[usize] = &[0usize, 30usize, 14usize, 27usize, 180usize, 31usize, 2usize, 0usize, 4usize, 182usize];
const FN_410_GLOBALS: &[usize] = &[2usize];
const FN_410_CALLEES: &[usize] = &[0usize, 160usize, 7usize, 4usize, 27usize, 180usize, 0usize, 4usize, 0usize, 30usize, 32usize, 2usize, 13usize, 31usize, 3usize, 182usize, 146usize];
const FN_411_GLOBALS: &[usize] = &[2usize];
const FN_411_CALLEES: &[usize] = &[0usize, 160usize, 13usize, 30usize, 2usize, 180usize, 14usize, 0usize, 4usize, 27usize, 31usize, 182usize, 3usize];
const FN_412_GLOBALS: &[usize] = &[2usize];
const FN_412_CALLEES: &[usize] = &[0usize, 161usize, 30usize, 13usize, 31usize, 180usize, 27usize, 14usize, 32usize, 2usize, 0usize, 182usize, 3usize, 118usize, 146usize];
const FN_413_GLOBALS: &[usize] = &[2usize];
const FN_413_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 112usize];
const FN_414_GLOBALS: &[usize] = &[2usize];
const FN_414_CALLEES: &[usize] = &[0usize, 0usize, 148usize, 13usize, 141usize, 147usize, 4usize, 180usize, 3usize, 182usize, 4usize, 21usize, 160usize, 30usize, 31usize, 27usize, 2usize];
const FN_415_GLOBALS: &[usize] = &[2usize];
const FN_415_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_416_GLOBALS: &[usize] = &[2usize];
const FN_416_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 13usize, 4usize, 155usize, 182usize];
const FN_417_GLOBALS: &[usize] = &[2usize];
const FN_417_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 180usize, 118usize, 4usize, 182usize, 141usize];
const FN_418_GLOBALS: &[usize] = &[2usize];
const FN_418_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 30usize, 13usize, 31usize, 180usize, 27usize, 3usize, 182usize, 111usize, 2usize, 4usize, 8usize];
const FN_419_GLOBALS: &[usize] = &[2usize];
const FN_419_CALLEES: &[usize] = &[0usize, 160usize, 27usize, 180usize, 13usize, 3usize, 30usize, 14usize, 2usize, 0usize, 31usize, 111usize, 182usize];
const FN_420_GLOBALS: &[usize] = &[2usize];
const FN_420_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 67usize, 4usize, 66usize, 182usize];
const FN_421_GLOBALS: &[usize] = &[2usize];
const FN_421_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 4usize, 4usize, 67usize, 66usize, 182usize];
const FN_422_GLOBALS: &[usize] = &[2usize];
const FN_422_CALLEES: &[usize] = &[0usize, 180usize, 140usize, 73usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 131usize, 111usize];
const FN_423_GLOBALS: &[usize] = &[2usize];
const FN_423_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 3usize, 17usize];
const FN_424_GLOBALS: &[usize] = &[2usize];
const FN_424_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_425_GLOBALS: &[usize] = &[2usize];
const FN_425_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_426_GLOBALS: &[usize] = &[2usize];
const FN_426_CALLEES: &[usize] = &[0usize, 7usize, 180usize, 0usize, 13usize, 5usize, 116usize, 117usize, 3usize, 28usize, 73usize, 5usize, 175usize, 125usize, 0usize, 60usize];
const FN_427_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_427_CALLEES: &[usize] = &[0usize, 72usize, 60usize, 62usize, 180usize, 142usize, 113usize, 121usize, 175usize, 125usize, 0usize];
const FN_428_GLOBALS: &[usize] = &[2usize];
const FN_428_CALLEES: &[usize] = &[0usize, 9usize, 10usize];
const FN_429_GLOBALS: &[usize] = &[2usize];
const FN_429_CALLEES: &[usize] = &[0usize, 150usize, 180usize, 3usize, 2usize, 0usize, 183usize, 20usize, 149usize, 0usize];
const FN_430_GLOBALS: &[usize] = &[2usize];
const FN_430_CALLEES: &[usize] = &[0usize, 5usize, 175usize, 180usize, 176usize, 125usize, 0usize, 183usize, 72usize, 2usize, 4usize, 22usize, 2usize, 16usize, 0usize, 13usize, 18usize, 163usize, 3usize, 20usize, 149usize, 0usize];
const FN_431_GLOBALS: &[usize] = &[2usize];
const FN_431_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 156usize];
const FN_432_GLOBALS: &[usize] = &[2usize];
const FN_432_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 17usize];
const FN_433_GLOBALS: &[usize] = &[2usize];
const FN_433_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 17usize, 144usize];
const FN_434_GLOBALS: &[usize] = &[2usize];
const FN_434_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 149usize];
const FN_435_GLOBALS: &[usize] = &[2usize];
const FN_435_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 0usize, 1usize, 151usize];
const FN_436_GLOBALS: &[usize] = &[2usize];
const FN_436_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 0usize, 1usize, 151usize, 175usize, 180usize, 176usize, 159usize, 165usize, 167usize, 166usize];
const FN_437_GLOBALS: &[usize] = &[2usize];
const FN_437_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 2usize, 4usize, 0usize, 113usize, 122usize, 175usize, 126usize, 3usize, 0usize, 183usize, 11usize];
const FN_438_GLOBALS: &[usize] = &[2usize];
const FN_438_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 3usize, 156usize];
const FN_439_GLOBALS: &[usize] = &[2usize];
const FN_439_CALLEES: &[usize] = &[0usize, 180usize, 73usize, 0usize];
const FN_440_GLOBALS: &[usize] = &[2usize];
const FN_440_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 180usize, 2usize, 1usize, 182usize];
const FN_441_GLOBALS: &[usize] = &[2usize];
const FN_441_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 13usize, 72usize, 28usize, 163usize, 3usize, 73usize, 27usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 182usize];
const FN_442_GLOBALS: &[usize] = &[2usize];
const FN_442_CALLEES: &[usize] = &[0usize, 180usize, 125usize, 13usize, 14usize, 3usize, 0usize, 28usize, 163usize, 72usize, 182usize, 1usize, 154usize, 155usize, 172usize, 157usize, 175usize, 112usize, 4usize, 27usize];
const FN_443_GLOBALS: &[usize] = &[2usize];
const FN_443_CALLEES: &[usize] = &[0usize, 180usize, 126usize, 175usize, 5usize];
const FN_444_GLOBALS: &[usize] = &[2usize];
const FN_444_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 13usize, 73usize, 123usize, 116usize, 117usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 60usize, 1usize, 154usize, 3usize, 182usize, 155usize, 172usize, 157usize];
const FN_445_GLOBALS: &[usize] = &[2usize];
const FN_445_CALLEES: &[usize] = &[0usize, 11usize, 176usize, 175usize, 180usize, 180usize, 120usize, 8usize];
const FN_446_GLOBALS: &[usize] = &[2usize];
const FN_446_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize, 17usize, 144usize, 175usize, 8usize, 7usize, 5usize];
const FN_447_GLOBALS: &[usize] = &[2usize];
const FN_447_CALLEES: &[usize] = &[0usize, 175usize, 60usize, 180usize, 173usize, 126usize];
const FN_448_GLOBALS: &[usize] = &[2usize];
const FN_448_CALLEES: &[usize] = &[0usize, 126usize, 175usize, 180usize, 127usize, 64usize, 151usize, 159usize, 165usize, 167usize, 180usize, 120usize, 166usize, 23usize, 173usize, 9usize, 10usize, 24usize, 17usize, 144usize, 9usize, 10usize];
const FN_449_GLOBALS: &[usize] = &[2usize];
const FN_449_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 180usize, 13usize, 3usize, 67usize, 4usize, 68usize, 6usize, 182usize];
const FN_450_GLOBALS: &[usize] = &[2usize];
const FN_450_CALLEES: &[usize] = &[0usize, 180usize, 23usize, 173usize, 9usize, 180usize, 120usize, 10usize];
const FN_451_GLOBALS: &[usize] = &[2usize];
const FN_451_CALLEES: &[usize] = &[0usize, 180usize, 23usize, 173usize, 9usize, 180usize, 120usize, 10usize, 0usize, 183usize, 129usize, 127usize];
const FN_452_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_452_CALLEES: &[usize] = &[0usize, 60usize];
const FN_453_GLOBALS: &[usize] = &[2usize, 32usize, 27usize];
const FN_453_CALLEES: &[usize] = &[0usize, 183usize, 180usize, 72usize, 2usize, 62usize, 4usize];
const FN_454_GLOBALS: &[usize] = &[2usize];
const FN_454_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 110usize];
const FN_455_GLOBALS: &[usize] = &[2usize];
const FN_455_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 182usize];
const FN_456_GLOBALS: &[usize] = &[2usize];
const FN_456_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 120usize, 180usize];
const FN_457_GLOBALS: &[usize] = &[2usize];
const FN_457_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 27usize, 180usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 182usize];
const FN_458_GLOBALS: &[usize] = &[2usize];
const FN_458_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 22usize, 13usize, 27usize, 0usize, 1usize, 0usize, 102usize, 2usize, 0usize, 60usize, 0usize, 7usize];
const FN_459_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_459_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 180usize, 0usize, 175usize, 180usize, 120usize, 1usize, 27usize, 60usize, 0usize, 4usize, 72usize, 2usize, 3usize, 160usize, 21usize, 0usize, 1usize, 0usize, 159usize, 1usize, 11usize, 22usize, 13usize, 182usize];
const FN_460_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_460_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 22usize, 62usize, 13usize, 158usize, 180usize, 120usize];
const FN_461_GLOBALS: &[usize] = &[2usize];
const FN_461_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 180usize, 120usize, 22usize, 1usize, 11usize];
const FN_462_GLOBALS: &[usize] = &[2usize];
const FN_462_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 2usize, 0usize, 27usize, 1usize, 13usize, 4usize, 3usize, 182usize, 13usize];
const FN_463_GLOBALS: &[usize] = &[2usize];
const FN_463_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 13usize, 180usize, 120usize, 1usize, 13usize, 4usize, 3usize, 182usize];
const FN_464_GLOBALS: &[usize] = &[2usize];
const FN_464_CALLEES: &[usize] = &[0usize, 126usize, 175usize, 180usize, 0usize, 13usize, 8usize, 7usize];
const FN_465_GLOBALS: &[usize] = &[2usize];
const FN_465_CALLEES: &[usize] = &[0usize, 180usize, 27usize];
const FN_466_GLOBALS: &[usize] = &[2usize];
const FN_466_CALLEES: &[usize] = &[0usize, 180usize];
const FN_467_GLOBALS: &[usize] = &[2usize];
const FN_467_CALLEES: &[usize] = &[0usize, 180usize, 120usize, 1usize, 0usize, 60usize, 180usize];
const FN_468_GLOBALS: &[usize] = &[2usize];
const FN_468_CALLEES: &[usize] = &[0usize, 180usize, 27usize, 180usize, 120usize];
const FN_469_GLOBALS: &[usize] = &[2usize];
const FN_469_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 13usize, 180usize, 3usize, 112usize, 4usize, 68usize, 182usize];
const FN_470_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_470_CALLEES: &[usize] = &[0usize, 180usize, 112usize, 5usize, 23usize, 173usize, 9usize, 10usize, 0usize, 176usize];
const FN_471_GLOBALS: &[usize] = &[2usize];
const FN_471_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 180usize, 120usize, 0usize, 27usize, 13usize, 3usize, 13usize, 4usize, 182usize, 12usize, 1usize];
const FN_472_GLOBALS: &[usize] = &[2usize];
const FN_472_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 2usize, 27usize, 1usize, 180usize, 120usize, 13usize, 3usize, 4usize, 182usize, 28usize, 133usize, 162usize];
const FN_473_GLOBALS: &[usize] = &[2usize];
const FN_473_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 138usize, 139usize, 2usize, 180usize, 120usize, 1usize, 110usize, 0usize, 60usize, 0usize, 11usize, 175usize, 13usize, 8usize];
const FN_474_GLOBALS: &[usize] = &[2usize, 35usize, 32usize];
const FN_474_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 129usize, 127usize, 126usize, 149usize, 175usize, 125usize, 112usize, 147usize, 180usize, 120usize, 26usize, 5usize, 23usize, 173usize, 9usize, 10usize, 25usize, 0usize, 174usize, 176usize];
const FN_475_GLOBALS: &[usize] = &[2usize];
const FN_475_CALLEES: &[usize] = &[0usize, 180usize];
const FN_476_GLOBALS: &[usize] = &[2usize];
const FN_476_CALLEES: &[usize] = &[0usize, 180usize, 147usize, 27usize, 4usize, 5usize, 139usize, 5usize, 175usize, 11usize, 8usize, 2usize, 138usize];
const FN_477_GLOBALS: &[usize] = &[2usize];
const FN_477_CALLEES: &[usize] = &[0usize, 134usize, 2usize, 13usize, 180usize, 3usize, 102usize, 4usize, 182usize, 28usize, 0usize, 27usize, 161usize, 2usize, 138usize, 139usize, 2usize, 180usize, 120usize, 13usize];
const FN_478_GLOBALS: &[usize] = &[2usize];
const FN_478_CALLEES: &[usize] = &[0usize, 106usize, 178usize, 105usize];
const FN_479_GLOBALS: &[usize] = &[2usize];
const FN_479_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 180usize, 162usize];
const FN_480_GLOBALS: &[usize] = &[2usize];
const FN_480_CALLEES: &[usize] = &[0usize, 108usize, 177usize, 107usize, 180usize];
const FN_481_CALLEES: &[usize] = &[180usize];
const FN_503_CALLEES: &[usize] = &[180usize];
const FN_504_CALLEES: &[usize] = &[180usize];
const FN_507_CALLEES: &[usize] = &[180usize];
const FN_510_CALLEES: &[usize] = &[169usize];
const FN_512_CALLEES: &[usize] = &[180usize];
const FN_515_CALLEES: &[usize] = &[180usize];
const FN_524_CALLEES: &[usize] = &[180usize];
const FN_525_CALLEES: &[usize] = &[180usize];
const FN_528_CALLEES: &[usize] = &[180usize];
const FN_530_CALLEES: &[usize] = &[180usize];
const FN_531_CALLEES: &[usize] = &[180usize];
const FN_533_CALLEES: &[usize] = &[180usize];
const FN_534_CALLEES: &[usize] = &[180usize];
const FN_535_CALLEES: &[usize] = &[183usize];
const FN_537_CALLEES: &[usize] = &[182usize];
const FN_538_CALLEES: &[usize] = &[180usize];
const FN_540_CALLEES: &[usize] = &[180usize];
const FN_544_GLOBALS: &[usize] = &[2usize];
const FN_544_CALLEES: &[usize] = &[180usize, 13usize, 185usize, 3usize, 182usize];
const FN_545_CALLEES: &[usize] = &[180usize];
const FN_546_CALLEES: &[usize] = &[180usize];
const FN_549_CALLEES: &[usize] = &[180usize];
const FN_550_CALLEES: &[usize] = &[180usize];
const FN_552_CALLEES: &[usize] = &[180usize];
const FN_555_CALLEES: &[usize] = &[0usize, 180usize, 179usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b286afceb10e, step: None, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0cb8b035d4ee, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc153244ad17, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc153244ad17_step), globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a543ffb97c6b, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_9edb828502bf, step: None, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_4b66c553bc90, step: None, globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_b9474a5d852f, step: None, globals: FN_445_GLOBALS, callees: FN_445_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_e05a86bbf03f, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a7fa21c6b651, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_a7fa21c6b651_step), globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d83017e8c167, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bbbc25bb27ef, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_e33758686eb1, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_9349aa4c0ed1, step: None, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_7f2a29a35584, step: None, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_39784dba71e5, step: None, globals: FN_408_GLOBALS, callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_d5383ce4afb3, step: None, globals: FN_417_GLOBALS, callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c263bc7ef5af, step: None, globals: FN_442_GLOBALS, callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_f3cf2401be07, step: None, globals: FN_446_GLOBALS, callees: FN_446_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_441339273628, step: None, globals: FN_448_GLOBALS, callees: FN_448_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_22b7987a710f, step: None, globals: FN_470_GLOBALS, callees: FN_470_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_1695cb9053ec, step: None, globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b3cfd8976ec4, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_b3cfd8976ec4_step), globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_737a7159c669, step: None, globals: FN_464_GLOBALS, callees: FN_464_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_8790b17cbbe6, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_8790b17cbbe6_step), globals: FN_467_GLOBALS, callees: FN_467_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b819b47200f2, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d57155ace275, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3be9314f5aca, step: None, globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_d89ab09bfa9c, step: None, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_23dc46f4c49c, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_38bc26024f7e, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ac8e1eb939c8, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e_step), globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e_step), globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_324c4adae8b9, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_324c4adae8b9_step), globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_fddc8cf60d63, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_fddc8cf60d63_step), globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bc1283976fc1, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0518725c57b2, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_1ec92a617f96, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8ed32075c573, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_9c00ecef3d58, step: None, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_8fc481c972a1, step: None, globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_4930d1b6b671, step: None, globals: FN_397_GLOBALS, callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0e9906df573d, step: None, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_767728a05e18, step: None, globals: FN_410_GLOBALS, callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_c066d5d92269, step: None, globals: FN_414_GLOBALS, callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_9c9c13087bab, step: None, globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_2b12a4d55e90, step: None, globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8c29445a9d88, step: None, globals: FN_444_GLOBALS, callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_da239eda6724, step: None, globals: FN_447_GLOBALS, callees: FN_447_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_bb76e36939f2, step: None, globals: FN_450_GLOBALS, callees: FN_450_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8368e3db23f0, step: None, globals: FN_451_GLOBALS, callees: FN_451_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8089e4296f27, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_8089e4296f27_step), globals: FN_453_GLOBALS, callees: FN_453_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_07e03cb0215c, step: None, globals: FN_476_GLOBALS, callees: FN_476_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_ec47cee85095, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_ec47cee85095_step), globals: FN_459_GLOBALS, callees: FN_459_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_9222c59c9d86, step: None, globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_3d61c6619e82, step: Some(ctb_wasm_sub_85899_99792_12::ChunkFns::f_3d61c6619e82_step), globals: FN_458_GLOBALS, callees: FN_458_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_58b55a9eca4a, step: None, globals: FN_457_GLOBALS, callees: FN_457_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5f823776b2e8, step: None, globals: FN_466_GLOBALS, callees: FN_466_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_d26a3a6d58d6, step: None, globals: FN_471_GLOBALS, callees: FN_471_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_e99717972070, step: None, globals: FN_460_GLOBALS, callees: FN_460_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_6f4f29c38326, step: None, globals: FN_461_GLOBALS, callees: FN_461_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_d32d77aaaf2d, step: None, globals: FN_473_GLOBALS, callees: FN_473_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_c1c774485eff, step: None, globals: FN_472_GLOBALS, callees: FN_472_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8822639a86d5, step: None, globals: FN_462_GLOBALS, callees: FN_462_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_294f42e6d1f6, step: None, globals: FN_463_GLOBALS, callees: FN_463_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_13_GLOBALS, callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_14_GLOBALS, callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a623ce54693e, step: None, globals: FN_15_GLOBALS, callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_16_GLOBALS, callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee_step), globals: FN_17_GLOBALS, callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_18_GLOBALS, callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_879d5483db3a, step: None, globals: FN_19_GLOBALS, callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_658d8272fa95, step: None, globals: FN_20_GLOBALS, callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_01c2d7f9d7b2, step: None, globals: FN_22_GLOBALS, callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_50441a3ea1f3, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_50441a3ea1f3_step), globals: FN_23_GLOBALS, callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214_step), globals: FN_24_GLOBALS, callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e32213dd5acb, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49748d596f79, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7362f3f988fe, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_29_GLOBALS, callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5cd122db01d4, step: None, globals: FN_30_GLOBALS, callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_95a5585336de, step: None, globals: FN_31_GLOBALS, callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6348be1f524a, step: None, globals: FN_32_GLOBALS, callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5b0f332dec4e, step: None, globals: FN_34_GLOBALS, callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ee5e2a2deec5, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6392c815ba74, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6392c815ba74, step: None, globals: FN_37_GLOBALS, callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f_step), globals: FN_38_GLOBALS, callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_078a0d3da50f_step), globals: FN_39_GLOBALS, callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_27f11c69da99, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a00680d316fe, step: None, globals: FN_45_GLOBALS, callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c00825fc708e, step: None, globals: FN_46_GLOBALS, callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b7baf1d803e9, step: None, globals: FN_47_GLOBALS, callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_48_GLOBALS, callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_49_GLOBALS, callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_50_GLOBALS, callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_51_GLOBALS, callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_52_GLOBALS, callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_53_GLOBALS, callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_54_GLOBALS, callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_55_GLOBALS, callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_56_GLOBALS, callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7a0bb1700b63, step: None, globals: FN_76_GLOBALS, callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d24a29c8e7ee_step), globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_79_GLOBALS, callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_179eb61b2ea9_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b45fc4e4813f, step: None, globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ec22f1389054, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_033b7dcab0ae, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_033b7dcab0ae_step), globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_31c22d459270, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3635f16485dc, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d5ae129c8f0, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ca9846909cec, step: None, globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5cd122db01d4, step: None, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_95a5585336de, step: None, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6348be1f524a, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4fcb11c87883, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fdacc8c8597b, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_110_GLOBALS, callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_075d812c527c, step: None, globals: FN_111_GLOBALS, callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_112_GLOBALS, callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_113_GLOBALS, callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_67af27440d48, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a5da11d16e5a, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_a5da11d16e5a_step), globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fd31424232ab, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f23483e9a19a, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_451bc42d51ae, step: None, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c77d269a0534, step: None, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_12fe37f9b754, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63317674d302, step: None, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f1a9dd9742c, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e3d42f374098, step: None, globals: FN_145_GLOBALS, callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3bd03aaca2b7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_3bd03aaca2b7_step), globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_863c3b5cc01b, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_863c3b5cc01b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f0bc7227c55, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_8f0bc7227c55_step), globals: FN_148_GLOBALS, callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4bbcad764bb7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4bbcad764bb7_step), globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5370dcb69599, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_5370dcb69599_step), globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1b49964b581e, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3541d3f7f521, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b45a4dffbb10, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_17b3deb46881, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_358dc34d99d0, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f88786f70ec7, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_f88786f70ec7_step), globals: FN_156_GLOBALS, callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_157_GLOBALS, callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_49033e40bb0b, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b55aee4172f6, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ce98f037f97a, step: None, globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_afc5de0ae2c0, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_afc5de0ae2c0_step), globals: FN_184_GLOBALS, callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_96919e74217b, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f93825ff42f2, step: None, globals: FN_205_GLOBALS, callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ae768b44b40e, step: None, globals: FN_206_GLOBALS, callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_adc79bf689eb, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ea4409626d6a, step: None, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c8e4616dfc06, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_789a9f36787d, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_0840d20ef214_step), globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_eed5d39f6ecb, step: None, globals: FN_260_GLOBALS, callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ad234cae205c, step: None, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cd04fd23b282, step: None, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_db645786c741, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_be44db7a9a93, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_be44db7a9a93_step), globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_196f89d3dd73, step: None, globals: FN_273_GLOBALS, callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cd04fd23b282, step: None, globals: FN_274_GLOBALS, callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_723e0b27f8f5, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_e8d055c0121e, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8a93818b885e, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ccb275b3bb84, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_ccb275b3bb84_step), globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_6afc78f65731, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_42a0c42a576c, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_80c729177f83, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_20b4cdc19f6f, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_20b4cdc19f6f_step), globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_c83ded29681a, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_c83ded29681a_step), globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_8a9a7c3c9c87, step: None, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_20f3c4af4e31, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_20f3c4af4e31_step), globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3895981f60b1, step: None, globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_2cb90100e717, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_81dfa39734f2, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_0e242a0a6101, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_c69b0f21e104, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_4c06250276f4, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a378c055f012, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_05e18cf757cb, step: None, globals: FN_371_GLOBALS, callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_43b52f547b0a, step: None, globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_c7ce7478b0d6, step: None, globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_91c64be17182, step: None, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_1227703a1efd, step: None, globals: FN_393_GLOBALS, callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_9221547ff8c1, step: None, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ab460377807f, step: Some(ctb_wasm_sub_85899_99792_9::ChunkFns::f_ab460377807f_step), globals: FN_396_GLOBALS, callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_a5e111494bf6, step: None, globals: FN_398_GLOBALS, callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_94ff7ac27c08, step: None, globals: FN_400_GLOBALS, callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0dbfad11de06, step: None, globals: FN_402_GLOBALS, callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_aeba3fd55110, step: None, globals: FN_403_GLOBALS, callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_33b16f4c237f, step: None, globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_7a87af57aff2, step: None, globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_320de2048b75, step: None, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_2e1bc0ea2fa2, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_2e1bc0ea2fa2_step), globals: FN_430_GLOBALS, callees: FN_430_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_42d02082c55d, step: None, globals: FN_432_GLOBALS, callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_1dfd2d447d8d, step: None, globals: FN_436_GLOBALS, callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_d018894c76ea, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_a8b7481f3a02, step: None, globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_b582a55a6775, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_b582a55a6775_step), globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c27891288671, step: None, globals: FN_443_GLOBALS, callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_f1839448b75b, step: None, globals: FN_454_GLOBALS, callees: FN_454_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_e677dd599593, step: None, globals: FN_465_GLOBALS, callees: FN_465_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ea8e9527d6f7, step: None, globals: FN_468_GLOBALS, callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_7eacdc5611e5, step: Some(ctb_wasm_sub_85899_99792_12::ChunkFns::f_7eacdc5611e5_step), globals: FN_474_GLOBALS, callees: FN_474_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_1cbc5dda1f23, step: Some(ctb_wasm_sub_85899_99792_12::ChunkFns::f_1cbc5dda1f23_step), globals: FN_477_GLOBALS, callees: FN_477_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_510_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_531_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_535_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_537_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_540_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_494cd64e3194, step: None, globals: FN_544_GLOBALS, callees: FN_544_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_adf501fd7ced, step: None, globals: FN_43_GLOBALS, callees: FN_43_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9ebdc246b26f, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_507_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_515_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_525_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_528_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_533_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3016506ff29e, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_04d06a20fb22, step: None, globals: FN_387_GLOBALS, callees: FN_387_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_36ec8dca3a2e, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_36ec8dca3a2e_step), globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c80f0c9f4aff, step: None, globals: FN_257_GLOBALS, callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cfebf1ec7ebd, step: None, globals: FN_258_GLOBALS, callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_5ac996ab1fa8, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_f56bbc17df1f, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_f12144a4acdb, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_102ee4f69e71, step: None, globals: FN_428_GLOBALS, callees: FN_428_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_88f7c6a45398, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_531cb428cdfd, step: None, globals: FN_204_GLOBALS, callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9b294a19f372, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5ea1e25cd530, step: None, globals: FN_227_GLOBALS, callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_deb32ee3b05d, step: None, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a61d2127205a, step: None, globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_d0c080b7bdb2, step: None, globals: FN_382_GLOBALS, callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_72016b625000, step: None, globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5d042f3955db, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_dd326bd32986, step: None, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_1b5a4b3ee4dd, step: None, globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_302a560dd24e, step: None, globals: FN_425_GLOBALS, callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_503_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_530_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_534_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8339532bc289, step: None, globals: FN_200_GLOBALS, callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_79710f45bed5, step: None, globals: FN_415_GLOBALS, callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7670c2866977, step: None, globals: FN_181_GLOBALS, callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_102946209b82, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_102946209b82_step), globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c8b50638867e, step: None, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0a19fc28bed2, step: None, globals: FN_195_GLOBALS, callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ecc15cf6dafc, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07dac6429a40, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_4681c8b92e26, step: None, globals: FN_199_GLOBALS, callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0c8f0acb46f8, step: None, globals: FN_203_GLOBALS, callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bd17cf8c1d6d, step: None, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_619aebf7594c, step: None, globals: FN_238_GLOBALS, callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_06e18e3ee2ac, step: None, globals: FN_239_GLOBALS, callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_6cd958f5a37a, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9f9d3cf839e3, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3518150c1b9e, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_536d38c99ef0, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_020eb786c566, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_3674b1816d48, step: None, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_700cc0ff6f1d, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_367c27ea6383, step: Some(ctb_wasm_sub_85899_99792_9::ChunkFns::f_367c27ea6383_step), globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ff22f5c8fd4d, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_be40be40de36, step: None, globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_110cd55eaa7a, step: None, globals: FN_455_GLOBALS, callees: FN_455_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_ce2b16679f95, step: None, globals: FN_456_GLOBALS, callees: FN_456_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_512_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_545_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_546_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07978c2d51c1, step: None, globals: FN_192_GLOBALS, callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_50f50d9023b5, step: None, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5c1fc1d3a7c5, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ac53e25ffe97, step: None, globals: FN_381_GLOBALS, callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_550_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_65342b9df68a, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_4_GLOBALS, callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b3cea375d804, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f033f11b6e28, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63812f0c342e, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a092cf89e7f0, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a389100af5da, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9e345d67406c, step: None, globals: FN_12_GLOBALS, callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_33_GLOBALS, callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c28a8614cf4c, step: None, globals: FN_40_GLOBALS, callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_df7ae99ccb4e, step: None, globals: FN_41_GLOBALS, callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_57a59ae1d73c, step: None, globals: FN_42_GLOBALS, callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d5a37d12018f, step: None, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544_step), globals: FN_60_GLOBALS, callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_38165b4e9977, step: None, globals: FN_61_GLOBALS, callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab_step), globals: FN_63_GLOBALS, callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b3cea375d804, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_765986c3ab42, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1b7182ea67f6, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_dfa72274294b, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8719118dd87a, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f033f11b6e28, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_63812f0c342e, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_73_GLOBALS, callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fa8f8ae09d49, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_fa8f8ae09d49_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_46cd4afef186, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_46cd4afef186_step), globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2f0187f188b1, step: None, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1d52d09412ed, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6a7120350e86, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bfebf3c39110, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7a999835efd8, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0f40370ab253, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2d37d0151a4b, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2d37d0151a4b_step), globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_64f6ae16f379, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_64f6ae16f379_step), globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8db473972ef2, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_8db473972ef2_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_60b4b51ee9ab_step), globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9f51cd0c4bd5, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f6747987ab99, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9eba63cf7ced, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9eba63cf7ced_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b56c6eb9e6b2, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_b56c6eb9e6b2_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ab73b62d057_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_2cb37c98bd0e_step), globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c679114596bc, step: None, globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ed4d037da3c, step: None, globals: FN_144_GLOBALS, callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ed3f91e23729, step: None, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d5a37d12018f, step: None, globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_d142b945f544_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3928a3ae449e, step: None, globals: FN_169_GLOBALS, callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9389bb02341d, step: None, globals: FN_170_GLOBALS, callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_167e5e154f26, step: None, globals: FN_171_GLOBALS, callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dee4d2c2a7f3, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_dee4d2c2a7f3_step), globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3eeee9cae650, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_37e9724b6bc6, step: None, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_af6e6b4be306, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_755fd49ff3f8, step: None, globals: FN_176_GLOBALS, callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_acffd3f931d9, step: None, globals: FN_179_GLOBALS, callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_04c09b9e4e8d, step: None, globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e0dbb4c25749, step: None, globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_30ccbe40b7ca, step: None, globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07f028410d83, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_1f267af7a814, step: None, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_53f314924573, step: None, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b7d80c9b5096, step: None, globals: FN_198_GLOBALS, callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e3398a772713, step: None, globals: FN_201_GLOBALS, callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_202_GLOBALS, callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e809547ae09e, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2023b3c2910a, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_08c8377fcf43, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8fa8a13185b5, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8926cbb3f89b, step: None, globals: FN_215_GLOBALS, callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b94e7b5712d6, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2e789e4b6941, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_be2793a0cf3d, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b628ba0d8a8a, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_b628ba0d8a8a_step), globals: FN_225_GLOBALS, callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f26a1a69752e, step: None, globals: FN_226_GLOBALS, callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9ff16aba9fb7, step: None, globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_05ca1b50312b, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_05ca1b50312b_step), globals: FN_229_GLOBALS, callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bfcb5566f397, step: None, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_110dbc0ca747, step: None, globals: FN_231_GLOBALS, callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_192b42f39b91, step: None, globals: FN_232_GLOBALS, callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_3951301054cf, step: None, globals: FN_233_GLOBALS, callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_57cef4532dcc, step: None, globals: FN_234_GLOBALS, callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_1edc2f5fef64, step: None, globals: FN_235_GLOBALS, callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9d83e1a2f3b9, step: None, globals: FN_236_GLOBALS, callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f55db4d3b2ec, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_f55db4d3b2ec_step), globals: FN_237_GLOBALS, callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8ab902086435, step: None, globals: FN_240_GLOBALS, callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ed57a825b057, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_ed57a825b057_step), globals: FN_241_GLOBALS, callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bed4f4528c3a, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bed4f4528c3a_step), globals: FN_242_GLOBALS, callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_923b22a31195, step: None, globals: FN_243_GLOBALS, callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_244_GLOBALS, callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c6d7c5850211, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c6d7c5850211_step), globals: FN_245_GLOBALS, callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_a9f78c6a20d1, step: None, globals: FN_246_GLOBALS, callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_e8dfb5dceb95_step), globals: FN_247_GLOBALS, callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_134bec651ac3, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_134bec651ac3_step), globals: FN_248_GLOBALS, callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_587b8ce74919, step: None, globals: FN_249_GLOBALS, callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_250_GLOBALS, callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc0278cf9327, step: None, globals: FN_251_GLOBALS, callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_5adb7b029ff8_step), globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2045b80cdba1, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1_step), globals: FN_254_GLOBALS, callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_38881f8545a1_step), globals: FN_255_GLOBALS, callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_87ade5bad1e2, step: None, globals: FN_256_GLOBALS, callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b3696505904c, step: None, globals: FN_259_GLOBALS, callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e23bb380a6b7, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7a91a463d4c6, step: None, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c1d1f3f34f9d, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c1d1f3f34f9d_step), globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_96fd90c2bc60, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_96fd90c2bc60_step), globals: FN_275_GLOBALS, callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_e1088f2ddcca, step: None, globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_6678894ce4fa, step: None, globals: FN_277_GLOBALS, callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_73eb0b7207e9, step: None, globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d6dccb767068, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_862adaffa1c9, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_92c7f4d59ec7, step: None, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cf73a91c8978, step: None, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_0e5b68203f91, step: None, globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_653f8e493d5c, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_84700a2e8e7e, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_faebe3f3a54b, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_4858055100c5, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_71640988240d, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68_step), globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_624f4c68ca6c, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_624f4c68ca6c_step), globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d92de55d0306, step: None, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_fd08228614ed, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be_step), globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dc04a807032e, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_3dc1ada42e50, step: None, globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d9c9f8270b7d, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_54ef300c235b, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_342697da796f, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_95c123c05a4e, step: None, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_13b7391674cd, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8fd9aa5e91eb, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_51b8db2f2f52, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3706e44a46e0, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_51880c28d0e7, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_facaaf664eb7, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ddf1989c87d3, step: None, globals: FN_340_GLOBALS, callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_09ed45fe95a6, step: None, globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b72fac9e6c53, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_7b7ae0943e02, step: None, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bf21c54646c8, step: None, globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a0eca323df9a, step: None, globals: FN_375_GLOBALS, callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_03084a5de02a, step: None, globals: FN_386_GLOBALS, callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_573be3cb8ece, step: None, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_465786355d6e, step: None, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_2ba8964dd740, step: None, globals: FN_392_GLOBALS, callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_23ef1daf59a8, step: None, globals: FN_399_GLOBALS, callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_7adad165e250, step: None, globals: FN_401_GLOBALS, callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_13ecf901dd51, step: None, globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_e3a9a504bbe9, step: None, globals: FN_412_GLOBALS, callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_8be9a98c2b1e, step: None, globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_db945305a864, step: None, globals: FN_418_GLOBALS, callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_672c77423a30, step: None, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_43b2d76d2f87, step: None, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_495206023c8b, step: None, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ff5c78dfbcb4, step: None, globals: FN_431_GLOBALS, callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_cc20ba712f06, step: None, globals: FN_433_GLOBALS, callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5e1fdf1672b9, step: None, globals: FN_434_GLOBALS, callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ea8c01f38f2c, step: None, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c3eda34473ba, step: None, globals: FN_440_GLOBALS, callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_d59eb513b450, step: None, globals: FN_441_GLOBALS, callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_a90e88f74d5a, step: None, globals: FN_449_GLOBALS, callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_74359a6f2c85, step: None, globals: FN_452_GLOBALS, callees: FN_452_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0655e35bb51a, step: None, globals: FN_469_GLOBALS, callees: FN_469_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_4484e7643202, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_4484e7643202_step), globals: FN_478_GLOBALS, callees: FN_478_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_074b80a60f8b, step: None, globals: FN_479_GLOBALS, callees: FN_479_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0718394f7069, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_0718394f7069_step), globals: FN_480_GLOBALS, callees: FN_480_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_538_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_75730cc396b6, step: None, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ca43eec73f7b, step: None, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2d73c45aa1b0, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_dada9c9b0c26, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_f610a02547cc, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_0714c6d49273, step: None, globals: FN_409_GLOBALS, callees: FN_409_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_2_GLOBALS, callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b114806432b8, step: None, globals: FN_21_GLOBALS, callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_552_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_3_GLOBALS, callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f49caf54cdeb, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_89fe9b71c539, step: None, globals: FN_62_GLOBALS, callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d8fbbc8ebc77, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_beebc4230884, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_beebc4230884_step), globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c70e885f7826, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_c70e885f7826_step), globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_481_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_504_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_524_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_549_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_a706929eb508, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ab4ad25cd8b8, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_bff5e93963b4, step: None, globals: FN_475_GLOBALS, callees: FN_475_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_555_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5c8b97ad7d53, step: None, globals: FN_1_GLOBALS, callees: FN_1_CALLEES },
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
    sig_p_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I64_I32_RET_I32,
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
    (1116720u128, [0x3c, 0x71, 0x96, 0x67, 0x12, 0x34, 0xb0, 0x87, 0xdf, 0x82, 0xaa, 0xe6, 0xa3, 0xc5, 0xcc, 0x32, 0xba, 0xc8, 0x0d, 0xc3, 0x93, 0x4b, 0xa0, 0xaf, 0x26, 0x8a, 0x9f, 0xc2, 0xfd, 0xc5, 0x74, 0x06]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590029560",
    accounting_version: 2u32,
    wasm_sha256: [0xca, 0xe4, 0xaf, 0x0e, 0xa1, 0xd7, 0x7a, 0x5f, 0x23, 0xd3, 0x26, 0x2e, 0x06, 0xce, 0xef, 0xb9, 0x30, 0x71, 0xfa, 0x07, 0x56, 0x30, 0x92, 0xd9, 0x7b, 0xcc, 0x50, 0x39, 0x34, 0x76, 0x35, 0x2a],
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
    let g37: i32 = 0i32;
    let g38: i32 = 0i32;
    let g39: i32 = 0i32;
    let g40: i32 = 256i32;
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
    vm.heap_ptr = g40;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39];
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
            "__shadow_base" => self.vm.globals_i32.get(0usize).copied(),
            "__shadow_limit" => self.vm.globals_i32.get(1usize).copied(),
            "__shadow_sp" => self.vm.globals_i32.get(2usize).copied(),
            "__sl_inited" => self.vm.globals_i32.get(3usize).copied(),
            "__c_0" => self.vm.globals_i32.get(4usize).copied(),
            "__c_1" => self.vm.globals_i32.get(5usize).copied(),
            "__c_2" => self.vm.globals_i32.get(6usize).copied(),
            "__c_3" => self.vm.globals_i32.get(7usize).copied(),
            "__c_4" => self.vm.globals_i32.get(8usize).copied(),
            "__c_5" => self.vm.globals_i32.get(9usize).copied(),
            "__c_6" => self.vm.globals_i32.get(10usize).copied(),
            "__c_7" => self.vm.globals_i32.get(11usize).copied(),
            "__c_8" => self.vm.globals_i32.get(12usize).copied(),
            "__c_9" => self.vm.globals_i32.get(13usize).copied(),
            "__c_10" => self.vm.globals_i32.get(14usize).copied(),
            "__c_11" => self.vm.globals_i32.get(15usize).copied(),
            "__c_12" => self.vm.globals_i32.get(16usize).copied(),
            "__c_13" => self.vm.globals_i32.get(17usize).copied(),
            "__c_14" => self.vm.globals_i32.get(18usize).copied(),
            "__c_15" => self.vm.globals_i32.get(19usize).copied(),
            "__c_16" => self.vm.globals_i32.get(20usize).copied(),
            "__c_17" => self.vm.globals_i32.get(21usize).copied(),
            "__c_18" => self.vm.globals_i32.get(22usize).copied(),
            "__c_19" => self.vm.globals_i32.get(23usize).copied(),
            "__c_20" => self.vm.globals_i32.get(24usize).copied(),
            "__c_21" => self.vm.globals_i32.get(25usize).copied(),
            "__c_22" => self.vm.globals_i32.get(26usize).copied(),
            "__c_23" => self.vm.globals_i32.get(27usize).copied(),
            "__c_24" => self.vm.globals_i32.get(28usize).copied(),
            "__c_25" => self.vm.globals_i32.get(29usize).copied(),
            "__c_26" => self.vm.globals_i32.get(30usize).copied(),
            "__c_27" => self.vm.globals_i32.get(31usize).copied(),
            "__c_28" => self.vm.globals_i32.get(32usize).copied(),
            "__c_29" => self.vm.globals_i32.get(33usize).copied(),
            "__c_30" => self.vm.globals_i32.get(34usize).copied(),
            "__c_31" => self.vm.globals_i32.get(35usize).copied(),
            "__c_32" => self.vm.globals_i32.get(36usize).copied(),
            "__c_33" => self.vm.globals_i32.get(37usize).copied(),
            "__c_34" => self.vm.globals_i32.get(38usize).copied(),
            "__c_35" => self.vm.globals_i32.get(39usize).copied(),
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

