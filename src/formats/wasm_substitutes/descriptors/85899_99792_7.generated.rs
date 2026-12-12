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

//! Generated native Rust WebAssembly substitute descriptors `85899_99792_7`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 2usize, 1usize];
const FN_0_CALLEES: &[usize] = &[180usize];
const FN_1_GLOBALS: &[usize] = &[3usize, 2usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 49usize, 50usize, 51usize, 52usize, 53usize, 54usize, 55usize, 56usize, 57usize, 58usize, 59usize, 60usize, 61usize, 62usize, 63usize, 64usize, 65usize, 66usize, 67usize, 68usize, 69usize, 70usize, 71usize, 72usize, 73usize, 74usize, 75usize, 76usize, 77usize, 78usize, 79usize, 80usize, 81usize, 82usize, 83usize, 84usize, 85usize, 86usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 93usize, 94usize, 95usize, 96usize, 97usize, 98usize, 99usize, 100usize, 101usize, 102usize, 103usize, 104usize, 105usize, 106usize, 107usize, 108usize, 109usize, 110usize, 111usize, 112usize, 113usize, 114usize, 115usize, 116usize, 117usize, 118usize, 119usize, 120usize, 121usize, 122usize, 123usize, 124usize, 125usize, 126usize, 127usize, 128usize, 129usize, 130usize, 131usize, 132usize, 133usize, 134usize, 135usize, 136usize, 137usize, 138usize, 139usize, 140usize, 141usize, 142usize, 143usize, 144usize, 145usize, 146usize, 147usize, 148usize, 149usize, 150usize, 151usize, 152usize, 153usize, 154usize, 155usize, 156usize, 157usize, 158usize, 159usize, 160usize, 161usize, 162usize, 163usize, 164usize, 165usize, 166usize, 167usize, 168usize, 169usize, 170usize, 171usize, 172usize, 173usize, 174usize, 175usize, 176usize, 177usize, 178usize, 179usize, 180usize, 181usize, 182usize, 183usize, 184usize, 185usize, 186usize, 187usize, 188usize, 189usize, 190usize, 191usize, 192usize, 193usize, 194usize, 195usize, 196usize, 197usize, 198usize, 199usize, 200usize, 201usize, 202usize, 203usize, 204usize, 205usize, 206usize, 207usize, 208usize, 209usize, 210usize, 211usize, 212usize, 213usize, 214usize, 215usize, 216usize, 217usize, 218usize, 219usize, 220usize, 221usize, 222usize, 223usize, 224usize, 225usize, 226usize, 227usize, 228usize, 229usize, 230usize, 231usize, 232usize, 233usize, 234usize, 235usize, 236usize, 237usize, 238usize, 239usize, 240usize, 241usize, 242usize, 243usize, 244usize, 245usize, 246usize, 247usize, 248usize, 249usize, 250usize, 251usize, 252usize, 253usize, 254usize, 255usize, 256usize, 257usize, 258usize, 259usize, 260usize, 261usize, 262usize, 263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 269usize, 270usize, 271usize, 272usize, 273usize, 274usize, 275usize, 276usize, 277usize, 278usize, 279usize, 280usize, 281usize, 282usize, 283usize, 284usize, 285usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 292usize, 293usize, 294usize, 295usize, 296usize, 297usize, 298usize, 299usize, 300usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 311usize, 312usize, 313usize, 314usize, 315usize, 316usize, 317usize, 318usize, 319usize, 320usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 327usize, 328usize, 329usize, 330usize, 331usize, 332usize, 333usize, 334usize, 335usize, 336usize, 337usize, 338usize, 339usize, 340usize, 341usize, 342usize, 343usize, 344usize, 345usize, 346usize, 347usize, 348usize, 349usize, 350usize, 351usize, 352usize, 353usize, 354usize, 355usize, 356usize, 357usize, 358usize, 359usize, 360usize, 361usize, 362usize, 363usize, 364usize, 365usize, 366usize, 367usize, 368usize, 369usize, 370usize, 371usize, 372usize, 373usize, 374usize, 375usize, 376usize, 377usize, 378usize, 379usize, 380usize, 381usize, 382usize, 383usize, 384usize, 385usize, 386usize, 387usize, 388usize, 389usize, 390usize, 391usize, 392usize, 393usize, 394usize, 395usize, 396usize];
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
const FN_208_GLOBALS: &[usize] = &[2usize, 209usize, 215usize, 50usize, 53usize, 56usize, 58usize, 63usize, 64usize, 66usize, 67usize, 379usize, 77usize, 79usize, 83usize, 98usize, 99usize, 105usize, 106usize, 124usize, 125usize, 127usize, 146usize, 147usize, 172usize, 178usize, 200usize, 270usize];
const FN_208_CALLEES: &[usize] = &[0usize, 60usize];
const FN_209_GLOBALS: &[usize] = &[2usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_GLOBALS: &[usize] = &[2usize, 146usize, 148usize, 172usize, 208usize];
const FN_210_CALLEES: &[usize] = &[0usize, 60usize];
const FN_211_GLOBALS: &[usize] = &[2usize, 286usize, 320usize, 351usize, 356usize, 365usize];
const FN_211_CALLEES: &[usize] = &[0usize, 60usize];
const FN_212_GLOBALS: &[usize] = &[2usize, 252usize, 269usize, 282usize, 285usize, 323usize, 346usize, 358usize, 364usize, 368usize, 373usize, 57usize, 62usize, 202usize, 53usize];
const FN_212_CALLEES: &[usize] = &[0usize, 60usize];
const FN_213_GLOBALS: &[usize] = &[2usize];
const FN_213_CALLEES: &[usize] = &[0usize];
const FN_214_GLOBALS: &[usize] = &[2usize];
const FN_214_CALLEES: &[usize] = &[0usize, 178usize, 179usize, 175usize];
const FN_215_GLOBALS: &[usize] = &[2usize, 36usize, 32usize, 33usize];
const FN_215_CALLEES: &[usize] = &[0usize, 60usize];
const FN_216_GLOBALS: &[usize] = &[2usize, 38usize];
const FN_216_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 1usize, 27usize, 60usize];
const FN_217_GLOBALS: &[usize] = &[2usize, 49usize, 37usize];
const FN_217_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize, 1usize, 8usize];
const FN_218_GLOBALS: &[usize] = &[2usize, 49usize, 8usize, 37usize, 38usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 180usize, 3usize, 2usize, 13usize, 4usize, 182usize];
const FN_219_GLOBALS: &[usize] = &[2usize, 49usize, 37usize, 38usize];
const FN_219_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 3usize, 2usize, 13usize, 4usize, 182usize];
const FN_220_GLOBALS: &[usize] = &[2usize, 49usize, 37usize];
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
const FN_227_GLOBALS: &[usize] = &[2usize, 38usize, 49usize, 37usize, 36usize];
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
const FN_266_GLOBALS: &[usize] = &[2usize, 386usize, 387usize];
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
const FN_275_GLOBALS: &[usize] = &[2usize, 384usize];
const FN_275_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 113usize];
const FN_276_GLOBALS: &[usize] = &[2usize, 386usize, 387usize];
const FN_276_CALLEES: &[usize] = &[0usize, 72usize, 5usize, 3usize];
const FN_277_GLOBALS: &[usize] = &[2usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 178usize, 179usize, 175usize];
const FN_278_GLOBALS: &[usize] = &[2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 180usize, 4usize, 5usize, 2usize, 182usize];
const FN_279_GLOBALS: &[usize] = &[2usize, 117usize, 49usize, 118usize];
const FN_279_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 3usize, 183usize, 182usize];
const FN_280_GLOBALS: &[usize] = &[2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 180usize, 120usize];
const FN_281_GLOBALS: &[usize] = &[2usize, 117usize];
const FN_281_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_282_GLOBALS: &[usize] = &[2usize, 43usize, 44usize];
const FN_282_CALLEES: &[usize] = &[0usize, 60usize];
const FN_283_GLOBALS: &[usize] = &[2usize, 46usize, 47usize];
const FN_283_CALLEES: &[usize] = &[0usize, 60usize];
const FN_284_GLOBALS: &[usize] = &[2usize, 43usize, 44usize, 46usize, 47usize, 49usize, 270usize];
const FN_284_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_285_GLOBALS: &[usize] = &[2usize];
const FN_285_CALLEES: &[usize] = &[0usize, 2usize, 13usize, 180usize];
const FN_286_GLOBALS: &[usize] = &[2usize];
const FN_286_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 180usize, 4usize, 5usize, 2usize, 182usize, 1usize, 175usize, 12usize, 111usize, 107usize];
const FN_287_GLOBALS: &[usize] = &[2usize, 53usize, 55usize, 57usize, 54usize, 270usize, 49usize];
const FN_287_CALLEES: &[usize] = &[0usize, 180usize, 180usize, 120usize, 0usize, 183usize, 4usize, 13usize, 3usize, 182usize];
const FN_288_GLOBALS: &[usize] = &[2usize, 53usize, 49usize, 54usize];
const FN_288_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_289_GLOBALS: &[usize] = &[2usize, 384usize, 389usize];
const FN_289_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 5usize];
const FN_290_GLOBALS: &[usize] = &[2usize, 53usize, 55usize, 67usize, 49usize, 54usize];
const FN_290_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_291_GLOBALS: &[usize] = &[2usize];
const FN_291_CALLEES: &[usize] = &[0usize, 4usize, 74usize];
const FN_292_GLOBALS: &[usize] = &[2usize, 384usize];
const FN_292_CALLEES: &[usize] = &[0usize, 60usize, 77usize];
const FN_293_GLOBALS: &[usize] = &[2usize, 203usize, 49usize, 270usize, 37usize, 178usize];
const FN_293_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 180usize, 120usize, 72usize, 113usize];
const FN_294_GLOBALS: &[usize] = &[2usize, 214usize];
const FN_294_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 129usize];
const FN_295_GLOBALS: &[usize] = &[2usize, 223usize, 252usize, 234usize, 271usize, 248usize, 254usize, 255usize, 261usize, 230usize, 231usize];
const FN_295_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize];
const FN_296_GLOBALS: &[usize] = &[2usize, 384usize, 209usize, 215usize];
const FN_296_CALLEES: &[usize] = &[0usize, 60usize];
const FN_297_GLOBALS: &[usize] = &[2usize, 384usize, 53usize, 60usize, 49usize, 270usize, 37usize, 38usize, 43usize, 44usize, 46usize, 47usize];
const FN_297_CALLEES: &[usize] = &[0usize, 60usize, 0usize, 180usize, 0usize, 2usize, 183usize];
const FN_298_GLOBALS: &[usize] = &[2usize];
const FN_298_CALLEES: &[usize] = &[0usize, 4usize, 75usize];
const FN_299_GLOBALS: &[usize] = &[2usize, 214usize, 124usize, 125usize, 215usize];
const FN_299_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_300_GLOBALS: &[usize] = &[2usize, 384usize];
const FN_300_CALLEES: &[usize] = &[0usize, 60usize, 76usize];
const FN_301_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 43usize, 44usize, 46usize, 47usize, 37usize, 38usize, 60usize, 61usize, 53usize, 54usize, 384usize, 28usize];
const FN_301_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 2usize, 0usize, 105usize, 62usize, 106usize];
const FN_302_GLOBALS: &[usize] = &[2usize];
const FN_302_CALLEES: &[usize] = &[0usize, 12usize, 180usize, 186usize];
const FN_303_GLOBALS: &[usize] = &[2usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 49usize];
const FN_303_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_304_GLOBALS: &[usize] = &[2usize, 60usize, 49usize, 61usize];
const FN_304_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_305_GLOBALS: &[usize] = &[2usize, 57usize];
const FN_305_CALLEES: &[usize] = &[0usize, 4usize, 183usize, 7usize, 72usize, 180usize, 4usize, 2usize, 5usize, 2usize, 182usize];
const FN_306_GLOBALS: &[usize] = &[2usize, 49usize, 37usize, 38usize];
const FN_306_CALLEES: &[usize] = &[0usize, 13usize, 60usize, 3usize, 182usize];
const FN_307_GLOBALS: &[usize] = &[2usize, 60usize, 55usize, 49usize, 56usize, 384usize, 61usize, 270usize];
const FN_307_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 120usize, 180usize, 62usize, 13usize, 3usize, 182usize];
const FN_308_GLOBALS: &[usize] = &[2usize, 49usize, 270usize];
const FN_308_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_309_GLOBALS: &[usize] = &[2usize, 394usize, 395usize, 396usize];
const FN_309_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_310_GLOBALS: &[usize] = &[2usize];
const FN_310_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 144usize, 2usize, 4usize, 146usize, 119usize, 182usize];
const FN_311_GLOBALS: &[usize] = &[2usize];
const FN_311_CALLEES: &[usize] = &[0usize, 184usize, 180usize];
const FN_312_GLOBALS: &[usize] = &[2usize];
const FN_312_CALLEES: &[usize] = &[0usize, 180usize, 170usize];
const FN_313_GLOBALS: &[usize] = &[2usize, 385usize];
const FN_313_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 182usize];
const FN_314_GLOBALS: &[usize] = &[2usize, 37usize, 49usize, 178usize, 270usize, 162usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 183usize, 3usize, 182usize];
const FN_315_GLOBALS: &[usize] = &[2usize, 49usize, 270usize];
const FN_315_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_316_GLOBALS: &[usize] = &[2usize];
const FN_316_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 110usize];
const FN_317_GLOBALS: &[usize] = &[2usize];
const FN_317_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 13usize, 4usize, 3usize, 182usize, 1usize];
const FN_318_GLOBALS: &[usize] = &[2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 180usize, 64usize, 84usize, 186usize, 120usize, 65usize, 122usize, 0usize];
const FN_319_GLOBALS: &[usize] = &[2usize, 219usize, 203usize, 162usize, 83usize];
const FN_319_CALLEES: &[usize] = &[0usize, 180usize, 120usize, 0usize, 183usize, 120usize, 72usize];
const FN_320_GLOBALS: &[usize] = &[2usize, 219usize, 179usize, 37usize, 49usize, 178usize, 162usize, 180usize, 83usize, 57usize];
const FN_320_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 73usize, 183usize, 182usize, 120usize, 180usize, 0usize, 4usize, 120usize];
const FN_321_GLOBALS: &[usize] = &[2usize, 384usize, 49usize, 270usize, 178usize, 202usize, 43usize, 44usize, 46usize, 47usize, 60usize, 53usize, 55usize, 67usize, 77usize];
const FN_321_CALLEES: &[usize] = &[0usize, 117usize, 180usize, 13usize, 0usize, 60usize, 3usize, 116usize, 0usize, 175usize, 4usize, 3usize, 13usize, 4usize, 1usize, 182usize];
const FN_322_GLOBALS: &[usize] = &[2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 121usize, 176usize, 180usize, 2usize];
const FN_323_GLOBALS: &[usize] = &[2usize, 219usize, 179usize, 162usize, 180usize, 77usize, 78usize, 79usize];
const FN_323_CALLEES: &[usize] = &[0usize, 180usize, 13usize, 3usize, 4usize, 182usize, 120usize, 0usize, 183usize, 180usize, 120usize, 72usize];
const FN_324_GLOBALS: &[usize] = &[2usize, 219usize, 162usize, 77usize, 78usize, 179usize, 180usize, 79usize];
const FN_324_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 180usize, 1usize, 4usize, 182usize, 120usize, 0usize, 183usize, 120usize, 72usize, 180usize, 14usize];
const FN_325_GLOBALS: &[usize] = &[2usize, 208usize];
const FN_325_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 0usize];
const FN_326_GLOBALS: &[usize] = &[2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 180usize];
const FN_327_GLOBALS: &[usize] = &[2usize, 146usize, 172usize];
const FN_327_CALLEES: &[usize] = &[0usize, 0usize, 180usize, 13usize, 73usize, 3usize, 182usize];
const FN_328_GLOBALS: &[usize] = &[2usize, 148usize, 177usize];
const FN_328_CALLEES: &[usize] = &[0usize, 113usize, 121usize, 175usize, 180usize, 0usize, 183usize, 73usize, 0usize, 0usize];
const FN_329_GLOBALS: &[usize] = &[2usize];
const FN_329_CALLEES: &[usize] = &[0usize, 183usize, 180usize, 72usize, 13usize, 3usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_330_GLOBALS: &[usize] = &[2usize, 385usize];
const FN_330_CALLEES: &[usize] = &[0usize, 13usize, 72usize, 3usize, 180usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_331_GLOBALS: &[usize] = &[2usize, 173usize, 133usize, 176usize, 271usize];
const FN_331_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 124usize, 72usize, 113usize, 121usize, 175usize, 138usize, 2usize, 133usize, 125usize, 0usize, 60usize];
const FN_332_GLOBALS: &[usize] = &[2usize, 173usize, 133usize, 176usize];
const FN_332_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 180usize, 113usize, 3usize, 124usize, 113usize, 15usize, 175usize];
const FN_333_GLOBALS: &[usize] = &[2usize];
const FN_333_CALLEES: &[usize] = &[0usize, 180usize, 6usize];
const FN_334_GLOBALS: &[usize] = &[2usize, 214usize, 215usize];
const FN_334_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 13usize];
const FN_335_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 37usize, 28usize, 60usize, 61usize, 384usize, 214usize, 53usize, 215usize, 54usize, 391usize, 386usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 3usize, 74usize, 72usize, 0usize, 175usize, 4usize, 62usize, 75usize, 113usize, 1usize, 5usize, 2usize, 182usize];
const FN_336_GLOBALS: &[usize] = &[2usize];
const FN_336_CALLEES: &[usize] = &[0usize, 148usize, 180usize, 0usize];
const FN_337_GLOBALS: &[usize] = &[2usize];
const FN_337_CALLEES: &[usize] = &[0usize, 10usize, 150usize];
const FN_338_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 37usize, 38usize, 28usize, 29usize, 60usize, 61usize, 384usize, 391usize, 386usize];
const FN_338_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 74usize, 62usize, 75usize, 72usize, 113usize, 5usize, 2usize];
const FN_339_GLOBALS: &[usize] = &[2usize, 219usize, 179usize, 37usize, 49usize, 178usize, 162usize, 180usize];
const FN_339_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 73usize, 183usize, 182usize, 137usize, 64usize, 84usize, 180usize, 186usize, 120usize, 12usize, 65usize, 180usize, 71usize];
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
const FN_345_GLOBALS: &[usize] = &[2usize, 57usize, 218usize, 203usize, 37usize, 49usize, 178usize, 270usize];
const FN_345_CALLEES: &[usize] = &[0usize, 102usize, 64usize, 180usize, 73usize, 13usize, 3usize, 183usize, 182usize, 7usize, 5usize, 130usize];
const FN_346_GLOBALS: &[usize] = &[2usize];
const FN_346_CALLEES: &[usize] = &[0usize, 136usize, 127usize, 180usize, 64usize, 9usize];
const FN_347_GLOBALS: &[usize] = &[2usize, 172usize];
const FN_347_CALLEES: &[usize] = &[0usize, 73usize, 180usize, 0usize, 72usize, 113usize, 122usize, 175usize, 142usize, 118usize];
const FN_348_GLOBALS: &[usize] = &[2usize, 136usize];
const FN_348_CALLEES: &[usize] = &[0usize, 3usize, 180usize, 72usize, 113usize, 122usize, 175usize, 142usize, 118usize];
const FN_349_GLOBALS: &[usize] = &[2usize, 134usize];
const FN_349_CALLEES: &[usize] = &[0usize, 73usize, 3usize, 180usize, 72usize, 113usize, 122usize, 175usize, 119usize, 111usize];
const FN_350_GLOBALS: &[usize] = &[2usize, 148usize];
const FN_350_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 72usize, 113usize, 11usize];
const FN_351_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 384usize, 53usize, 54usize];
const FN_351_CALLEES: &[usize] = &[0usize, 117usize, 180usize, 13usize, 0usize, 60usize, 3usize, 116usize, 72usize, 112usize, 2usize, 175usize, 11usize, 4usize, 182usize];
const FN_352_GLOBALS: &[usize] = &[2usize, 270usize, 49usize, 384usize, 55usize];
const FN_352_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 3usize, 62usize, 182usize];
const FN_353_GLOBALS: &[usize] = &[2usize, 146usize, 155usize, 172usize, 189usize, 200usize, 207usize, 208usize, 223usize, 252usize, 234usize, 271usize, 237usize, 248usize, 254usize, 255usize, 261usize, 230usize, 231usize];
const FN_353_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 180usize, 121usize, 176usize, 0usize, 60usize, 132usize, 127usize, 140usize, 141usize, 113usize, 13usize, 175usize, 14usize];
const FN_354_GLOBALS: &[usize] = &[2usize, 49usize];
const FN_354_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_355_GLOBALS: &[usize] = &[2usize, 49usize, 55usize, 56usize];
const FN_355_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_356_GLOBALS: &[usize] = &[2usize, 384usize, 55usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 180usize, 0usize, 62usize, 60usize, 0usize];
const FN_357_GLOBALS: &[usize] = &[2usize];
const FN_357_CALLEES: &[usize] = &[0usize, 0usize, 180usize, 0usize];
const FN_358_GLOBALS: &[usize] = &[2usize, 178usize];
const FN_358_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 60usize, 76usize, 180usize, 121usize, 176usize, 127usize, 140usize, 141usize, 128usize, 113usize, 2usize];
const FN_359_GLOBALS: &[usize] = &[2usize, 147usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 72usize, 163usize, 3usize, 182usize];
const FN_360_GLOBALS: &[usize] = &[2usize, 173usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 180usize, 124usize, 72usize, 113usize, 122usize, 175usize, 0usize, 163usize, 3usize, 182usize];
const FN_361_GLOBALS: &[usize] = &[2usize, 172usize, 146usize, 173usize];
const FN_361_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 123usize, 113usize, 113usize, 73usize, 0usize, 72usize, 122usize, 175usize, 0usize, 183usize, 124usize, 163usize, 3usize, 182usize];
const FN_362_GLOBALS: &[usize] = &[2usize, 53usize];
const FN_362_CALLEES: &[usize] = &[0usize, 128usize, 175usize, 180usize, 176usize, 139usize, 65usize, 120usize, 136usize, 2usize, 133usize, 132usize, 134usize, 0usize, 183usize, 6usize];
const FN_363_GLOBALS: &[usize] = &[2usize];
const FN_363_CALLEES: &[usize] = &[0usize, 112usize, 180usize, 120usize, 126usize, 149usize, 176usize, 113usize, 15usize, 0usize];
const FN_364_GLOBALS: &[usize] = &[2usize, 148usize, 177usize];
const FN_364_CALLEES: &[usize] = &[0usize, 112usize, 180usize, 120usize, 121usize, 175usize, 176usize, 0usize, 60usize, 113usize, 180usize, 126usize, 149usize, 2usize, 15usize, 0usize];
const FN_365_GLOBALS: &[usize] = &[2usize, 357usize, 51usize, 52usize, 146usize, 155usize, 172usize, 189usize, 200usize, 207usize, 208usize];
const FN_365_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 4usize, 180usize, 183usize, 116usize, 72usize, 122usize, 175usize, 127usize, 11usize, 121usize, 60usize, 132usize, 117usize, 2usize];
const FN_366_GLOBALS: &[usize] = &[2usize, 203usize];
const FN_366_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 180usize, 120usize, 0usize, 183usize, 72usize, 2usize, 4usize, 13usize, 3usize, 13usize, 4usize, 182usize, 12usize, 138usize];
const FN_367_GLOBALS: &[usize] = &[2usize, 395usize, 396usize];
const FN_367_CALLEES: &[usize] = &[0usize, 180usize, 3usize, 5usize, 163usize, 0usize];
const FN_368_GLOBALS: &[usize] = &[2usize];
const FN_368_CALLEES: &[usize] = &[0usize, 1usize, 175usize];
const FN_369_GLOBALS: &[usize] = &[2usize, 136usize];
const FN_369_CALLEES: &[usize] = &[0usize, 73usize, 3usize, 180usize, 72usize, 113usize, 122usize, 175usize, 142usize, 152usize];
const FN_370_GLOBALS: &[usize] = &[2usize, 394usize, 148usize, 145usize, 170usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 180usize, 5usize, 151usize, 0usize, 113usize, 1usize, 135usize];
const FN_371_GLOBALS: &[usize] = &[2usize, 218usize, 203usize, 37usize, 49usize, 178usize, 270usize];
const FN_371_CALLEES: &[usize] = &[0usize, 73usize, 13usize, 3usize, 183usize, 4usize, 182usize];
const FN_372_GLOBALS: &[usize] = &[2usize];
const FN_372_CALLEES: &[usize] = &[0usize, 113usize, 180usize, 180usize, 120usize, 147usize, 27usize, 4usize, 163usize];
const FN_373_GLOBALS: &[usize] = &[2usize];
const FN_373_CALLEES: &[usize] = &[0usize, 180usize];
const FN_374_GLOBALS: &[usize] = &[2usize];
const FN_374_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 27usize, 180usize, 5usize, 182usize];
const FN_375_GLOBALS: &[usize] = &[2usize];
const FN_375_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 175usize, 12usize, 180usize, 3usize, 182usize];
const FN_376_GLOBALS: &[usize] = &[2usize, 95usize, 77usize, 100usize, 97usize, 78usize, 57usize, 96usize];
const FN_376_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 13usize, 4usize, 7usize, 72usize, 5usize, 2usize, 182usize, 3usize];
const FN_377_GLOBALS: &[usize] = &[2usize, 95usize, 77usize, 100usize, 97usize, 53usize, 55usize, 57usize, 56usize, 54usize, 96usize, 78usize];
const FN_377_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 180usize, 174usize, 175usize, 27usize, 4usize, 73usize, 112usize, 102usize, 4usize, 182usize];
const FN_378_GLOBALS: &[usize] = &[2usize, 57usize];
const FN_378_CALLEES: &[usize] = &[0usize, 13usize, 112usize, 102usize, 123usize, 3usize, 182usize, 187usize, 180usize, 4usize, 113usize];
const FN_379_GLOBALS: &[usize] = &[2usize, 49usize, 270usize];
const FN_379_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 72usize];
const FN_380_GLOBALS: &[usize] = &[2usize, 83usize];
const FN_380_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 17usize];
const FN_381_GLOBALS: &[usize] = &[2usize, 347usize, 348usize, 368usize, 369usize, 55usize, 56usize, 366usize, 77usize, 78usize, 367usize, 373usize, 60usize];
const FN_381_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 0usize, 3usize, 17usize];
const FN_382_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 43usize, 44usize, 46usize, 47usize, 37usize, 38usize, 60usize, 61usize, 53usize, 54usize, 242usize, 271usize, 273usize, 161usize, 367usize, 373usize, 250usize, 258usize, 264usize, 228usize, 233usize, 83usize];
const FN_382_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 17usize, 72usize, 163usize, 3usize, 3usize, 4usize, 182usize];
const FN_383_GLOBALS: &[usize] = &[2usize, 230usize, 231usize, 83usize, 60usize, 234usize, 248usize, 254usize, 255usize, 261usize, 101usize];
const FN_383_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 18usize, 3usize, 3usize];
const FN_384_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 43usize, 44usize, 46usize, 47usize, 60usize, 61usize, 53usize, 54usize, 37usize, 38usize, 234usize, 62usize, 236usize, 235usize, 271usize, 272usize, 230usize, 231usize, 254usize, 248usize, 249usize, 255usize, 256usize, 261usize, 262usize];
const FN_384_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 1usize, 0usize, 18usize, 3usize, 8usize, 3usize];
const FN_385_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 43usize, 44usize, 46usize, 47usize, 37usize, 38usize, 60usize, 61usize, 53usize, 54usize, 384usize, 230usize, 231usize, 83usize, 234usize, 248usize, 255usize, 261usize, 254usize, 28usize];
const FN_385_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 105usize, 17usize, 3usize, 62usize, 106usize, 182usize];
const FN_386_GLOBALS: &[usize] = &[2usize, 234usize, 60usize, 62usize, 236usize, 237usize, 238usize];
const FN_386_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 18usize, 3usize, 3usize, 2usize, 0usize, 13usize, 13usize, 4usize, 182usize];
const FN_387_GLOBALS: &[usize] = &[2usize, 224usize, 252usize, 253usize, 223usize, 83usize, 225usize, 226usize, 227usize, 228usize, 60usize];
const FN_387_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 183usize, 0usize, 13usize, 16usize, 153usize, 13usize, 3usize, 3usize, 17usize, 7usize, 5usize, 6usize, 182usize];
const FN_388_GLOBALS: &[usize] = &[2usize];
const FN_388_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 180usize, 3usize, 182usize];
const FN_389_GLOBALS: &[usize] = &[2usize, 223usize, 252usize, 83usize, 225usize, 226usize, 227usize];
const FN_389_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 183usize, 1usize, 2usize, 16usize, 0usize, 13usize, 163usize, 19usize, 7usize, 112usize, 113usize, 155usize, 6usize, 5usize];
const FN_390_GLOBALS: &[usize] = &[2usize, 230usize, 231usize, 102usize, 234usize, 248usize, 254usize, 255usize, 261usize, 101usize];
const FN_390_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 13usize, 3usize, 13usize, 4usize, 182usize];
const FN_391_GLOBALS: &[usize] = &[2usize, 252usize, 223usize, 225usize, 83usize, 253usize, 224usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 180usize, 4usize, 4usize, 182usize];
const FN_392_GLOBALS: &[usize] = &[2usize];
const FN_392_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 180usize, 174usize, 175usize, 2usize, 1usize, 182usize];
const FN_393_GLOBALS: &[usize] = &[2usize, 226usize, 227usize];
const FN_393_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 180usize, 0usize, 183usize, 0usize, 13usize, 16usize, 153usize, 111usize, 28usize, 110usize, 3usize, 4usize, 182usize];
const FN_394_GLOBALS: &[usize] = &[2usize, 208usize, 146usize, 136usize, 271usize];
const FN_394_CALLEES: &[usize] = &[0usize, 153usize, 140usize, 180usize, 13usize, 29usize, 73usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 5usize, 125usize, 60usize, 131usize, 5usize, 3usize, 4usize, 28usize, 112usize, 4usize, 3usize, 182usize, 1usize, 158usize, 118usize, 141usize];
const FN_395_GLOBALS: &[usize] = &[2usize, 136usize, 208usize];
const FN_395_CALLEES: &[usize] = &[0usize, 3usize, 180usize, 73usize, 0usize, 72usize, 113usize, 122usize, 175usize, 16usize];
const FN_396_GLOBALS: &[usize] = &[2usize];
const FN_396_CALLEES: &[usize] = &[0usize, 112usize];
const FN_397_GLOBALS: &[usize] = &[2usize];
const FN_397_CALLEES: &[usize] = &[0usize, 156usize, 180usize, 18usize, 164usize, 19usize, 162usize, 20usize];
const FN_398_GLOBALS: &[usize] = &[2usize, 351usize, 384usize, 309usize, 310usize, 124usize, 63usize, 173usize, 133usize, 176usize, 208usize, 214usize, 215usize, 98usize, 77usize, 79usize, 78usize, 99usize, 125usize];
const FN_398_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 30usize, 2usize, 180usize, 60usize, 77usize, 31usize, 182usize, 3usize, 72usize, 113usize, 73usize, 0usize, 122usize, 175usize, 176usize, 132usize, 134usize, 0usize, 183usize, 4usize, 121usize, 28usize, 110usize];
const FN_399_GLOBALS: &[usize] = &[2usize, 223usize, 83usize, 234usize, 102usize, 347usize, 60usize, 61usize, 236usize, 242usize, 233usize, 243usize, 235usize, 224usize];
const FN_399_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 180usize, 112usize, 4usize, 66usize, 182usize];
const FN_400_GLOBALS: &[usize] = &[2usize];
const FN_400_CALLEES: &[usize] = &[0usize, 111usize];
const FN_401_GLOBALS: &[usize] = &[2usize];
const FN_401_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 3usize, 27usize, 4usize, 28usize, 4usize, 182usize, 1usize, 30usize, 14usize, 111usize, 115usize, 145usize, 31usize, 2usize, 0usize, 163usize];
const FN_402_GLOBALS: &[usize] = &[2usize];
const FN_402_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 118usize, 116usize, 3usize, 182usize, 180usize];
const FN_403_GLOBALS: &[usize] = &[2usize];
const FN_403_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 116usize, 157usize, 4usize, 182usize];
const FN_404_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 348usize, 43usize, 44usize, 46usize, 47usize, 60usize, 61usize, 53usize, 54usize, 37usize, 38usize];
const FN_404_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize];
const FN_405_GLOBALS: &[usize] = &[2usize, 271usize, 272usize, 234usize, 101usize, 102usize, 235usize];
const FN_405_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize, 2usize, 3usize, 118usize, 7usize, 5usize, 115usize, 182usize, 13usize, 3usize, 66usize, 4usize, 13usize, 67usize];
const FN_406_GLOBALS: &[usize] = &[2usize, 271usize];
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
const FN_415_GLOBALS: &[usize] = &[2usize, 270usize, 49usize];
const FN_415_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize];
const FN_416_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 37usize, 38usize, 43usize, 44usize, 46usize, 47usize, 53usize, 54usize, 60usize, 61usize, 234usize, 235usize];
const FN_416_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 0usize, 60usize, 1usize, 2usize, 0usize, 13usize, 4usize, 155usize, 182usize];
const FN_417_GLOBALS: &[usize] = &[2usize];
const FN_417_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 180usize, 118usize, 4usize, 182usize, 141usize];
const FN_418_GLOBALS: &[usize] = &[2usize];
const FN_418_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 30usize, 13usize, 31usize, 180usize, 27usize, 3usize, 182usize, 111usize, 2usize, 4usize, 8usize];
const FN_419_GLOBALS: &[usize] = &[2usize];
const FN_419_CALLEES: &[usize] = &[0usize, 160usize, 27usize, 180usize, 13usize, 3usize, 30usize, 14usize, 0usize, 2usize, 0usize, 31usize, 111usize, 182usize];
const FN_420_GLOBALS: &[usize] = &[2usize];
const FN_420_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 111usize];
const FN_421_GLOBALS: &[usize] = &[2usize];
const FN_421_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 112usize, 111usize, 0usize];
const FN_422_GLOBALS: &[usize] = &[2usize, 252usize, 83usize, 234usize, 102usize, 347usize, 236usize, 242usize, 233usize, 243usize, 235usize, 253usize];
const FN_422_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 180usize, 67usize, 4usize, 66usize, 182usize];
const FN_423_GLOBALS: &[usize] = &[2usize, 252usize, 83usize, 226usize, 228usize, 227usize, 234usize, 102usize, 347usize, 236usize, 282usize, 242usize, 233usize, 243usize, 284usize, 57usize, 370usize, 349usize, 350usize, 283usize, 235usize, 253usize];
const FN_423_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 180usize, 4usize, 4usize, 67usize, 66usize, 182usize];
const FN_424_GLOBALS: &[usize] = &[2usize, 208usize, 146usize, 136usize];
const FN_424_CALLEES: &[usize] = &[0usize, 180usize, 140usize, 73usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 131usize, 111usize];
const FN_425_GLOBALS: &[usize] = &[2usize, 60usize];
const FN_425_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 3usize, 17usize];
const FN_426_GLOBALS: &[usize] = &[2usize, 347usize];
const FN_426_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_427_GLOBALS: &[usize] = &[2usize, 57usize];
const FN_427_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize];
const FN_428_GLOBALS: &[usize] = &[2usize, 252usize];
const FN_428_CALLEES: &[usize] = &[0usize, 7usize, 180usize, 0usize, 13usize, 5usize, 116usize, 117usize, 3usize, 28usize, 73usize, 5usize, 175usize, 125usize, 0usize, 60usize];
const FN_429_GLOBALS: &[usize] = &[2usize, 384usize, 271usize];
const FN_429_CALLEES: &[usize] = &[0usize, 72usize, 60usize, 62usize, 180usize, 142usize, 113usize, 121usize, 175usize, 125usize, 0usize];
const FN_430_GLOBALS: &[usize] = &[2usize];
const FN_430_CALLEES: &[usize] = &[0usize, 9usize, 10usize];
const FN_431_GLOBALS: &[usize] = &[2usize, 236usize, 62usize];
const FN_431_CALLEES: &[usize] = &[0usize, 150usize, 180usize, 3usize, 2usize, 0usize, 183usize, 20usize, 149usize, 0usize];
const FN_432_GLOBALS: &[usize] = &[2usize, 271usize, 252usize, 223usize, 225usize, 226usize, 227usize, 234usize, 235usize, 101usize, 83usize, 236usize, 62usize];
const FN_432_CALLEES: &[usize] = &[0usize, 5usize, 175usize, 180usize, 176usize, 125usize, 0usize, 183usize, 72usize, 2usize, 4usize, 22usize, 2usize, 16usize, 0usize, 13usize, 18usize, 163usize, 3usize, 20usize, 149usize, 0usize];
const FN_433_GLOBALS: &[usize] = &[2usize];
const FN_433_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 156usize];
const FN_434_GLOBALS: &[usize] = &[2usize];
const FN_434_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 17usize];
const FN_435_GLOBALS: &[usize] = &[2usize];
const FN_435_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 17usize, 144usize];
const FN_436_GLOBALS: &[usize] = &[2usize];
const FN_436_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 1usize, 149usize];
const FN_437_GLOBALS: &[usize] = &[2usize];
const FN_437_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 0usize, 1usize, 151usize];
const FN_438_GLOBALS: &[usize] = &[2usize];
const FN_438_CALLEES: &[usize] = &[0usize, 65usize, 180usize, 120usize, 64usize, 0usize, 1usize, 151usize, 175usize, 180usize, 176usize, 159usize, 165usize, 167usize, 166usize];
const FN_439_GLOBALS: &[usize] = &[2usize, 148usize, 134usize, 53usize];
const FN_439_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 2usize, 4usize, 0usize, 113usize, 122usize, 175usize, 126usize, 3usize, 0usize, 183usize, 11usize];
const FN_440_GLOBALS: &[usize] = &[2usize, 146usize, 132usize, 173usize, 133usize, 176usize];
const FN_440_CALLEES: &[usize] = &[0usize, 0usize, 180usize, 3usize, 156usize];
const FN_441_GLOBALS: &[usize] = &[2usize, 146usize, 132usize];
const FN_441_CALLEES: &[usize] = &[0usize, 73usize, 0usize];
const FN_442_GLOBALS: &[usize] = &[2usize];
const FN_442_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 180usize, 2usize, 1usize, 182usize];
const FN_443_GLOBALS: &[usize] = &[2usize, 146usize, 157usize, 172usize, 73usize];
const FN_443_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 13usize, 72usize, 28usize, 163usize, 3usize, 73usize, 27usize, 113usize, 121usize, 175usize, 176usize, 0usize, 183usize, 182usize];
const FN_444_GLOBALS: &[usize] = &[2usize, 67usize];
const FN_444_CALLEES: &[usize] = &[0usize, 180usize, 125usize, 13usize, 14usize, 3usize, 0usize, 28usize, 163usize, 72usize, 182usize, 1usize, 154usize, 155usize, 172usize, 157usize, 175usize, 112usize, 4usize, 27usize];
const FN_445_GLOBALS: &[usize] = &[2usize];
const FN_445_CALLEES: &[usize] = &[0usize, 180usize, 126usize, 175usize, 5usize];
const FN_446_GLOBALS: &[usize] = &[2usize, 73usize, 172usize, 146usize, 157usize, 67usize];
const FN_446_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 13usize, 73usize, 123usize, 116usize, 117usize, 0usize, 72usize, 113usize, 121usize, 175usize, 176usize, 0usize, 60usize, 1usize, 154usize, 3usize, 182usize, 155usize, 172usize, 157usize];
const FN_447_GLOBALS: &[usize] = &[2usize];
const FN_447_CALLEES: &[usize] = &[0usize, 11usize, 176usize, 175usize, 180usize, 180usize, 120usize, 8usize];
const FN_448_GLOBALS: &[usize] = &[2usize, 214usize, 223usize, 252usize];
const FN_448_CALLEES: &[usize] = &[0usize, 125usize, 180usize, 0usize, 60usize, 17usize, 144usize, 175usize, 8usize, 7usize, 5usize];
const FN_449_GLOBALS: &[usize] = &[2usize, 223usize, 214usize];
const FN_449_CALLEES: &[usize] = &[0usize, 175usize, 60usize, 180usize, 173usize, 126usize];
const FN_450_GLOBALS: &[usize] = &[2usize, 252usize, 223usize];
const FN_450_CALLEES: &[usize] = &[0usize, 126usize, 175usize, 180usize, 127usize, 64usize, 151usize, 159usize, 165usize, 167usize, 180usize, 120usize, 166usize, 72usize, 23usize, 173usize, 9usize, 10usize, 24usize, 17usize, 144usize, 9usize, 10usize];
const FN_451_GLOBALS: &[usize] = &[2usize, 214usize, 380usize, 215usize, 124usize, 57usize, 63usize, 98usize, 79usize, 99usize, 53usize, 55usize, 67usize, 56usize, 382usize, 381usize, 54usize, 125usize];
const FN_451_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 180usize, 13usize, 3usize, 67usize, 4usize, 68usize, 6usize, 182usize];
const FN_452_GLOBALS: &[usize] = &[2usize, 252usize, 223usize];
const FN_452_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 23usize, 173usize, 9usize, 180usize, 120usize, 10usize];
const FN_453_GLOBALS: &[usize] = &[2usize, 223usize, 214usize, 215usize];
const FN_453_CALLEES: &[usize] = &[0usize, 72usize, 180usize, 23usize, 173usize, 9usize, 180usize, 120usize, 10usize, 0usize, 183usize, 129usize, 127usize];
const FN_454_GLOBALS: &[usize] = &[2usize, 384usize, 223usize, 273usize, 246usize, 270usize, 274usize, 356usize, 358usize, 373usize];
const FN_454_CALLEES: &[usize] = &[0usize, 60usize];
const FN_455_GLOBALS: &[usize] = &[2usize, 389usize, 384usize];
const FN_455_CALLEES: &[usize] = &[0usize, 183usize, 180usize, 72usize, 2usize, 62usize, 4usize];
const FN_456_GLOBALS: &[usize] = &[2usize];
const FN_456_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 110usize];
const FN_457_GLOBALS: &[usize] = &[2usize];
const FN_457_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 182usize];
const FN_458_GLOBALS: &[usize] = &[2usize, 101usize, 102usize, 37usize, 38usize, 53usize, 28usize, 77usize, 124usize, 246usize, 95usize, 88usize, 90usize, 92usize, 49usize, 270usize, 54usize];
const FN_458_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 60usize, 120usize, 180usize];
const FN_459_GLOBALS: &[usize] = &[2usize, 51usize, 52usize];
const FN_459_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 27usize, 180usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 182usize];
const FN_460_GLOBALS: &[usize] = &[2usize, 105usize, 64usize, 94usize, 126usize, 50usize, 57usize, 218usize, 357usize, 214usize, 215usize];
const FN_460_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 120usize, 0usize, 22usize, 13usize, 27usize, 0usize, 1usize, 0usize, 102usize, 2usize, 0usize, 60usize, 0usize, 7usize];
const FN_461_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 389usize, 41usize, 42usize, 106usize, 107usize, 60usize, 58usize, 50usize, 53usize, 28usize, 37usize];
const FN_461_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 180usize, 0usize, 175usize, 180usize, 120usize, 1usize, 27usize, 60usize, 0usize, 4usize, 72usize, 2usize, 3usize, 160usize, 21usize, 0usize, 1usize, 0usize, 159usize, 1usize, 11usize, 22usize, 13usize, 182usize];
const FN_462_GLOBALS: &[usize] = &[2usize, 55usize, 49usize, 56usize, 384usize];
const FN_462_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 22usize, 62usize, 13usize, 158usize, 180usize, 120usize];
const FN_463_GLOBALS: &[usize] = &[2usize, 77usize, 28usize, 55usize, 49usize, 56usize, 79usize];
const FN_463_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 180usize, 120usize, 22usize, 1usize, 11usize];
const FN_464_GLOBALS: &[usize] = &[2usize, 59usize];
const FN_464_CALLEES: &[usize] = &[0usize, 13usize, 180usize, 2usize, 0usize, 27usize, 1usize, 13usize, 4usize, 3usize, 182usize, 13usize];
const FN_465_GLOBALS: &[usize] = &[2usize, 51usize, 52usize];
const FN_465_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 0usize, 60usize, 13usize, 180usize, 120usize, 1usize, 13usize, 4usize, 3usize, 182usize];
const FN_466_GLOBALS: &[usize] = &[2usize];
const FN_466_CALLEES: &[usize] = &[0usize, 126usize, 175usize, 180usize, 0usize, 13usize, 8usize, 7usize];
const FN_467_GLOBALS: &[usize] = &[2usize, 105usize, 64usize, 94usize, 126usize, 218usize, 357usize];
const FN_467_CALLEES: &[usize] = &[0usize, 180usize, 27usize];
const FN_468_GLOBALS: &[usize] = &[2usize];
const FN_468_CALLEES: &[usize] = &[0usize, 180usize];
const FN_469_GLOBALS: &[usize] = &[2usize, 270usize, 49usize];
const FN_469_CALLEES: &[usize] = &[0usize, 180usize, 120usize, 1usize, 0usize, 60usize, 180usize];
const FN_470_GLOBALS: &[usize] = &[2usize, 42usize, 107usize];
const FN_470_CALLEES: &[usize] = &[0usize, 27usize, 180usize, 180usize, 120usize];
const FN_471_GLOBALS: &[usize] = &[2usize, 252usize, 83usize, 234usize, 102usize, 347usize, 60usize, 61usize, 236usize, 235usize, 253usize];
const FN_471_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 13usize, 3usize, 180usize, 112usize, 4usize, 68usize, 182usize];
const FN_472_GLOBALS: &[usize] = &[2usize, 252usize, 389usize];
const FN_472_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 180usize, 5usize, 23usize, 173usize, 9usize, 10usize, 0usize, 176usize];
const FN_473_GLOBALS: &[usize] = &[2usize, 203usize];
const FN_473_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 180usize, 120usize, 0usize, 27usize, 13usize, 3usize, 13usize, 4usize, 182usize, 12usize, 1usize];
const FN_474_GLOBALS: &[usize] = &[2usize, 51usize, 52usize];
const FN_474_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 2usize, 27usize, 1usize, 180usize, 120usize, 13usize, 3usize, 4usize, 182usize, 28usize, 133usize, 162usize];
const FN_475_GLOBALS: &[usize] = &[2usize, 49usize, 270usize, 37usize, 178usize];
const FN_475_CALLEES: &[usize] = &[0usize, 2usize, 180usize, 138usize, 139usize, 2usize, 180usize, 120usize, 1usize, 110usize, 0usize, 60usize, 0usize, 11usize, 175usize, 13usize, 8usize];
const FN_476_GLOBALS: &[usize] = &[2usize, 214usize, 223usize, 252usize, 389usize, 215usize];
const FN_476_CALLEES: &[usize] = &[0usize, 180usize, 0usize, 183usize, 129usize, 127usize, 126usize, 149usize, 175usize, 125usize, 72usize, 112usize, 147usize, 180usize, 120usize, 26usize, 5usize, 23usize, 173usize, 9usize, 10usize, 25usize, 0usize, 174usize, 176usize];
const FN_477_GLOBALS: &[usize] = &[2usize];
const FN_477_CALLEES: &[usize] = &[0usize, 180usize];
const FN_478_GLOBALS: &[usize] = &[2usize, 357usize];
const FN_478_CALLEES: &[usize] = &[0usize, 180usize, 147usize, 27usize, 4usize, 5usize, 139usize, 5usize, 175usize, 11usize, 8usize, 2usize, 138usize];
const FN_479_GLOBALS: &[usize] = &[2usize, 357usize, 57usize, 218usize];
const FN_479_CALLEES: &[usize] = &[0usize, 134usize, 2usize, 13usize, 3usize, 102usize, 4usize, 182usize, 28usize, 180usize, 0usize, 27usize, 161usize, 2usize, 138usize, 139usize, 2usize, 180usize, 120usize, 13usize];
const FN_480_GLOBALS: &[usize] = &[2usize];
const FN_480_CALLEES: &[usize] = &[0usize, 106usize, 178usize, 105usize];
const FN_481_GLOBALS: &[usize] = &[2usize];
const FN_481_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 180usize, 162usize];
const FN_482_GLOBALS: &[usize] = &[2usize];
const FN_482_CALLEES: &[usize] = &[0usize, 108usize, 177usize, 107usize, 180usize];
const FN_483_CALLEES: &[usize] = &[180usize];
const FN_505_CALLEES: &[usize] = &[180usize];
const FN_506_CALLEES: &[usize] = &[180usize];
const FN_509_CALLEES: &[usize] = &[180usize];
const FN_512_CALLEES: &[usize] = &[169usize];
const FN_514_CALLEES: &[usize] = &[180usize];
const FN_517_CALLEES: &[usize] = &[180usize];
const FN_526_CALLEES: &[usize] = &[180usize];
const FN_527_CALLEES: &[usize] = &[180usize];
const FN_530_CALLEES: &[usize] = &[180usize];
const FN_532_CALLEES: &[usize] = &[180usize];
const FN_533_CALLEES: &[usize] = &[180usize];
const FN_535_CALLEES: &[usize] = &[180usize];
const FN_536_CALLEES: &[usize] = &[180usize];
const FN_537_CALLEES: &[usize] = &[183usize];
const FN_539_CALLEES: &[usize] = &[182usize];
const FN_540_CALLEES: &[usize] = &[180usize];
const FN_542_CALLEES: &[usize] = &[180usize];
const FN_546_GLOBALS: &[usize] = &[2usize];
const FN_546_CALLEES: &[usize] = &[180usize, 13usize, 185usize, 3usize, 182usize];
const FN_547_CALLEES: &[usize] = &[180usize];
const FN_548_CALLEES: &[usize] = &[180usize];
const FN_551_CALLEES: &[usize] = &[180usize];
const FN_552_CALLEES: &[usize] = &[180usize];
const FN_554_CALLEES: &[usize] = &[180usize];
const FN_557_CALLEES: &[usize] = &[0usize, 180usize, 179usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_63d2ed3ccee7, step: None, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_48448ca42f48, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_41a4faf2a316, step: Some(ctb_wasm_sub_85899_99792_13::ChunkFns::f_41a4faf2a316_step), globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_48356c50e979, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_5cd7d0c4e390, step: None, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_ffd12ec1d41f, step: None, globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_b9474a5d852f, step: None, globals: FN_447_GLOBALS, callees: FN_447_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_e05a86bbf03f, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_28799b53cbe8, step: Some(ctb_wasm_sub_85899_99792_13::ChunkFns::f_28799b53cbe8_step), globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_e62ce41e226b, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_957e701fecf7, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_b0fee635a509, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_befd86f8944b, step: None, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_33b5628ae443, step: None, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_39784dba71e5, step: None, globals: FN_408_GLOBALS, callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_d5383ce4afb3, step: None, globals: FN_417_GLOBALS, callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_cc991a868f06, step: None, globals: FN_444_GLOBALS, callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_e66187f0f2d5, step: None, globals: FN_448_GLOBALS, callees: FN_448_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_c78c6696756c, step: None, globals: FN_450_GLOBALS, callees: FN_450_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_5c8b780c6783, step: None, globals: FN_472_GLOBALS, callees: FN_472_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_1695cb9053ec, step: None, globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_c7eee432aeaa, step: Some(ctb_wasm_sub_85899_99792_14::ChunkFns::f_c7eee432aeaa_step), globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_737a7159c669, step: None, globals: FN_466_GLOBALS, callees: FN_466_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_7662f38394d0, step: Some(ctb_wasm_sub_85899_99792_15::ChunkFns::f_7662f38394d0_step), globals: FN_469_GLOBALS, callees: FN_469_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_b819b47200f2, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_51215d395059, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_2c55cadbe0a6, step: None, globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_93f2f9ee3f07, step: None, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_23dc46f4c49c, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_57ea5f11930e, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_12ef0516ef57, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e_step), globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_035a7d10b82e_step), globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_3dbfe9c82391, step: Some(ctb_wasm_sub_85899_99792_13::ChunkFns::f_3dbfe9c82391_step), globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_fddc8cf60d63, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_fddc8cf60d63_step), globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_46abdabb4b7f, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_840697663657, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_f47761c861f5, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_953e167f6fd9, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_3e091db512a5, step: None, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_2f2ed3532e4b, step: None, globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_4930d1b6b671, step: None, globals: FN_397_GLOBALS, callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0e9906df573d, step: None, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_767728a05e18, step: None, globals: FN_410_GLOBALS, callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_c066d5d92269, step: None, globals: FN_414_GLOBALS, callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_8a62801780fc, step: None, globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_916a1e6ffa42, step: None, globals: FN_431_GLOBALS, callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_16513ea639b7, step: None, globals: FN_446_GLOBALS, callees: FN_446_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_abb1c5ab1112, step: None, globals: FN_449_GLOBALS, callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_67e42804af5f, step: None, globals: FN_452_GLOBALS, callees: FN_452_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_30b0e72f81a7, step: None, globals: FN_453_GLOBALS, callees: FN_453_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_8089e4296f27, step: Some(ctb_wasm_sub_85899_99792_10::ChunkFns::f_8089e4296f27_step), globals: FN_455_GLOBALS, callees: FN_455_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_324bbee3a1bd, step: None, globals: FN_478_GLOBALS, callees: FN_478_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_7aaab6f18ee3, step: Some(ctb_wasm_sub_85899_99792_15::ChunkFns::f_7aaab6f18ee3_step), globals: FN_461_GLOBALS, callees: FN_461_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_26d44fb30702, step: None, globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_9cf2fcd80b2e, step: Some(ctb_wasm_sub_85899_99792_15::ChunkFns::f_9cf2fcd80b2e_step), globals: FN_460_GLOBALS, callees: FN_460_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_9f13c30259fe, step: None, globals: FN_459_GLOBALS, callees: FN_459_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5f823776b2e8, step: None, globals: FN_468_GLOBALS, callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_e5967ecdb176, step: None, globals: FN_473_GLOBALS, callees: FN_473_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_628cedb0b9c6, step: None, globals: FN_462_GLOBALS, callees: FN_462_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_f40792fe8b8b, step: None, globals: FN_463_GLOBALS, callees: FN_463_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_dc9fe24fc521, step: None, globals: FN_475_GLOBALS, callees: FN_475_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_c5ec6cc14731, step: None, globals: FN_474_GLOBALS, callees: FN_474_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_550138d781ae, step: None, globals: FN_464_GLOBALS, callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_e0792ca4bf5c, step: None, globals: FN_465_GLOBALS, callees: FN_465_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_d12b908a9b2d, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_57207a815822, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ccb275b3bb84, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_ccb275b3bb84_step), globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_1554ad3ca89f, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_85100e565779, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_80c729177f83, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_20b4cdc19f6f, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_20b4cdc19f6f_step), globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_c83ded29681a, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_c83ded29681a_step), globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_a2017a5c5fb7, step: None, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_20f3c4af4e31, step: Some(ctb_wasm_sub_85899_99792_8::ChunkFns::f_20f3c4af4e31_step), globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3895981f60b1, step: None, globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_1d3724108190, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_a4e2c2060e54, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_db47d4307cfd, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_986609c202b7, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_b60e117eea78, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_47f9e928eea8, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_fed7705fc428, step: None, globals: FN_371_GLOBALS, callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_43b52f547b0a, step: None, globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_c7ce7478b0d6, step: None, globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_7dc8332cc6f8, step: None, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_593499bb363d, step: None, globals: FN_393_GLOBALS, callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_2426c6d5a5e4, step: None, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_ab460377807f, step: Some(ctb_wasm_sub_85899_99792_9::ChunkFns::f_ab460377807f_step), globals: FN_396_GLOBALS, callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_e74f7f3d9d52, step: None, globals: FN_398_GLOBALS, callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_94ff7ac27c08, step: None, globals: FN_400_GLOBALS, callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0dbfad11de06, step: None, globals: FN_402_GLOBALS, callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_aeba3fd55110, step: None, globals: FN_403_GLOBALS, callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_33b16f4c237f, step: None, globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_596d5afe3da8, step: None, globals: FN_428_GLOBALS, callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_6c6f1bce2029, step: None, globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_7ecd42fd9c64, step: Some(ctb_wasm_sub_85899_99792_15::ChunkFns::f_7ecd42fd9c64_step), globals: FN_432_GLOBALS, callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_42d02082c55d, step: None, globals: FN_434_GLOBALS, callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_1dfd2d447d8d, step: None, globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_d07d096052e5, step: None, globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_0ec4f2485b17, step: None, globals: FN_440_GLOBALS, callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_ba2c5fe48cac, step: Some(ctb_wasm_sub_85899_99792_15::ChunkFns::f_ba2c5fe48cac_step), globals: FN_441_GLOBALS, callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c27891288671, step: None, globals: FN_445_GLOBALS, callees: FN_445_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_f1839448b75b, step: None, globals: FN_456_GLOBALS, callees: FN_456_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_49913d791989, step: None, globals: FN_467_GLOBALS, callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_70158aefedac, step: None, globals: FN_470_GLOBALS, callees: FN_470_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_a9ecdebc71f8, step: Some(ctb_wasm_sub_85899_99792_16::ChunkFns::f_a9ecdebc71f8_step), globals: FN_476_GLOBALS, callees: FN_476_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_a574a8f2a425, step: Some(ctb_wasm_sub_85899_99792_16::ChunkFns::f_a574a8f2a425_step), globals: FN_479_GLOBALS, callees: FN_479_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_512_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_533_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_537_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_539_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_542_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_494cd64e3194, step: None, globals: FN_546_GLOBALS, callees: FN_546_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_adf501fd7ced, step: None, globals: FN_43_GLOBALS, callees: FN_43_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9ebdc246b26f, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_509_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_517_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_527_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_530_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_535_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3016506ff29e, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_c4e6272962c5, step: None, globals: FN_387_GLOBALS, callees: FN_387_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_616bbb95e2c2, step: Some(ctb_wasm_sub_85899_99792_13::ChunkFns::f_616bbb95e2c2_step), globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_c80f0c9f4aff, step: None, globals: FN_257_GLOBALS, callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_cfebf1ec7ebd, step: None, globals: FN_258_GLOBALS, callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_5ac996ab1fa8, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_680159fa23b5, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_4aefb03ad076, step: None, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_8be4e1075a4c, step: None, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_7a1f3fa8aa94, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_102ee4f69e71, step: None, globals: FN_430_GLOBALS, callees: FN_430_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_a3499f2ce77e, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_531cb428cdfd, step: None, globals: FN_204_GLOBALS, callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_9b294a19f372, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_adc042fd7a9b, step: None, globals: FN_227_GLOBALS, callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_8aa359c55fc6, step: None, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a61d2127205a, step: None, globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_8774169239dc, step: None, globals: FN_382_GLOBALS, callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_531b77a780a4, step: None, globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_398668cfc875, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_8a0556910ed5, step: None, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_d62d4c7aaa7a, step: None, globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_5f9e7ecaad6a, step: None, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_505_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_532_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_536_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_8339532bc289, step: None, globals: FN_200_GLOBALS, callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_ce78b5ebbb4d, step: None, globals: FN_415_GLOBALS, callees: FN_415_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_377b3c13c82c, step: None, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_619aebf7594c, step: None, globals: FN_238_GLOBALS, callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_06e18e3ee2ac, step: None, globals: FN_239_GLOBALS, callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_017d6f3795cb, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_e1d508699f63, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_7cbfb6bdd2ba, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_81d8dde14847, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_fad5457b19a7, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_f1ab65b25ae3, step: None, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_19257c96bc35, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_349f57714ffe, step: Some(ctb_wasm_sub_85899_99792_14::ChunkFns::f_349f57714ffe_step), globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_469e3b111217, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_dc8a69634de6, step: None, globals: FN_425_GLOBALS, callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_110cd55eaa7a, step: None, globals: FN_457_GLOBALS, callees: FN_457_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_a3b157adb874, step: None, globals: FN_458_GLOBALS, callees: FN_458_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_514_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_547_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_548_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_07978c2d51c1, step: None, globals: FN_192_GLOBALS, callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_50f50d9023b5, step: None, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_0028f48418ff, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_d3e02b5e41f1, step: None, globals: FN_381_GLOBALS, callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_552_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_a522fb0a4946, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_2023b3c2910a, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_1ddb1cd6581e, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_38cc5ece5d1a, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_e0a265156abe, step: None, globals: FN_215_GLOBALS, callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_000ba57be2e5, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_9a693e83c76f, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_5392ce95bbc2, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_80b25052220f, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_862adaffa1c9, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_b1265c32abce, step: None, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_43dd4f85d9e8, step: None, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_43dd4f85d9e8, step: None, globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_653f8e493d5c, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_84700a2e8e7e, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_0e34c06ad983, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_4858055100c5, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_399385d8d0fa, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68_step), globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_0dc3c92ff30b, step: Some(ctb_wasm_sub_85899_99792_13::ChunkFns::f_0dc3c92ff30b_step), globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_6e9059c74f72, step: None, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_cb53c4e13ed7, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_7bc0cb8e01be_step), globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_31c2cbc63095, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85899_99792_7::ChunkFns::f_bc99412dec68_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_f35996dc8d69, step: None, globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_d9c9f8270b7d, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_7ccdac51fdbd, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_11babef33697, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_8922d2ed74d2, step: None, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_5adaf81fef6c, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_8fd9aa5e91eb, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_51b8db2f2f52, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_3706e44a46e0, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_b8c3f8cf5aeb, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_afc1854f69c7, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_ddf1989c87d3, step: None, globals: FN_340_GLOBALS, callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_09ed45fe95a6, step: None, globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_b72fac9e6c53, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_7b7ae0943e02, step: None, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_bf21c54646c8, step: None, globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_8::ChunkFns::f_a0eca323df9a, step: None, globals: FN_375_GLOBALS, callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_67ddf05de27f, step: None, globals: FN_386_GLOBALS, callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_573be3cb8ece, step: None, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_24eee3bd3033, step: None, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_2ba8964dd740, step: None, globals: FN_392_GLOBALS, callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_ba50eb99cce0, step: None, globals: FN_399_GLOBALS, callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_7adad165e250, step: None, globals: FN_401_GLOBALS, callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_13ecf901dd51, step: None, globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_e3a9a504bbe9, step: None, globals: FN_412_GLOBALS, callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_b51f009593b6, step: None, globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_db945305a864, step: None, globals: FN_418_GLOBALS, callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_1a2d05002b11, step: None, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_08f715333a67, step: None, globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_fa41448e046f, step: None, globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ff5c78dfbcb4, step: None, globals: FN_433_GLOBALS, callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_cc20ba712f06, step: None, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5e1fdf1672b9, step: None, globals: FN_436_GLOBALS, callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ea8c01f38f2c, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_c3eda34473ba, step: None, globals: FN_442_GLOBALS, callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_87c198a9c8f7, step: None, globals: FN_443_GLOBALS, callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_a9b6c528ef41, step: None, globals: FN_451_GLOBALS, callees: FN_451_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_4531f2a49365, step: None, globals: FN_454_GLOBALS, callees: FN_454_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_15::ChunkFns::f_32ff32002f42, step: None, globals: FN_471_GLOBALS, callees: FN_471_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_4484e7643202, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_4484e7643202_step), globals: FN_480_GLOBALS, callees: FN_480_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_074b80a60f8b, step: None, globals: FN_481_GLOBALS, callees: FN_481_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_0718394f7069, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_0718394f7069_step), globals: FN_482_GLOBALS, callees: FN_482_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_540_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_75730cc396b6, step: None, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_ca43eec73f7b, step: None, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_8012871997f5, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_554_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_483_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_506_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_526_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_551_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_7::ChunkFns::f_a706929eb508, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ab4ad25cd8b8, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_86c19fc6619d, step: None, globals: FN_477_GLOBALS, callees: FN_477_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_557_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_4bf560268e90, step: None, globals: FN_1_GLOBALS, callees: FN_1_CALLEES },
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
    sig_p_i32_i64_i64_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_I32_I32_I64_RET_I32,
    sig_p_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I32_RET_I32,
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
    (1116720u128, [0xdc, 0x89, 0xbb, 0x63, 0x4e, 0x21, 0xd6, 0xd4, 0xcc, 0x63, 0x84, 0x57, 0x1f, 0xe5, 0x7e, 0x4c, 0x7f, 0x2a, 0xae, 0x5a, 0xf2, 0x04, 0xb2, 0xb3, 0x74, 0x62, 0xee, 0x23, 0xe0, 0xda, 0x1c, 0x07]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590035235",
    accounting_version: 2u32,
    wasm_sha256: [0x73, 0xa3, 0x1b, 0xc4, 0x59, 0x08, 0x72, 0x99, 0x0c, 0xd1, 0x7b, 0x64, 0x63, 0x53, 0x8b, 0xad, 0xd6, 0xaa, 0xba, 0x4a, 0x7f, 0x11, 0x2f, 0xcd, 0x49, 0x45, 0x70, 0xf6, 0x32, 0x4a, 0x0c, 0xe4],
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
    let g40: i32 = 0i32;
    let g41: i32 = 0i32;
    let g42: i32 = 0i32;
    let g43: i32 = 0i32;
    let g44: i32 = 0i32;
    let g45: i32 = 0i32;
    let g46: i32 = 0i32;
    let g47: i32 = 0i32;
    let g48: i32 = 0i32;
    let g49: i32 = 0i32;
    let g50: i32 = 0i32;
    let g51: i32 = 0i32;
    let g52: i32 = 0i32;
    let g53: i32 = 0i32;
    let g54: i32 = 0i32;
    let g55: i32 = 0i32;
    let g56: i32 = 0i32;
    let g57: i32 = 0i32;
    let g58: i32 = 0i32;
    let g59: i32 = 0i32;
    let g60: i32 = 0i32;
    let g61: i32 = 0i32;
    let g62: i32 = 0i32;
    let g63: i32 = 0i32;
    let g64: i32 = 0i32;
    let g65: i32 = 0i32;
    let g66: i32 = 0i32;
    let g67: i32 = 0i32;
    let g68: i32 = 0i32;
    let g69: i32 = 0i32;
    let g70: i32 = 0i32;
    let g71: i32 = 0i32;
    let g72: i32 = 0i32;
    let g73: i32 = 0i32;
    let g74: i32 = 0i32;
    let g75: i32 = 0i32;
    let g76: i32 = 0i32;
    let g77: i32 = 0i32;
    let g78: i32 = 0i32;
    let g79: i32 = 0i32;
    let g80: i32 = 0i32;
    let g81: i32 = 0i32;
    let g82: i32 = 0i32;
    let g83: i32 = 0i32;
    let g84: i32 = 0i32;
    let g85: i32 = 0i32;
    let g86: i32 = 0i32;
    let g87: i32 = 0i32;
    let g88: i32 = 0i32;
    let g89: i32 = 0i32;
    let g90: i32 = 0i32;
    let g91: i32 = 0i32;
    let g92: i32 = 0i32;
    let g93: i32 = 0i32;
    let g94: i32 = 0i32;
    let g95: i32 = 0i32;
    let g96: i32 = 0i32;
    let g97: i32 = 0i32;
    let g98: i32 = 0i32;
    let g99: i32 = 0i32;
    let g100: i32 = 0i32;
    let g101: i32 = 0i32;
    let g102: i32 = 0i32;
    let g103: i32 = 0i32;
    let g104: i32 = 0i32;
    let g105: i32 = 0i32;
    let g106: i32 = 0i32;
    let g107: i32 = 0i32;
    let g108: i32 = 0i32;
    let g109: i32 = 0i32;
    let g110: i32 = 0i32;
    let g111: i32 = 0i32;
    let g112: i32 = 0i32;
    let g113: i32 = 0i32;
    let g114: i32 = 0i32;
    let g115: i32 = 0i32;
    let g116: i32 = 0i32;
    let g117: i32 = 0i32;
    let g118: i32 = 0i32;
    let g119: i32 = 0i32;
    let g120: i32 = 0i32;
    let g121: i32 = 0i32;
    let g122: i32 = 0i32;
    let g123: i32 = 0i32;
    let g124: i32 = 0i32;
    let g125: i32 = 0i32;
    let g126: i32 = 0i32;
    let g127: i32 = 0i32;
    let g128: i32 = 0i32;
    let g129: i32 = 0i32;
    let g130: i32 = 0i32;
    let g131: i32 = 0i32;
    let g132: i32 = 0i32;
    let g133: i32 = 0i32;
    let g134: i32 = 0i32;
    let g135: i32 = 0i32;
    let g136: i32 = 0i32;
    let g137: i32 = 0i32;
    let g138: i32 = 0i32;
    let g139: i32 = 0i32;
    let g140: i32 = 0i32;
    let g141: i32 = 0i32;
    let g142: i32 = 0i32;
    let g143: i32 = 0i32;
    let g144: i32 = 0i32;
    let g145: i32 = 0i32;
    let g146: i32 = 0i32;
    let g147: i32 = 0i32;
    let g148: i32 = 0i32;
    let g149: i32 = 0i32;
    let g150: i32 = 0i32;
    let g151: i32 = 0i32;
    let g152: i32 = 0i32;
    let g153: i32 = 0i32;
    let g154: i32 = 0i32;
    let g155: i32 = 0i32;
    let g156: i32 = 0i32;
    let g157: i32 = 0i32;
    let g158: i32 = 0i32;
    let g159: i32 = 0i32;
    let g160: i32 = 0i32;
    let g161: i32 = 0i32;
    let g162: i32 = 0i32;
    let g163: i32 = 0i32;
    let g164: i32 = 0i32;
    let g165: i32 = 0i32;
    let g166: i32 = 0i32;
    let g167: i32 = 0i32;
    let g168: i32 = 0i32;
    let g169: i32 = 0i32;
    let g170: i32 = 0i32;
    let g171: i32 = 0i32;
    let g172: i32 = 0i32;
    let g173: i32 = 0i32;
    let g174: i32 = 0i32;
    let g175: i32 = 0i32;
    let g176: i32 = 0i32;
    let g177: i32 = 0i32;
    let g178: i32 = 0i32;
    let g179: i32 = 0i32;
    let g180: i32 = 0i32;
    let g181: i32 = 0i32;
    let g182: i32 = 0i32;
    let g183: i32 = 0i32;
    let g184: i32 = 0i32;
    let g185: i32 = 0i32;
    let g186: i32 = 0i32;
    let g187: i32 = 0i32;
    let g188: i32 = 0i32;
    let g189: i32 = 0i32;
    let g190: i32 = 0i32;
    let g191: i32 = 0i32;
    let g192: i32 = 0i32;
    let g193: i32 = 0i32;
    let g194: i32 = 0i32;
    let g195: i32 = 0i32;
    let g196: i32 = 0i32;
    let g197: i32 = 0i32;
    let g198: i32 = 0i32;
    let g199: i32 = 0i32;
    let g200: i32 = 0i32;
    let g201: i32 = 0i32;
    let g202: i32 = 0i32;
    let g203: i32 = 0i32;
    let g204: i32 = 0i32;
    let g205: i32 = 0i32;
    let g206: i32 = 0i32;
    let g207: i32 = 0i32;
    let g208: i32 = 0i32;
    let g209: i32 = 0i32;
    let g210: i32 = 0i32;
    let g211: i32 = 0i32;
    let g212: i32 = 0i32;
    let g213: i32 = 0i32;
    let g214: i32 = 0i32;
    let g215: i32 = 0i32;
    let g216: i32 = 0i32;
    let g217: i32 = 0i32;
    let g218: i32 = 0i32;
    let g219: i32 = 0i32;
    let g220: i32 = 0i32;
    let g221: i32 = 0i32;
    let g222: i32 = 0i32;
    let g223: i32 = 0i32;
    let g224: i32 = 0i32;
    let g225: i32 = 0i32;
    let g226: i32 = 0i32;
    let g227: i32 = 0i32;
    let g228: i32 = 0i32;
    let g229: i32 = 0i32;
    let g230: i32 = 0i32;
    let g231: i32 = 0i32;
    let g232: i32 = 0i32;
    let g233: i32 = 0i32;
    let g234: i32 = 0i32;
    let g235: i32 = 0i32;
    let g236: i32 = 0i32;
    let g237: i32 = 0i32;
    let g238: i32 = 0i32;
    let g239: i32 = 0i32;
    let g240: i32 = 0i32;
    let g241: i32 = 0i32;
    let g242: i32 = 0i32;
    let g243: i32 = 0i32;
    let g244: i32 = 0i32;
    let g245: i32 = 0i32;
    let g246: i32 = 0i32;
    let g247: i32 = 0i32;
    let g248: i32 = 0i32;
    let g249: i32 = 0i32;
    let g250: i32 = 0i32;
    let g251: i32 = 0i32;
    let g252: i32 = 0i32;
    let g253: i32 = 0i32;
    let g254: i32 = 0i32;
    let g255: i32 = 0i32;
    let g256: i32 = 0i32;
    let g257: i32 = 0i32;
    let g258: i32 = 0i32;
    let g259: i32 = 0i32;
    let g260: i32 = 0i32;
    let g261: i32 = 0i32;
    let g262: i32 = 0i32;
    let g263: i32 = 0i32;
    let g264: i32 = 0i32;
    let g265: i32 = 0i32;
    let g266: i32 = 0i32;
    let g267: i32 = 0i32;
    let g268: i32 = 0i32;
    let g269: i32 = 0i32;
    let g270: i32 = 0i32;
    let g271: i32 = 0i32;
    let g272: i32 = 0i32;
    let g273: i32 = 0i32;
    let g274: i32 = 0i32;
    let g275: i32 = 0i32;
    let g276: i32 = 0i32;
    let g277: i32 = 0i32;
    let g278: i32 = 0i32;
    let g279: i32 = 0i32;
    let g280: i32 = 0i32;
    let g281: i32 = 0i32;
    let g282: i32 = 0i32;
    let g283: i32 = 0i32;
    let g284: i32 = 0i32;
    let g285: i32 = 0i32;
    let g286: i32 = 0i32;
    let g287: i32 = 0i32;
    let g288: i32 = 0i32;
    let g289: i32 = 0i32;
    let g290: i32 = 0i32;
    let g291: i32 = 0i32;
    let g292: i32 = 0i32;
    let g293: i32 = 0i32;
    let g294: i32 = 0i32;
    let g295: i32 = 0i32;
    let g296: i32 = 0i32;
    let g297: i32 = 0i32;
    let g298: i32 = 0i32;
    let g299: i32 = 0i32;
    let g300: i32 = 0i32;
    let g301: i32 = 0i32;
    let g302: i32 = 0i32;
    let g303: i32 = 0i32;
    let g304: i32 = 0i32;
    let g305: i32 = 0i32;
    let g306: i32 = 0i32;
    let g307: i32 = 0i32;
    let g308: i32 = 0i32;
    let g309: i32 = 0i32;
    let g310: i32 = 0i32;
    let g311: i32 = 0i32;
    let g312: i32 = 0i32;
    let g313: i32 = 0i32;
    let g314: i32 = 0i32;
    let g315: i32 = 0i32;
    let g316: i32 = 0i32;
    let g317: i32 = 0i32;
    let g318: i32 = 0i32;
    let g319: i32 = 0i32;
    let g320: i32 = 0i32;
    let g321: i32 = 0i32;
    let g322: i32 = 0i32;
    let g323: i32 = 0i32;
    let g324: i32 = 0i32;
    let g325: i32 = 0i32;
    let g326: i32 = 0i32;
    let g327: i32 = 0i32;
    let g328: i32 = 0i32;
    let g329: i32 = 0i32;
    let g330: i32 = 0i32;
    let g331: i32 = 0i32;
    let g332: i32 = 0i32;
    let g333: i32 = 0i32;
    let g334: i32 = 0i32;
    let g335: i32 = 0i32;
    let g336: i32 = 0i32;
    let g337: i32 = 0i32;
    let g338: i32 = 0i32;
    let g339: i32 = 0i32;
    let g340: i32 = 0i32;
    let g341: i32 = 0i32;
    let g342: i32 = 0i32;
    let g343: i32 = 0i32;
    let g344: i32 = 0i32;
    let g345: i32 = 0i32;
    let g346: i32 = 0i32;
    let g347: i32 = 0i32;
    let g348: i32 = 0i32;
    let g349: i32 = 0i32;
    let g350: i32 = 0i32;
    let g351: i32 = 0i32;
    let g352: i32 = 0i32;
    let g353: i32 = 0i32;
    let g354: i32 = 0i32;
    let g355: i32 = 0i32;
    let g356: i32 = 0i32;
    let g357: i32 = 0i32;
    let g358: i32 = 0i32;
    let g359: i32 = 0i32;
    let g360: i32 = 0i32;
    let g361: i32 = 0i32;
    let g362: i32 = 0i32;
    let g363: i32 = 0i32;
    let g364: i32 = 0i32;
    let g365: i32 = 0i32;
    let g366: i32 = 0i32;
    let g367: i32 = 0i32;
    let g368: i32 = 0i32;
    let g369: i32 = 0i32;
    let g370: i32 = 0i32;
    let g371: i32 = 0i32;
    let g372: i32 = 0i32;
    let g373: i32 = 0i32;
    let g374: i32 = 0i32;
    let g375: i32 = 0i32;
    let g376: i32 = 0i32;
    let g377: i32 = 0i32;
    let g378: i32 = 0i32;
    let g379: i32 = 0i32;
    let g380: i32 = 0i32;
    let g381: i32 = 0i32;
    let g382: i32 = 0i32;
    let g383: i32 = 0i32;
    let g384: i32 = 0i32;
    let g385: i32 = 0i32;
    let g386: i32 = 0i32;
    let g387: i32 = 0i32;
    let g388: i32 = 0i32;
    let g389: i32 = 0i32;
    let g390: i32 = 0i32;
    let g391: i32 = 0i32;
    let g392: i32 = 0i32;
    let g393: i32 = 0i32;
    let g394: i32 = 0i32;
    let g395: i32 = 0i32;
    let g396: i32 = 0i32;
    let g397: i32 = 256i32;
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
    vm.heap_ptr = g397;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39, g40, g41, g42, g43, g44, g45, g46, g47, g48, g49, g50, g51, g52, g53, g54, g55, g56, g57, g58, g59, g60, g61, g62, g63, g64, g65, g66, g67, g68, g69, g70, g71, g72, g73, g74, g75, g76, g77, g78, g79, g80, g81, g82, g83, g84, g85, g86, g87, g88, g89, g90, g91, g92, g93, g94, g95, g96, g97, g98, g99, g100, g101, g102, g103, g104, g105, g106, g107, g108, g109, g110, g111, g112, g113, g114, g115, g116, g117, g118, g119, g120, g121, g122, g123, g124, g125, g126, g127, g128, g129, g130, g131, g132, g133, g134, g135, g136, g137, g138, g139, g140, g141, g142, g143, g144, g145, g146, g147, g148, g149, g150, g151, g152, g153, g154, g155, g156, g157, g158, g159, g160, g161, g162, g163, g164, g165, g166, g167, g168, g169, g170, g171, g172, g173, g174, g175, g176, g177, g178, g179, g180, g181, g182, g183, g184, g185, g186, g187, g188, g189, g190, g191, g192, g193, g194, g195, g196, g197, g198, g199, g200, g201, g202, g203, g204, g205, g206, g207, g208, g209, g210, g211, g212, g213, g214, g215, g216, g217, g218, g219, g220, g221, g222, g223, g224, g225, g226, g227, g228, g229, g230, g231, g232, g233, g234, g235, g236, g237, g238, g239, g240, g241, g242, g243, g244, g245, g246, g247, g248, g249, g250, g251, g252, g253, g254, g255, g256, g257, g258, g259, g260, g261, g262, g263, g264, g265, g266, g267, g268, g269, g270, g271, g272, g273, g274, g275, g276, g277, g278, g279, g280, g281, g282, g283, g284, g285, g286, g287, g288, g289, g290, g291, g292, g293, g294, g295, g296, g297, g298, g299, g300, g301, g302, g303, g304, g305, g306, g307, g308, g309, g310, g311, g312, g313, g314, g315, g316, g317, g318, g319, g320, g321, g322, g323, g324, g325, g326, g327, g328, g329, g330, g331, g332, g333, g334, g335, g336, g337, g338, g339, g340, g341, g342, g343, g344, g345, g346, g347, g348, g349, g350, g351, g352, g353, g354, g355, g356, g357, g358, g359, g360, g361, g362, g363, g364, g365, g366, g367, g368, g369, g370, g371, g372, g373, g374, g375, g376, g377, g378, g379, g380, g381, g382, g383, g384, g385, g386, g387, g388, g389, g390, g391, g392, g393, g394, g395, g396];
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
            "__c_36" => self.vm.globals_i32.get(40usize).copied(),
            "__c_37" => self.vm.globals_i32.get(41usize).copied(),
            "__c_38" => self.vm.globals_i32.get(42usize).copied(),
            "__c_39" => self.vm.globals_i32.get(43usize).copied(),
            "__c_40" => self.vm.globals_i32.get(44usize).copied(),
            "__c_41" => self.vm.globals_i32.get(45usize).copied(),
            "__c_42" => self.vm.globals_i32.get(46usize).copied(),
            "__c_43" => self.vm.globals_i32.get(47usize).copied(),
            "__c_44" => self.vm.globals_i32.get(48usize).copied(),
            "__c_45" => self.vm.globals_i32.get(49usize).copied(),
            "__c_46" => self.vm.globals_i32.get(50usize).copied(),
            "__c_47" => self.vm.globals_i32.get(51usize).copied(),
            "__c_48" => self.vm.globals_i32.get(52usize).copied(),
            "__c_49" => self.vm.globals_i32.get(53usize).copied(),
            "__c_50" => self.vm.globals_i32.get(54usize).copied(),
            "__c_51" => self.vm.globals_i32.get(55usize).copied(),
            "__c_52" => self.vm.globals_i32.get(56usize).copied(),
            "__c_53" => self.vm.globals_i32.get(57usize).copied(),
            "__c_54" => self.vm.globals_i32.get(58usize).copied(),
            "__c_55" => self.vm.globals_i32.get(59usize).copied(),
            "__c_56" => self.vm.globals_i32.get(60usize).copied(),
            "__c_57" => self.vm.globals_i32.get(61usize).copied(),
            "__c_58" => self.vm.globals_i32.get(62usize).copied(),
            "__c_59" => self.vm.globals_i32.get(63usize).copied(),
            "__c_60" => self.vm.globals_i32.get(64usize).copied(),
            "__c_61" => self.vm.globals_i32.get(65usize).copied(),
            "__c_62" => self.vm.globals_i32.get(66usize).copied(),
            "__c_63" => self.vm.globals_i32.get(67usize).copied(),
            "__c_64" => self.vm.globals_i32.get(68usize).copied(),
            "__c_65" => self.vm.globals_i32.get(69usize).copied(),
            "__c_66" => self.vm.globals_i32.get(70usize).copied(),
            "__c_67" => self.vm.globals_i32.get(71usize).copied(),
            "__c_68" => self.vm.globals_i32.get(72usize).copied(),
            "__c_69" => self.vm.globals_i32.get(73usize).copied(),
            "__c_70" => self.vm.globals_i32.get(74usize).copied(),
            "__c_71" => self.vm.globals_i32.get(75usize).copied(),
            "__c_72" => self.vm.globals_i32.get(76usize).copied(),
            "__c_73" => self.vm.globals_i32.get(77usize).copied(),
            "__c_74" => self.vm.globals_i32.get(78usize).copied(),
            "__c_75" => self.vm.globals_i32.get(79usize).copied(),
            "__c_76" => self.vm.globals_i32.get(80usize).copied(),
            "__c_77" => self.vm.globals_i32.get(81usize).copied(),
            "__c_78" => self.vm.globals_i32.get(82usize).copied(),
            "__c_79" => self.vm.globals_i32.get(83usize).copied(),
            "__c_80" => self.vm.globals_i32.get(84usize).copied(),
            "__c_81" => self.vm.globals_i32.get(85usize).copied(),
            "__c_82" => self.vm.globals_i32.get(86usize).copied(),
            "__c_83" => self.vm.globals_i32.get(87usize).copied(),
            "__c_84" => self.vm.globals_i32.get(88usize).copied(),
            "__c_85" => self.vm.globals_i32.get(89usize).copied(),
            "__c_86" => self.vm.globals_i32.get(90usize).copied(),
            "__c_87" => self.vm.globals_i32.get(91usize).copied(),
            "__c_88" => self.vm.globals_i32.get(92usize).copied(),
            "__c_89" => self.vm.globals_i32.get(93usize).copied(),
            "__c_90" => self.vm.globals_i32.get(94usize).copied(),
            "__c_91" => self.vm.globals_i32.get(95usize).copied(),
            "__c_92" => self.vm.globals_i32.get(96usize).copied(),
            "__c_93" => self.vm.globals_i32.get(97usize).copied(),
            "__c_94" => self.vm.globals_i32.get(98usize).copied(),
            "__c_95" => self.vm.globals_i32.get(99usize).copied(),
            "__c_96" => self.vm.globals_i32.get(100usize).copied(),
            "__c_97" => self.vm.globals_i32.get(101usize).copied(),
            "__c_98" => self.vm.globals_i32.get(102usize).copied(),
            "__c_99" => self.vm.globals_i32.get(103usize).copied(),
            "__c_100" => self.vm.globals_i32.get(104usize).copied(),
            "__c_101" => self.vm.globals_i32.get(105usize).copied(),
            "__c_102" => self.vm.globals_i32.get(106usize).copied(),
            "__c_103" => self.vm.globals_i32.get(107usize).copied(),
            "__c_104" => self.vm.globals_i32.get(108usize).copied(),
            "__c_105" => self.vm.globals_i32.get(109usize).copied(),
            "__c_106" => self.vm.globals_i32.get(110usize).copied(),
            "__c_107" => self.vm.globals_i32.get(111usize).copied(),
            "__c_108" => self.vm.globals_i32.get(112usize).copied(),
            "__c_109" => self.vm.globals_i32.get(113usize).copied(),
            "__c_110" => self.vm.globals_i32.get(114usize).copied(),
            "__c_111" => self.vm.globals_i32.get(115usize).copied(),
            "__c_112" => self.vm.globals_i32.get(116usize).copied(),
            "__c_113" => self.vm.globals_i32.get(117usize).copied(),
            "__c_114" => self.vm.globals_i32.get(118usize).copied(),
            "__c_115" => self.vm.globals_i32.get(119usize).copied(),
            "__c_116" => self.vm.globals_i32.get(120usize).copied(),
            "__c_117" => self.vm.globals_i32.get(121usize).copied(),
            "__c_118" => self.vm.globals_i32.get(122usize).copied(),
            "__c_119" => self.vm.globals_i32.get(123usize).copied(),
            "__c_120" => self.vm.globals_i32.get(124usize).copied(),
            "__c_121" => self.vm.globals_i32.get(125usize).copied(),
            "__c_122" => self.vm.globals_i32.get(126usize).copied(),
            "__c_123" => self.vm.globals_i32.get(127usize).copied(),
            "__c_124" => self.vm.globals_i32.get(128usize).copied(),
            "__c_125" => self.vm.globals_i32.get(129usize).copied(),
            "__c_126" => self.vm.globals_i32.get(130usize).copied(),
            "__c_127" => self.vm.globals_i32.get(131usize).copied(),
            "__c_128" => self.vm.globals_i32.get(132usize).copied(),
            "__c_129" => self.vm.globals_i32.get(133usize).copied(),
            "__c_130" => self.vm.globals_i32.get(134usize).copied(),
            "__c_131" => self.vm.globals_i32.get(135usize).copied(),
            "__c_132" => self.vm.globals_i32.get(136usize).copied(),
            "__c_133" => self.vm.globals_i32.get(137usize).copied(),
            "__c_134" => self.vm.globals_i32.get(138usize).copied(),
            "__c_135" => self.vm.globals_i32.get(139usize).copied(),
            "__c_136" => self.vm.globals_i32.get(140usize).copied(),
            "__c_137" => self.vm.globals_i32.get(141usize).copied(),
            "__c_138" => self.vm.globals_i32.get(142usize).copied(),
            "__c_139" => self.vm.globals_i32.get(143usize).copied(),
            "__c_140" => self.vm.globals_i32.get(144usize).copied(),
            "__c_141" => self.vm.globals_i32.get(145usize).copied(),
            "__c_142" => self.vm.globals_i32.get(146usize).copied(),
            "__c_143" => self.vm.globals_i32.get(147usize).copied(),
            "__c_144" => self.vm.globals_i32.get(148usize).copied(),
            "__c_145" => self.vm.globals_i32.get(149usize).copied(),
            "__c_146" => self.vm.globals_i32.get(150usize).copied(),
            "__c_147" => self.vm.globals_i32.get(151usize).copied(),
            "__c_148" => self.vm.globals_i32.get(152usize).copied(),
            "__c_149" => self.vm.globals_i32.get(153usize).copied(),
            "__c_150" => self.vm.globals_i32.get(154usize).copied(),
            "__c_151" => self.vm.globals_i32.get(155usize).copied(),
            "__c_152" => self.vm.globals_i32.get(156usize).copied(),
            "__c_153" => self.vm.globals_i32.get(157usize).copied(),
            "__c_154" => self.vm.globals_i32.get(158usize).copied(),
            "__c_155" => self.vm.globals_i32.get(159usize).copied(),
            "__c_156" => self.vm.globals_i32.get(160usize).copied(),
            "__c_157" => self.vm.globals_i32.get(161usize).copied(),
            "__c_158" => self.vm.globals_i32.get(162usize).copied(),
            "__c_159" => self.vm.globals_i32.get(163usize).copied(),
            "__c_160" => self.vm.globals_i32.get(164usize).copied(),
            "__c_161" => self.vm.globals_i32.get(165usize).copied(),
            "__c_162" => self.vm.globals_i32.get(166usize).copied(),
            "__c_163" => self.vm.globals_i32.get(167usize).copied(),
            "__c_164" => self.vm.globals_i32.get(168usize).copied(),
            "__c_165" => self.vm.globals_i32.get(169usize).copied(),
            "__c_166" => self.vm.globals_i32.get(170usize).copied(),
            "__c_167" => self.vm.globals_i32.get(171usize).copied(),
            "__c_168" => self.vm.globals_i32.get(172usize).copied(),
            "__c_169" => self.vm.globals_i32.get(173usize).copied(),
            "__c_170" => self.vm.globals_i32.get(174usize).copied(),
            "__c_171" => self.vm.globals_i32.get(175usize).copied(),
            "__c_172" => self.vm.globals_i32.get(176usize).copied(),
            "__c_173" => self.vm.globals_i32.get(177usize).copied(),
            "__c_174" => self.vm.globals_i32.get(178usize).copied(),
            "__c_175" => self.vm.globals_i32.get(179usize).copied(),
            "__c_176" => self.vm.globals_i32.get(180usize).copied(),
            "__c_177" => self.vm.globals_i32.get(181usize).copied(),
            "__c_178" => self.vm.globals_i32.get(182usize).copied(),
            "__c_179" => self.vm.globals_i32.get(183usize).copied(),
            "__c_180" => self.vm.globals_i32.get(184usize).copied(),
            "__c_181" => self.vm.globals_i32.get(185usize).copied(),
            "__c_182" => self.vm.globals_i32.get(186usize).copied(),
            "__c_183" => self.vm.globals_i32.get(187usize).copied(),
            "__c_184" => self.vm.globals_i32.get(188usize).copied(),
            "__c_185" => self.vm.globals_i32.get(189usize).copied(),
            "__c_186" => self.vm.globals_i32.get(190usize).copied(),
            "__c_187" => self.vm.globals_i32.get(191usize).copied(),
            "__c_188" => self.vm.globals_i32.get(192usize).copied(),
            "__c_189" => self.vm.globals_i32.get(193usize).copied(),
            "__c_190" => self.vm.globals_i32.get(194usize).copied(),
            "__c_191" => self.vm.globals_i32.get(195usize).copied(),
            "__c_192" => self.vm.globals_i32.get(196usize).copied(),
            "__c_193" => self.vm.globals_i32.get(197usize).copied(),
            "__c_194" => self.vm.globals_i32.get(198usize).copied(),
            "__c_195" => self.vm.globals_i32.get(199usize).copied(),
            "__c_196" => self.vm.globals_i32.get(200usize).copied(),
            "__c_197" => self.vm.globals_i32.get(201usize).copied(),
            "__c_198" => self.vm.globals_i32.get(202usize).copied(),
            "__c_199" => self.vm.globals_i32.get(203usize).copied(),
            "__c_200" => self.vm.globals_i32.get(204usize).copied(),
            "__c_201" => self.vm.globals_i32.get(205usize).copied(),
            "__c_202" => self.vm.globals_i32.get(206usize).copied(),
            "__c_203" => self.vm.globals_i32.get(207usize).copied(),
            "__c_204" => self.vm.globals_i32.get(208usize).copied(),
            "__c_205" => self.vm.globals_i32.get(209usize).copied(),
            "__c_206" => self.vm.globals_i32.get(210usize).copied(),
            "__c_207" => self.vm.globals_i32.get(211usize).copied(),
            "__c_208" => self.vm.globals_i32.get(212usize).copied(),
            "__c_209" => self.vm.globals_i32.get(213usize).copied(),
            "__c_210" => self.vm.globals_i32.get(214usize).copied(),
            "__c_211" => self.vm.globals_i32.get(215usize).copied(),
            "__c_212" => self.vm.globals_i32.get(216usize).copied(),
            "__c_213" => self.vm.globals_i32.get(217usize).copied(),
            "__c_214" => self.vm.globals_i32.get(218usize).copied(),
            "__c_215" => self.vm.globals_i32.get(219usize).copied(),
            "__c_216" => self.vm.globals_i32.get(220usize).copied(),
            "__c_217" => self.vm.globals_i32.get(221usize).copied(),
            "__c_218" => self.vm.globals_i32.get(222usize).copied(),
            "__c_219" => self.vm.globals_i32.get(223usize).copied(),
            "__c_220" => self.vm.globals_i32.get(224usize).copied(),
            "__c_221" => self.vm.globals_i32.get(225usize).copied(),
            "__c_222" => self.vm.globals_i32.get(226usize).copied(),
            "__c_223" => self.vm.globals_i32.get(227usize).copied(),
            "__c_224" => self.vm.globals_i32.get(228usize).copied(),
            "__c_225" => self.vm.globals_i32.get(229usize).copied(),
            "__c_226" => self.vm.globals_i32.get(230usize).copied(),
            "__c_227" => self.vm.globals_i32.get(231usize).copied(),
            "__c_228" => self.vm.globals_i32.get(232usize).copied(),
            "__c_229" => self.vm.globals_i32.get(233usize).copied(),
            "__c_230" => self.vm.globals_i32.get(234usize).copied(),
            "__c_231" => self.vm.globals_i32.get(235usize).copied(),
            "__c_232" => self.vm.globals_i32.get(236usize).copied(),
            "__c_233" => self.vm.globals_i32.get(237usize).copied(),
            "__c_234" => self.vm.globals_i32.get(238usize).copied(),
            "__c_235" => self.vm.globals_i32.get(239usize).copied(),
            "__c_236" => self.vm.globals_i32.get(240usize).copied(),
            "__c_237" => self.vm.globals_i32.get(241usize).copied(),
            "__c_238" => self.vm.globals_i32.get(242usize).copied(),
            "__c_239" => self.vm.globals_i32.get(243usize).copied(),
            "__c_240" => self.vm.globals_i32.get(244usize).copied(),
            "__c_241" => self.vm.globals_i32.get(245usize).copied(),
            "__c_242" => self.vm.globals_i32.get(246usize).copied(),
            "__c_243" => self.vm.globals_i32.get(247usize).copied(),
            "__c_244" => self.vm.globals_i32.get(248usize).copied(),
            "__c_245" => self.vm.globals_i32.get(249usize).copied(),
            "__c_246" => self.vm.globals_i32.get(250usize).copied(),
            "__c_247" => self.vm.globals_i32.get(251usize).copied(),
            "__c_248" => self.vm.globals_i32.get(252usize).copied(),
            "__c_249" => self.vm.globals_i32.get(253usize).copied(),
            "__c_250" => self.vm.globals_i32.get(254usize).copied(),
            "__c_251" => self.vm.globals_i32.get(255usize).copied(),
            "__c_252" => self.vm.globals_i32.get(256usize).copied(),
            "__c_253" => self.vm.globals_i32.get(257usize).copied(),
            "__c_254" => self.vm.globals_i32.get(258usize).copied(),
            "__c_255" => self.vm.globals_i32.get(259usize).copied(),
            "__c_256" => self.vm.globals_i32.get(260usize).copied(),
            "__c_257" => self.vm.globals_i32.get(261usize).copied(),
            "__c_258" => self.vm.globals_i32.get(262usize).copied(),
            "__c_259" => self.vm.globals_i32.get(263usize).copied(),
            "__c_260" => self.vm.globals_i32.get(264usize).copied(),
            "__c_261" => self.vm.globals_i32.get(265usize).copied(),
            "__c_262" => self.vm.globals_i32.get(266usize).copied(),
            "__c_263" => self.vm.globals_i32.get(267usize).copied(),
            "__c_264" => self.vm.globals_i32.get(268usize).copied(),
            "__c_265" => self.vm.globals_i32.get(269usize).copied(),
            "__c_266" => self.vm.globals_i32.get(270usize).copied(),
            "__c_267" => self.vm.globals_i32.get(271usize).copied(),
            "__c_268" => self.vm.globals_i32.get(272usize).copied(),
            "__c_269" => self.vm.globals_i32.get(273usize).copied(),
            "__c_270" => self.vm.globals_i32.get(274usize).copied(),
            "__c_271" => self.vm.globals_i32.get(275usize).copied(),
            "__c_272" => self.vm.globals_i32.get(276usize).copied(),
            "__c_273" => self.vm.globals_i32.get(277usize).copied(),
            "__c_274" => self.vm.globals_i32.get(278usize).copied(),
            "__c_275" => self.vm.globals_i32.get(279usize).copied(),
            "__c_276" => self.vm.globals_i32.get(280usize).copied(),
            "__c_277" => self.vm.globals_i32.get(281usize).copied(),
            "__c_278" => self.vm.globals_i32.get(282usize).copied(),
            "__c_279" => self.vm.globals_i32.get(283usize).copied(),
            "__c_280" => self.vm.globals_i32.get(284usize).copied(),
            "__c_281" => self.vm.globals_i32.get(285usize).copied(),
            "__c_282" => self.vm.globals_i32.get(286usize).copied(),
            "__c_283" => self.vm.globals_i32.get(287usize).copied(),
            "__c_284" => self.vm.globals_i32.get(288usize).copied(),
            "__c_285" => self.vm.globals_i32.get(289usize).copied(),
            "__c_286" => self.vm.globals_i32.get(290usize).copied(),
            "__c_287" => self.vm.globals_i32.get(291usize).copied(),
            "__c_288" => self.vm.globals_i32.get(292usize).copied(),
            "__c_289" => self.vm.globals_i32.get(293usize).copied(),
            "__c_290" => self.vm.globals_i32.get(294usize).copied(),
            "__c_291" => self.vm.globals_i32.get(295usize).copied(),
            "__c_292" => self.vm.globals_i32.get(296usize).copied(),
            "__c_293" => self.vm.globals_i32.get(297usize).copied(),
            "__c_294" => self.vm.globals_i32.get(298usize).copied(),
            "__c_295" => self.vm.globals_i32.get(299usize).copied(),
            "__c_296" => self.vm.globals_i32.get(300usize).copied(),
            "__c_297" => self.vm.globals_i32.get(301usize).copied(),
            "__c_298" => self.vm.globals_i32.get(302usize).copied(),
            "__c_299" => self.vm.globals_i32.get(303usize).copied(),
            "__c_300" => self.vm.globals_i32.get(304usize).copied(),
            "__c_301" => self.vm.globals_i32.get(305usize).copied(),
            "__c_302" => self.vm.globals_i32.get(306usize).copied(),
            "__c_303" => self.vm.globals_i32.get(307usize).copied(),
            "__c_304" => self.vm.globals_i32.get(308usize).copied(),
            "__c_305" => self.vm.globals_i32.get(309usize).copied(),
            "__c_306" => self.vm.globals_i32.get(310usize).copied(),
            "__c_307" => self.vm.globals_i32.get(311usize).copied(),
            "__c_308" => self.vm.globals_i32.get(312usize).copied(),
            "__c_309" => self.vm.globals_i32.get(313usize).copied(),
            "__c_310" => self.vm.globals_i32.get(314usize).copied(),
            "__c_311" => self.vm.globals_i32.get(315usize).copied(),
            "__c_312" => self.vm.globals_i32.get(316usize).copied(),
            "__c_313" => self.vm.globals_i32.get(317usize).copied(),
            "__c_314" => self.vm.globals_i32.get(318usize).copied(),
            "__c_315" => self.vm.globals_i32.get(319usize).copied(),
            "__c_316" => self.vm.globals_i32.get(320usize).copied(),
            "__c_317" => self.vm.globals_i32.get(321usize).copied(),
            "__c_318" => self.vm.globals_i32.get(322usize).copied(),
            "__c_319" => self.vm.globals_i32.get(323usize).copied(),
            "__c_320" => self.vm.globals_i32.get(324usize).copied(),
            "__c_321" => self.vm.globals_i32.get(325usize).copied(),
            "__c_322" => self.vm.globals_i32.get(326usize).copied(),
            "__c_323" => self.vm.globals_i32.get(327usize).copied(),
            "__c_324" => self.vm.globals_i32.get(328usize).copied(),
            "__c_325" => self.vm.globals_i32.get(329usize).copied(),
            "__c_326" => self.vm.globals_i32.get(330usize).copied(),
            "__c_327" => self.vm.globals_i32.get(331usize).copied(),
            "__c_328" => self.vm.globals_i32.get(332usize).copied(),
            "__c_329" => self.vm.globals_i32.get(333usize).copied(),
            "__c_330" => self.vm.globals_i32.get(334usize).copied(),
            "__c_331" => self.vm.globals_i32.get(335usize).copied(),
            "__c_332" => self.vm.globals_i32.get(336usize).copied(),
            "__c_333" => self.vm.globals_i32.get(337usize).copied(),
            "__c_334" => self.vm.globals_i32.get(338usize).copied(),
            "__c_335" => self.vm.globals_i32.get(339usize).copied(),
            "__c_336" => self.vm.globals_i32.get(340usize).copied(),
            "__c_337" => self.vm.globals_i32.get(341usize).copied(),
            "__c_338" => self.vm.globals_i32.get(342usize).copied(),
            "__c_339" => self.vm.globals_i32.get(343usize).copied(),
            "__c_340" => self.vm.globals_i32.get(344usize).copied(),
            "__c_341" => self.vm.globals_i32.get(345usize).copied(),
            "__c_342" => self.vm.globals_i32.get(346usize).copied(),
            "__c_343" => self.vm.globals_i32.get(347usize).copied(),
            "__c_344" => self.vm.globals_i32.get(348usize).copied(),
            "__c_345" => self.vm.globals_i32.get(349usize).copied(),
            "__c_346" => self.vm.globals_i32.get(350usize).copied(),
            "__c_347" => self.vm.globals_i32.get(351usize).copied(),
            "__c_348" => self.vm.globals_i32.get(352usize).copied(),
            "__c_349" => self.vm.globals_i32.get(353usize).copied(),
            "__c_350" => self.vm.globals_i32.get(354usize).copied(),
            "__c_351" => self.vm.globals_i32.get(355usize).copied(),
            "__c_352" => self.vm.globals_i32.get(356usize).copied(),
            "__c_353" => self.vm.globals_i32.get(357usize).copied(),
            "__c_354" => self.vm.globals_i32.get(358usize).copied(),
            "__c_355" => self.vm.globals_i32.get(359usize).copied(),
            "__c_356" => self.vm.globals_i32.get(360usize).copied(),
            "__c_357" => self.vm.globals_i32.get(361usize).copied(),
            "__c_358" => self.vm.globals_i32.get(362usize).copied(),
            "__c_359" => self.vm.globals_i32.get(363usize).copied(),
            "__c_360" => self.vm.globals_i32.get(364usize).copied(),
            "__c_361" => self.vm.globals_i32.get(365usize).copied(),
            "__c_362" => self.vm.globals_i32.get(366usize).copied(),
            "__c_363" => self.vm.globals_i32.get(367usize).copied(),
            "__c_364" => self.vm.globals_i32.get(368usize).copied(),
            "__c_365" => self.vm.globals_i32.get(369usize).copied(),
            "__c_366" => self.vm.globals_i32.get(370usize).copied(),
            "__c_367" => self.vm.globals_i32.get(371usize).copied(),
            "__c_368" => self.vm.globals_i32.get(372usize).copied(),
            "__c_369" => self.vm.globals_i32.get(373usize).copied(),
            "__c_370" => self.vm.globals_i32.get(374usize).copied(),
            "__c_371" => self.vm.globals_i32.get(375usize).copied(),
            "__c_372" => self.vm.globals_i32.get(376usize).copied(),
            "__c_373" => self.vm.globals_i32.get(377usize).copied(),
            "__c_374" => self.vm.globals_i32.get(378usize).copied(),
            "__c_375" => self.vm.globals_i32.get(379usize).copied(),
            "__c_376" => self.vm.globals_i32.get(380usize).copied(),
            "__c_377" => self.vm.globals_i32.get(381usize).copied(),
            "__c_378" => self.vm.globals_i32.get(382usize).copied(),
            "__c_379" => self.vm.globals_i32.get(383usize).copied(),
            "__c_380" => self.vm.globals_i32.get(384usize).copied(),
            "__c_381" => self.vm.globals_i32.get(385usize).copied(),
            "__c_382" => self.vm.globals_i32.get(386usize).copied(),
            "__c_383" => self.vm.globals_i32.get(387usize).copied(),
            "__c_384" => self.vm.globals_i32.get(388usize).copied(),
            "__c_385" => self.vm.globals_i32.get(389usize).copied(),
            "__c_386" => self.vm.globals_i32.get(390usize).copied(),
            "__c_387" => self.vm.globals_i32.get(391usize).copied(),
            "__c_388" => self.vm.globals_i32.get(392usize).copied(),
            "__c_389" => self.vm.globals_i32.get(393usize).copied(),
            "__c_390" => self.vm.globals_i32.get(394usize).copied(),
            "__c_391" => self.vm.globals_i32.get(395usize).copied(),
            "__c_392" => self.vm.globals_i32.get(396usize).copied(),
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

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_2_CALLEES: &[usize] = &[0usize];
const FN_3_CALLEES: &[usize] = &[0usize];
const FN_4_CALLEES: &[usize] = &[0usize];
const FN_5_CALLEES: &[usize] = &[0usize];
const FN_6_CALLEES: &[usize] = &[0usize];
const FN_10_CALLEES: &[usize] = &[1usize, 0usize];
const FN_11_GLOBALS: &[usize] = &[8usize];
const FN_11_CALLEES: &[usize] = &[1usize, 1usize, 3usize];
const FN_12_GLOBALS: &[usize] = &[8usize];
const FN_12_CALLEES: &[usize] = &[0usize];
const FN_13_GLOBALS: &[usize] = &[5usize, 4usize, 6usize];
const FN_14_GLOBALS: &[usize] = &[2usize, 3usize, 4usize];
const FN_14_CALLEES: &[usize] = &[2usize];
const FN_15_GLOBALS: &[usize] = &[2usize, 3usize, 4usize];
const FN_15_CALLEES: &[usize] = &[2usize];
const FN_16_CALLEES: &[usize] = &[1usize];
const FN_17_GLOBALS: &[usize] = &[2usize, 3usize, 4usize];
const FN_17_CALLEES: &[usize] = &[2usize, 0usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize];
const FN_20_CALLEES: &[usize] = &[3usize];
const FN_21_CALLEES: &[usize] = &[1usize];
const FN_22_CALLEES: &[usize] = &[4usize, 0usize];
const FN_23_CALLEES: &[usize] = &[0usize, 4usize, 0usize];
const FN_24_GLOBALS: &[usize] = &[4usize];
const FN_24_CALLEES: &[usize] = &[2usize];
const FN_25_GLOBALS: &[usize] = &[4usize];
const FN_25_CALLEES: &[usize] = &[2usize, 1usize];
const FN_26_GLOBALS: &[usize] = &[2usize, 3usize, 10usize];
const FN_26_CALLEES: &[usize] = &[2usize, 1usize, 1usize, 0usize, 2usize];
const FN_27_GLOBALS: &[usize] = &[4usize, 7usize, 8usize, 9usize];
const FN_27_CALLEES: &[usize] = &[2usize, 3usize, 1usize, 4usize, 0usize];
const FN_28_GLOBALS: &[usize] = &[4usize, 9usize];
const FN_28_CALLEES: &[usize] = &[2usize];
const FN_29_CALLEES: &[usize] = &[1usize, 0usize];
const FN_30_GLOBALS: &[usize] = &[4usize, 9usize, 7usize, 8usize];
const FN_30_CALLEES: &[usize] = &[2usize, 4usize, 2usize, 0usize, 0usize, 5usize];
const FN_31_GLOBALS: &[usize] = &[4usize, 9usize, 8usize];
const FN_31_CALLEES: &[usize] = &[2usize, 3usize, 1usize, 1usize, 0usize, 2usize, 0usize, 0usize, 0usize, 4usize];
const FN_32_GLOBALS: &[usize] = &[11usize];
const FN_32_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_33_GLOBALS: &[usize] = &[11usize];
const FN_33_CALLEES: &[usize] = &[6usize, 2usize, 0usize, 2usize];
const FN_34_CALLEES: &[usize] = &[6usize, 1usize, 4usize, 1usize, 0usize];
const FN_35_GLOBALS: &[usize] = &[12usize];
const FN_35_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_36_GLOBALS: &[usize] = &[12usize];
const FN_36_CALLEES: &[usize] = &[7usize, 2usize, 0usize, 2usize];
const FN_37_GLOBALS: &[usize] = &[12usize];
const FN_37_CALLEES: &[usize] = &[0usize];
const FN_38_GLOBALS: &[usize] = &[10usize, 9usize];
const FN_38_CALLEES: &[usize] = &[2usize, 0usize];
const FN_39_GLOBALS: &[usize] = &[8usize, 4usize, 7usize, 9usize];
const FN_39_CALLEES: &[usize] = &[1usize, 2usize, 8usize, 2usize, 1usize, 3usize, 1usize, 0usize, 4usize, 2usize, 0usize, 0usize, 7usize, 2usize, 0usize, 0usize];
const FN_40_GLOBALS: &[usize] = &[9usize];
const FN_40_CALLEES: &[usize] = &[0usize, 9usize];
const FN_41_GLOBALS: &[usize] = &[4usize, 9usize];
const FN_41_CALLEES: &[usize] = &[2usize, 3usize, 5usize, 1usize, 0usize];
const FN_42_GLOBALS: &[usize] = &[9usize];
const FN_42_CALLEES: &[usize] = &[0usize, 2usize, 9usize, 6usize];
const FN_43_CALLEES: &[usize] = &[7usize, 0usize];
const FN_44_GLOBALS: &[usize] = &[13usize];
const FN_44_CALLEES: &[usize] = &[1usize, 0usize, 7usize];
const FN_45_GLOBALS: &[usize] = &[14usize];
const FN_45_CALLEES: &[usize] = &[0usize, 2usize];
const FN_48_CALLEES: &[usize] = &[4usize];
const FN_51_GLOBALS: &[usize] = &[14usize];
const FN_51_CALLEES: &[usize] = &[2usize, 0usize, 0usize, 2usize];
const FN_52_GLOBALS: &[usize] = &[14usize];
const FN_52_CALLEES: &[usize] = &[2usize, 0usize, 0usize, 2usize];
const FN_53_CALLEES: &[usize] = &[10usize];
const FN_54_GLOBALS: &[usize] = &[8usize];
const FN_54_CALLEES: &[usize] = &[1usize, 1usize, 1usize, 4usize];
const FN_55_GLOBALS: &[usize] = &[8usize];
const FN_55_CALLEES: &[usize] = &[1usize, 1usize, 1usize, 1usize, 4usize];
const FN_56_GLOBALS: &[usize] = &[6usize, 8usize, 5usize];
const FN_56_CALLEES: &[usize] = &[3usize, 1usize];
const FN_57_GLOBALS: &[usize] = &[8usize];
const FN_57_CALLEES: &[usize] = &[2usize, 3usize, 7usize];
const FN_58_GLOBALS: &[usize] = &[9usize];
const FN_58_CALLEES: &[usize] = &[2usize, 5usize, 7usize];
const FN_59_GLOBALS: &[usize] = &[2usize, 3usize, 9usize];
const FN_59_CALLEES: &[usize] = &[0usize, 5usize];
const FN_60_GLOBALS: &[usize] = &[9usize, 8usize];
const FN_60_CALLEES: &[usize] = &[3usize, 0usize, 1usize, 1usize, 2usize, 2usize, 2usize, 9usize];
const FN_61_CALLEES: &[usize] = &[1usize, 0usize, 0usize];
const FN_62_CALLEES: &[usize] = &[10usize, 1usize, 1usize, 1usize, 0usize];
const FN_63_CALLEES: &[usize] = &[1usize];
const FN_64_GLOBALS: &[usize] = &[26usize];
const FN_64_CALLEES: &[usize] = &[0usize, 2usize];
const FN_65_GLOBALS: &[usize] = &[26usize];
const FN_66_GLOBALS: &[usize] = &[8usize];
const FN_66_CALLEES: &[usize] = &[0usize, 3usize, 8usize, 11usize, 5usize, 1usize, 2usize, 2usize, 3usize, 3usize, 16usize, 4usize, 1usize];
const FN_67_GLOBALS: &[usize] = &[8usize];
const FN_67_CALLEES: &[usize] = &[1usize, 1usize, 5usize, 18usize, 3usize, 0usize, 11usize, 2usize, 3usize, 5usize, 2usize, 3usize, 16usize, 4usize, 1usize];
const FN_70_GLOBALS: &[usize] = &[9usize, 8usize, 17usize, 4usize, 26usize];
const FN_70_CALLEES: &[usize] = &[3usize, 0usize, 12usize, 13usize, 11usize, 1usize, 2usize, 2usize, 1usize, 10usize, 9usize, 2usize, 5usize, 8usize, 14usize, 15usize, 0usize, 9usize, 10usize];
const FN_71_GLOBALS: &[usize] = &[8usize, 9usize, 15usize, 22usize];
const FN_71_CALLEES: &[usize] = &[1usize, 0usize, 1usize, 3usize, 6usize, 2usize, 9usize, 5usize, 2usize, 8usize, 11usize, 2usize, 16usize, 14usize];
const FN_72_CALLEES: &[usize] = &[1usize];
const FN_73_CALLEES: &[usize] = &[1usize];
const FN_74_GLOBALS: &[usize] = &[14usize, 15usize, 16usize];
const FN_74_CALLEES: &[usize] = &[1usize, 5usize, 0usize, 3usize, 4usize];
const FN_75_GLOBALS: &[usize] = &[16usize];
const FN_75_CALLEES: &[usize] = &[0usize, 0usize];
const FN_76_GLOBALS: &[usize] = &[16usize];
const FN_76_CALLEES: &[usize] = &[0usize, 0usize];
const FN_77_GLOBALS: &[usize] = &[16usize];
const FN_77_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_78_GLOBALS: &[usize] = &[16usize, 15usize];
const FN_78_CALLEES: &[usize] = &[0usize, 2usize, 0usize];
const FN_79_GLOBALS: &[usize] = &[16usize, 15usize];
const FN_79_CALLEES: &[usize] = &[0usize, 2usize, 0usize];
const FN_80_GLOBALS: &[usize] = &[16usize];
const FN_80_CALLEES: &[usize] = &[3usize, 0usize, 2usize, 0usize, 3usize, 4usize];
const FN_81_GLOBALS: &[usize] = &[16usize];
const FN_81_CALLEES: &[usize] = &[4usize, 0usize, 2usize, 0usize, 3usize];
const FN_82_CALLEES: &[usize] = &[10usize, 0usize, 11usize, 4usize, 8usize, 5usize];
const FN_83_GLOBALS: &[usize] = &[14usize, 15usize];
const FN_83_CALLEES: &[usize] = &[0usize];
const FN_84_GLOBALS: &[usize] = &[14usize, 15usize];
const FN_84_CALLEES: &[usize] = &[0usize];
const FN_85_GLOBALS: &[usize] = &[14usize];
const FN_85_CALLEES: &[usize] = &[0usize, 12usize];
const FN_86_GLOBALS: &[usize] = &[14usize, 15usize];
const FN_86_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 5usize];
const FN_87_CALLEES: &[usize] = &[2usize, 0usize];
const FN_88_GLOBALS: &[usize] = &[16usize];
const FN_88_CALLEES: &[usize] = &[4usize, 3usize, 0usize, 2usize, 0usize];
const FN_89_GLOBALS: &[usize] = &[16usize, 15usize, 8usize];
const FN_89_CALLEES: &[usize] = &[2usize, 0usize, 3usize, 16usize, 12usize, 0usize, 0usize, 14usize, 8usize, 2usize, 3usize, 12usize, 3usize, 1usize, 1usize, 15usize, 1usize, 5usize, 3usize, 1usize, 4usize, 5usize, 8usize];
const FN_90_GLOBALS: &[usize] = &[16usize];
const FN_90_CALLEES: &[usize] = &[0usize, 2usize, 0usize];
const FN_91_GLOBALS: &[usize] = &[16usize];
const FN_91_CALLEES: &[usize] = &[1usize, 0usize, 2usize, 0usize, 3usize];
const FN_92_CALLEES: &[usize] = &[2usize, 0usize];
const FN_93_GLOBALS: &[usize] = &[16usize];
const FN_93_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 6usize];
const FN_94_GLOBALS: &[usize] = &[16usize];
const FN_94_CALLEES: &[usize] = &[0usize, 0usize, 2usize, 0usize, 3usize];
const FN_95_CALLEES: &[usize] = &[0usize, 1usize];
const FN_96_CALLEES: &[usize] = &[2usize, 0usize, 2usize];
const FN_97_CALLEES: &[usize] = &[2usize, 2usize];
const FN_98_CALLEES: &[usize] = &[4usize];
const FN_99_CALLEES: &[usize] = &[4usize, 0usize];
const FN_100_CALLEES: &[usize] = &[4usize];
const FN_101_CALLEES: &[usize] = &[4usize, 0usize];
const FN_102_CALLEES: &[usize] = &[4usize, 1usize];
const FN_103_CALLEES: &[usize] = &[4usize, 1usize];
const FN_104_CALLEES: &[usize] = &[4usize, 0usize];
const FN_105_CALLEES: &[usize] = &[4usize, 0usize];
const FN_106_GLOBALS: &[usize] = &[8usize];
const FN_106_CALLEES: &[usize] = &[2usize, 1usize, 4usize, 0usize, 0usize, 0usize];
const FN_107_GLOBALS: &[usize] = &[11usize, 12usize, 8usize];
const FN_107_CALLEES: &[usize] = &[1usize, 4usize, 2usize, 0usize, 0usize, 0usize];
const FN_108_GLOBALS: &[usize] = &[17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize];
const FN_108_CALLEES: &[usize] = &[0usize, 1usize, 8usize];
const FN_109_GLOBALS: &[usize] = &[17usize, 18usize, 20usize, 19usize, 21usize, 8usize];
const FN_109_CALLEES: &[usize] = &[4usize, 13usize, 0usize, 5usize, 17usize, 6usize, 6usize, 7usize, 7usize, 1usize, 14usize, 2usize];
const FN_110_CALLEES: &[usize] = &[7usize, 1usize];
const FN_111_CALLEES: &[usize] = &[6usize, 7usize, 1usize];
const FN_112_CALLEES: &[usize] = &[1usize];
const FN_113_CALLEES: &[usize] = &[1usize];
const FN_114_GLOBALS: &[usize] = &[14usize];
const FN_114_CALLEES: &[usize] = &[12usize, 6usize, 0usize, 6usize, 7usize, 0usize, 7usize, 1usize, 6usize, 15usize];
const FN_115_GLOBALS: &[usize] = &[14usize, 8usize, 15usize];
const FN_115_CALLEES: &[usize] = &[12usize, 0usize, 1usize, 8usize, 13usize, 0usize, 5usize, 6usize, 6usize, 7usize, 7usize, 4usize, 5usize, 17usize, 1usize, 2usize, 8usize, 4usize, 14usize, 2usize];
const FN_116_GLOBALS: &[usize] = &[25usize];
const FN_117_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_118_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_119_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_120_CALLEES: &[usize] = &[10usize, 0usize, 2usize];
const FN_121_CALLEES: &[usize] = &[2usize, 1usize, 0usize, 2usize];
const FN_122_CALLEES: &[usize] = &[10usize, 11usize, 2usize, 0usize, 16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 2usize, 0usize];
const FN_124_CALLEES: &[usize] = &[16usize, 2usize, 0usize, 11usize, 1usize, 4usize, 0usize, 10usize, 9usize];
const FN_125_GLOBALS: &[usize] = &[14usize, 15usize];
const FN_125_CALLEES: &[usize] = &[10usize, 14usize, 2usize, 0usize, 0usize, 11usize, 5usize, 4usize, 8usize, 4usize, 8usize, 2usize, 9usize, 6usize, 2usize, 1usize, 2usize];
const FN_126_GLOBALS: &[usize] = &[17usize, 20usize];
const FN_126_CALLEES: &[usize] = &[6usize];
const FN_127_CALLEES: &[usize] = &[3usize, 6usize, 1usize, 6usize, 7usize];
const FN_128_CALLEES: &[usize] = &[6usize, 3usize, 1usize, 7usize];
const FN_129_GLOBALS: &[usize] = &[14usize];
const FN_129_CALLEES: &[usize] = &[4usize, 0usize, 4usize, 17usize, 7usize, 6usize, 2usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[21usize, 12usize, 8usize];
const FN_130_CALLEES: &[usize] = &[2usize, 1usize, 0usize, 14usize, 3usize, 3usize, 10usize, 11usize, 2usize, 4usize, 9usize, 0usize, 0usize, 0usize, 12usize, 17usize, 7usize, 6usize, 1usize, 8usize, 12usize, 1usize, 14usize, 6usize];
const FN_131_GLOBALS: &[usize] = &[15usize, 14usize, 17usize, 20usize];
const FN_131_CALLEES: &[usize] = &[7usize, 3usize, 2usize, 4usize, 17usize, 6usize, 6usize, 1usize, 10usize, 14usize, 3usize, 12usize, 4usize, 5usize, 2usize, 1usize, 0usize, 2usize, 3usize, 0usize, 11usize, 8usize, 5usize, 4usize, 8usize, 4usize, 2usize, 5usize, 7usize, 8usize, 20usize, 2usize, 0usize, 5usize, 13usize, 19usize, 9usize, 6usize, 2usize, 6usize, 7usize, 0usize, 1usize, 0usize, 6usize, 7usize, 15usize];
const FN_132_GLOBALS: &[usize] = &[17usize, 8usize, 22usize, 24usize, 20usize];
const FN_132_CALLEES: &[usize] = &[3usize, 13usize, 0usize, 5usize, 1usize, 2usize, 0usize, 1usize, 0usize, 2usize, 11usize, 1usize, 4usize, 6usize, 17usize, 18usize, 14usize, 6usize, 14usize, 2usize];
const FN_133_CALLEES: &[usize] = &[10usize, 14usize, 1usize, 6usize, 16usize, 2usize, 0usize, 11usize];
const FN_134_CALLEES: &[usize] = &[1usize, 1usize, 0usize, 18usize, 14usize, 6usize];
const FN_135_GLOBALS: &[usize] = &[22usize, 23usize, 17usize, 20usize, 16usize, 24usize, 8usize];
const FN_135_CALLEES: &[usize] = &[13usize, 6usize, 7usize, 6usize, 7usize, 17usize, 2usize, 0usize, 6usize, 14usize, 2usize];
const FN_136_GLOBALS: &[usize] = &[16usize];
const FN_136_CALLEES: &[usize] = &[2usize, 0usize, 1usize];
const FN_137_GLOBALS: &[usize] = &[16usize, 22usize, 24usize, 8usize];
const FN_137_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 10usize, 0usize, 0usize, 8usize, 13usize, 6usize, 4usize, 17usize, 7usize, 1usize, 14usize, 2usize];
const FN_138_GLOBALS: &[usize] = &[1usize, 0usize, 2usize, 3usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 22usize, 25usize, 26usize, 8usize];
const FN_138_CALLEES: &[usize] = &[1usize, 2usize, 1usize, 0usize, 11usize, 2usize, 6usize, 5usize, 7usize, 8usize, 9usize, 10usize, 17usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_97792::ChunkFns::f_c3c38438e718, step: None, globals: FN_31_GLOBALS, callees: FN_31_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_b328a5b3de62, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_93892::ChunkFns::f_9693212ca01e, step: None, globals: FN_42_GLOBALS, callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_74a18af904ea, step: None, globals: FN_33_GLOBALS, callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_f10e8e8f4563, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_80919163decd, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_8e46b6a222d4, step: None, globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_ef670a0e1ea9, step: None, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_93892::ChunkFns::f_1e02297f31e0, step: None, globals: FN_38_GLOBALS, callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_93892::ChunkFns::f_f1b6af93fb32, step: None, globals: FN_40_GLOBALS, callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_dd1241fe6cf1, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d4c025762b43, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292_1::ChunkFns::f_9b191e5adcb6, step: None, globals: &[], callees: FN_133_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d74503624918, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_98092::ChunkFns::f_172145690ed3, step: None, globals: FN_24_GLOBALS, callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_97792::ChunkFns::f_21f91789f452, step: None, globals: FN_30_GLOBALS, callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_f650b1f6d5c0, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_2cefce4c8322, step: None, globals: FN_79_GLOBALS, callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_68175a62c5a3, step: None, globals: &[], callees: FN_96_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_93892::ChunkFns::f_8f08ffff3228, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_45b261bd149a, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d6fb1459d2b3, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_6377459a1ca7, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_606531429a4e, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_c2993c3ab370, step: None, globals: &[], callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292_1::ChunkFns::f_ee5b9a1e2cca, step: None, globals: &[], callees: FN_134_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_faf19bb46630, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_804bcb3bffee, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_93892::ChunkFns::f_765e3b6725b0, step: None, globals: FN_41_GLOBALS, callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_40357722214e, step: None, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_5b69924e2be0, step: None, globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_df482d2d4cc0, step: None, globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_bb59402bccbb, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_0d0ddbfe6d4f, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_28a69e9e59e1, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_6603129d973c, step: None, globals: &[], callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d1bc781a1309, step: None, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_a76e9b576c20, step: None, globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_f6d2ef4f3f2e, step: None, globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_a9d342bdedeb, step: None, globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_93892::ChunkFns::f_f73f93983f9b, step: None, globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_88cb85784892, step: None, globals: &[], callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_e7a4044f0d2b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_6541423a5010, step: None, globals: FN_37_GLOBALS, callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_e53557bf66a6, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_011102bec156, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_fe7dfe4056d1, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_4b11a8dbace7, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_8460c144a146, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_91b951481d84, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d2638538dd5c, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_7895da414518, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_eee47244ffea, step: None, globals: FN_13_GLOBALS, callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_33d9397a9e62, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_98092::ChunkFns::f_d86ce0c20d7c, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_91b30e1f73f6, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_da980388ffdf, step: None, globals: FN_32_GLOBALS, callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_da980388ffdf, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_e685034a7b1f, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_97792::ChunkFns::f_eb4ee661b118, step: None, globals: FN_39_GLOBALS, callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_5a3faeac83cc, step: None, globals: FN_51_GLOBALS, callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_3a91befe1b31, step: None, globals: FN_52_GLOBALS, callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_83d5ea6a9bd3, step: None, globals: FN_76_GLOBALS, callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_1b5aea5d3300, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_2bdf5cb96add, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_2a1d617e2b9b, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_a331f6832599, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_1e3cab512a1f, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_3df5410cdbc6, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92692::ChunkFns::f_4a4290f34e37, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d2c9e892a39b, step: None, globals: &[], callees: FN_127_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_547390343290, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_fa53cbc8b8e2, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_fd23c86481e8, step: None, globals: &[], callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_330cc54dfe5f, step: None, globals: &[], callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_64a505d9058e, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_b33e5c55e33b, step: None, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_b287ad8aff73, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_6578888fa82d, step: None, globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_93892::ChunkFns::f_1686503eea96, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d9114871321c, step: None, globals: FN_12_GLOBALS, callees: FN_12_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_9f0cfe077918, step: None, globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_b6465afc5c04, step: None, globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_04ab383a59ff, step: None, globals: &[], callees: FN_103_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_4ebacdfe8a59, step: None, globals: FN_0_GLOBALS, callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d75d23feed4c, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_28c9f00dfafe, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_966d8361bd59, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_e6f145d2611f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_33b48f17c740, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d421a00c320b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_50006699423b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_bae6c4cc11cd, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92692::ChunkFns::f_8a53d047d87b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_bc3388e625a8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_42a104acc417, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_116df9730afc, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_eea9c72e9bbf, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_1e5631983236, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_2316442e919c, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_37f7c6665108, step: None, globals: &[], callees: FN_121_CALLEES },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_98092::ChunkFns::f_fb409e9e8f31, step: None, globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_61269a39499c, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_e1da158cf2f4, step: None, globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_660c8cd495e9, step: None, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_2aadef864745, step: None, globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_dd634da6a619, step: None, globals: &[], callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_a9ad1d6e0773, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_dd4b9b886071, step: None, globals: FN_14_GLOBALS, callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_712ad35a2cd7, step: None, globals: FN_15_GLOBALS, callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_4bc571d6e4ed, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_4bc571d6e4ed, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_8f9c715219eb, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_98092::ChunkFns::f_d34e63a11334, step: None, globals: FN_54_GLOBALS, callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_155dfdd84805, step: None, globals: FN_55_GLOBALS, callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_98092::ChunkFns::f_1648ce861b2f, step: None, globals: FN_56_GLOBALS, callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_613b304afd80, step: None, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d8deb7c2abe4, step: None, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d3b67f4a1993, step: None, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_1acadfed1aa1, step: None, globals: FN_60_GLOBALS, callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_7f54a2e12062, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_43cf5caf9c17, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_d512512941df, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_bfc3c3cb881f, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_2b6eb9904982, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_0b53e33cb013, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_362b724754ab, step: None, globals: FN_116_GLOBALS, callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_3f35394f3961, step: None, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_41df5ed7f23a, step: None, globals: FN_17_GLOBALS, callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_ec9a541b51d3, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_13c50591527a, step: None, globals: FN_45_GLOBALS, callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_98092::ChunkFns::f_8a752c86bf59, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_db52aed80eed, step: None, globals: FN_65_GLOBALS, callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_87792::ChunkFns::f_d45de3f711c4, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_ed662a5eede2, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_fbe28c2a4ea2, step: None, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292_1::ChunkFns::f_c3c437981c4e, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292_1::ChunkFns::f_380dce2c394a, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292_1::ChunkFns::f_4bfa1c97c0fa, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (2229904u128, [0x68, 0x57, 0x9a, 0xd5, 0x43, 0x76, 0x86, 0x9b, 0xe7, 0x40, 0x07, 0xee, 0x5d, 0x6a, 0x64, 0x83, 0xc1, 0x5d, 0x8d, 0x67, 0x52, 0x8f, 0x13, 0xeb, 0xd8, 0x0f, 0xdf, 0x91, 0x18, 0xe2, 0x3e, 0xd9]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1680@l8590004115",
    accounting_version: 2u32,
    wasm_sha256: [0x5c, 0x73, 0x8d, 0x31, 0x9d, 0x06, 0x6e, 0x8d, 0x25, 0xe3, 0xd4, 0x78, 0xfb, 0x3d, 0xe6, 0xec, 0x68, 0xf5, 0xf6, 0x59, 0xf1, 0x21, 0xf8, 0xb7, 0x73, 0xcd, 0xb2, 0x03, 0xcc, 0x06, 0x54, 0x2a],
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
    let g25: i32 = 1i32;
    let g26: i32 = 0i32;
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
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26];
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
            "arena_ptr" => self.vm.globals_i32.get(0usize).copied(),
            "arena_cap" => self.vm.globals_i32.get(1usize).copied(),
            "cur_ptr" => self.vm.globals_i32.get(2usize).copied(),
            "cur_end" => self.vm.globals_i32.get(3usize).copied(),
            "dec_cp" => self.vm.globals_i32.get(4usize).copied(),
            "dec_raw_ptr" => self.vm.globals_i32.get(5usize).copied(),
            "dec_raw_len" => self.vm.globals_i32.get(6usize).copied(),
            "ret_ptr" => self.vm.globals_i32.get(7usize).copied(),
            "ret_len" => self.vm.globals_i32.get(8usize).copied(),
            "ret_aux" => self.vm.globals_i32.get(9usize).copied(),
            "builtin_entries" => self.vm.globals_i32.get(10usize).copied(),
            "out_globals" => self.vm.globals_i32.get(11usize).copied(),
            "out_routines" => self.vm.globals_i32.get(12usize).copied(),
            "alloc_fn_plus1" => self.vm.globals_i32.get(13usize).copied(),
            "type_table" => self.vm.globals_i32.get(14usize).copied(),
            "all_structs" => self.vm.globals_i32.get(15usize).copied(),
            "modules_buf" => self.vm.globals_i32.get(16usize).copied(),
            "uses_shadow" => self.vm.globals_i32.get(17usize).copied(),
            "sh_base_glob" => self.vm.globals_i32.get(18usize).copied(),
            "sh_lim_glob" => self.vm.globals_i32.get(19usize).copied(),
            "sh_sp_glob" => self.vm.globals_i32.get(20usize).copied(),
            "sh_push_fn" => self.vm.globals_i32.get(21usize).copied(),
            "has_top_vals" => self.vm.globals_i32.get(22usize).copied(),
            "init_flag_glob" => self.vm.globals_i32.get(23usize).copied(),
            "init_fn_idx" => self.vm.globals_i32.get(24usize).copied(),
            "next_rout_uid" => self.vm.globals_i32.get(25usize).copied(),
            "self_target_stk" => self.vm.globals_i32.get(26usize).copied(),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            _ => None,
        }
    }

    fn set_heap_ptr(&mut self, _val: i32) -> bool {
        false
    }

    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let _ = (in_ptr, in_len);
        let vm = &mut self.vm;
        vm.enter_call()?;
        vm.begin_fast_epoch();
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 19usize, host);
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
const FN_0_CALLEES: &[usize] = &[92usize];
const FN_1_CALLEES: &[usize] = &[0usize, 92usize];
const FN_2_CALLEES: &[usize] = &[0usize, 92usize];
const FN_3_CALLEES: &[usize] = &[0usize, 92usize];
const FN_4_CALLEES: &[usize] = &[0usize, 92usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 92usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 92usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_12_CALLEES: &[usize] = &[0usize, 111usize];
const FN_13_CALLEES: &[usize] = &[0usize, 111usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 92usize];
const FN_19_CALLEES: &[usize] = &[0usize, 92usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 92usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 111usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 92usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 92usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 92usize];
const FN_29_CALLEES: &[usize] = &[0usize, 92usize];
const FN_30_CALLEES: &[usize] = &[0usize, 92usize];
const FN_31_CALLEES: &[usize] = &[0usize, 92usize];
const FN_32_CALLEES: &[usize] = &[0usize, 92usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 112usize, 0usize, 92usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 112usize, 1usize, 92usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 92usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 92usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 112usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 112usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 113usize];
const FN_40_CALLEES: &[usize] = &[0usize, 113usize];
const FN_41_CALLEES: &[usize] = &[0usize, 113usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 112usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 112usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 111usize, 92usize, 2usize, 93usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 114usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 92usize];
const FN_58_CALLEES: &[usize] = &[0usize, 92usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_62_CALLEES: &[usize] = &[0usize, 92usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 112usize, 113usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 115usize, 0usize, 112usize, 113usize, 13usize, 9usize, 20usize, 94usize, 116usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 95usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 21usize, 117usize, 1usize, 118usize, 119usize, 120usize, 0usize, 19usize, 17usize, 115usize, 113usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 21usize, 117usize, 92usize, 14usize, 121usize, 122usize, 119usize, 1usize, 0usize, 95usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 92usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 92usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 21usize, 16usize, 19usize, 20usize, 95usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 95usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 111usize, 14usize, 15usize, 92usize, 13usize, 14usize, 14usize, 10usize, 113usize, 15usize, 20usize, 2usize, 22usize, 95usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 21usize, 120usize, 113usize, 116usize, 2usize, 95usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 23usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 23usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 92usize, 9usize, 1usize, 95usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 92usize, 23usize, 19usize, 13usize, 95usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 23usize, 19usize, 20usize, 21usize, 9usize, 95usize, 112usize, 94usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 92usize, 1usize, 5usize, 29usize, 9usize, 95usize, 112usize, 94usize, 116usize, 120usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 21usize, 117usize, 118usize, 119usize, 120usize];
const FN_92_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 123usize, 9usize, 21usize, 17usize, 0usize, 95usize];
const FN_93_CALLEES: &[usize] = &[0usize, 92usize];
const FN_94_CALLEES: &[usize] = &[0usize, 92usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 92usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 92usize];
const FN_100_CALLEES: &[usize] = &[0usize, 92usize];
const FN_101_CALLEES: &[usize] = &[0usize, 92usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 92usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 92usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 92usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 92usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 92usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_109_CALLEES: &[usize] = &[0usize, 124usize];
const FN_110_CALLEES: &[usize] = &[0usize, 124usize];
const FN_111_CALLEES: &[usize] = &[0usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize];
const FN_114_CALLEES: &[usize] = &[0usize, 42usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_117_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_118_GLOBALS: &[usize] = &[16usize];
const FN_118_CALLEES: &[usize] = &[0usize, 47usize];
const FN_119_GLOBALS: &[usize] = &[8usize];
const FN_119_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_120_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_120_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 124usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 124usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 92usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 92usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 92usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 92usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 92usize];
const FN_132_CALLEES: &[usize] = &[0usize, 92usize];
const FN_133_CALLEES: &[usize] = &[0usize, 92usize];
const FN_134_CALLEES: &[usize] = &[0usize, 92usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 92usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 112usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 124usize];
const FN_141_CALLEES: &[usize] = &[0usize, 46usize];
const FN_142_CALLEES: &[usize] = &[0usize, 53usize];
const FN_143_CALLEES: &[usize] = &[0usize, 54usize];
const FN_144_CALLEES: &[usize] = &[0usize, 55usize];
const FN_145_CALLEES: &[usize] = &[0usize, 56usize];
const FN_146_CALLEES: &[usize] = &[0usize, 52usize, 57usize];
const FN_147_CALLEES: &[usize] = &[0usize, 57usize];
const FN_148_CALLEES: &[usize] = &[0usize, 58usize];
const FN_149_CALLEES: &[usize] = &[0usize, 62usize];
const FN_150_CALLEES: &[usize] = &[0usize, 63usize];
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 24usize, 1usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 92usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 92usize, 24usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 92usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 0usize, 111usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 22usize, 1usize, 10usize, 1usize, 0usize, 15usize, 95usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 24usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 96usize];
const FN_172_CALLEES: &[usize] = &[0usize, 125usize];
const FN_173_CALLEES: &[usize] = &[0usize, 125usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_179_CALLEES: &[usize] = &[0usize, 92usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 24usize, 10usize, 15usize, 0usize, 95usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 24usize, 1usize, 2usize, 10usize, 15usize, 95usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 25usize, 24usize, 22usize, 0usize, 10usize, 1usize, 0usize, 95usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 22usize, 2usize, 24usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 92usize, 24usize, 25usize, 2usize, 1usize, 10usize, 1usize, 95usize, 53usize, 1usize, 112usize, 0usize, 0usize, 127usize, 22usize, 128usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 92usize];
const FN_191_CALLEES: &[usize] = &[0usize, 90usize, 73usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize];
const FN_196_CALLEES: &[usize] = &[0usize, 54usize];
const FN_197_CALLEES: &[usize] = &[0usize, 91usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize];
const FN_199_CALLEES: &[usize] = &[0usize, 92usize];
const FN_200_CALLEES: &[usize] = &[0usize, 93usize];
const FN_201_CALLEES: &[usize] = &[0usize, 24usize, 89usize, 23usize];
const FN_202_CALLEES: &[usize] = &[0usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_205_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_206_CALLEES: &[usize] = &[0usize, 92usize];
const FN_207_CALLEES: &[usize] = &[0usize, 92usize];
const FN_208_CALLEES: &[usize] = &[0usize, 92usize];
const FN_209_CALLEES: &[usize] = &[0usize, 0usize, 92usize, 1usize, 0usize];
const FN_210_CALLEES: &[usize] = &[0usize, 92usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_212_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_213_CALLEES: &[usize] = &[0usize, 1usize];
const FN_214_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_215_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_218_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_219_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_220_CALLEES: &[usize] = &[0usize, 92usize, 9usize, 11usize, 129usize, 13usize, 2usize, 26usize, 95usize];
const FN_221_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 92usize, 8usize, 130usize];
const FN_222_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 23usize, 11usize, 0usize, 1usize, 95usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 23usize, 39usize, 16usize, 1usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 92usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 0usize, 92usize, 1usize, 2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 9usize, 0usize, 92usize, 2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 92usize];
const FN_230_CALLEES: &[usize] = &[0usize, 0usize, 23usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 95usize, 92usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 20usize, 19usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 2usize, 14usize];
const FN_233_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 1usize, 20usize, 21usize, 72usize, 92usize, 19usize, 0usize, 1usize, 11usize, 2usize, 13usize, 14usize, 95usize, 10usize];
const FN_234_CALLEES: &[usize] = &[0usize, 92usize, 131usize];
const FN_235_CALLEES: &[usize] = &[0usize];
const FN_236_CALLEES: &[usize] = &[0usize];
const FN_237_CALLEES: &[usize] = &[0usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 92usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 9usize, 76usize, 14usize, 13usize, 14usize, 95usize, 11usize, 13usize, 2usize, 0usize, 10usize, 10usize, 8usize, 16usize, 8usize, 130usize, 110usize, 2usize, 77usize, 78usize, 79usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 13usize, 1usize, 23usize, 19usize, 1usize, 92usize, 14usize, 0usize, 15usize, 110usize, 95usize, 2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 5usize, 6usize, 14usize, 11usize, 13usize, 2usize, 0usize, 10usize, 9usize, 8usize, 4usize, 5usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 23usize, 19usize, 1usize, 2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 23usize, 19usize, 1usize, 12usize, 75usize, 0usize, 13usize, 10usize, 9usize, 14usize, 95usize];
const FN_243_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 23usize, 19usize, 1usize, 7usize, 8usize, 9usize, 14usize, 92usize, 14usize, 95usize, 3usize, 2usize, 0usize, 0usize];
const FN_244_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 23usize, 19usize, 1usize, 7usize, 8usize, 14usize, 9usize, 92usize, 14usize, 95usize, 72usize, 15usize, 16usize];
const FN_245_CALLEES: &[usize] = &[0usize, 132usize];
const FN_246_CALLEES: &[usize] = &[0usize, 104usize, 27usize, 132usize, 1usize, 92usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_248_CALLEES: &[usize] = &[0usize, 104usize, 27usize, 132usize, 1usize, 92usize, 14usize];
const FN_249_CALLEES: &[usize] = &[0usize, 27usize, 118usize, 1usize, 92usize, 8usize, 130usize, 14usize];
const FN_250_CALLEES: &[usize] = &[0usize, 118usize, 92usize];
const FN_251_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize];
const FN_252_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 23usize, 0usize, 4usize, 2usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 118usize, 2usize, 1usize, 0usize, 23usize, 1usize, 119usize, 121usize, 122usize, 133usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 118usize, 3usize, 0usize, 1usize, 0usize, 2usize, 23usize, 0usize, 0usize, 1usize, 0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 23usize, 132usize, 10usize, 92usize, 1usize, 131usize, 122usize, 134usize, 129usize];
const FN_256_CALLEES: &[usize] = &[0usize, 122usize, 73usize, 121usize, 13usize, 118usize, 14usize, 95usize, 92usize, 0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 118usize, 73usize, 23usize, 119usize, 1usize];
const FN_258_CALLEES: &[usize] = &[0usize, 23usize, 4usize, 1usize];
const FN_259_CALLEES: &[usize] = &[0usize, 118usize, 121usize, 122usize, 133usize, 1usize, 1usize];
const FN_260_CALLEES: &[usize] = &[0usize];
const FN_261_CALLEES: &[usize] = &[0usize, 20usize, 92usize, 135usize, 0usize, 11usize, 16usize, 118usize, 23usize, 9usize, 95usize];
const FN_262_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 0usize, 1usize];
const FN_263_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 23usize, 10usize, 131usize, 1usize, 18usize, 14usize, 92usize, 73usize, 95usize, 132usize, 1usize, 118usize, 0usize, 27usize, 6usize, 136usize, 5usize, 8usize, 130usize, 90usize, 28usize, 29usize, 2usize, 16usize];
const FN_264_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_265_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_266_CALLEES: &[usize] = &[0usize, 118usize];
const FN_267_CALLEES: &[usize] = &[0usize, 137usize, 118usize, 23usize, 82usize, 121usize, 122usize];
const FN_268_CALLEES: &[usize] = &[0usize, 118usize, 137usize];
const FN_269_CALLEES: &[usize] = &[0usize, 118usize, 137usize];
const FN_270_CALLEES: &[usize] = &[0usize, 132usize, 2usize, 23usize, 131usize, 118usize];
const FN_271_CALLEES: &[usize] = &[0usize, 23usize, 106usize, 1usize];
const FN_272_CALLEES: &[usize] = &[0usize, 23usize, 132usize, 108usize, 10usize, 92usize, 1usize, 2usize, 131usize, 73usize, 113usize, 118usize];
const FN_273_CALLEES: &[usize] = &[0usize, 73usize];
const FN_274_CALLEES: &[usize] = &[0usize, 118usize, 73usize, 84usize, 103usize, 23usize, 1usize, 13usize, 14usize, 95usize, 92usize, 2usize, 121usize, 122usize, 1usize, 138usize, 107usize, 83usize, 81usize, 105usize, 0usize, 119usize, 131usize];
const FN_275_CALLEES: &[usize] = &[0usize, 118usize];
const FN_276_CALLEES: &[usize] = &[0usize, 118usize];
const FN_277_CALLEES: &[usize] = &[0usize, 118usize, 0usize, 0usize, 16usize];
const FN_278_CALLEES: &[usize] = &[0usize, 85usize, 0usize, 0usize, 16usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 85usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_283_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_284_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_285_CALLEES: &[usize] = &[0usize, 122usize, 118usize, 121usize];
const FN_286_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 105usize, 0usize, 122usize, 1usize, 85usize, 2usize, 0usize, 74usize, 6usize, 83usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_288_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 0usize, 1usize, 122usize, 0usize, 74usize, 85usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_289_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 118usize, 74usize, 0usize, 6usize, 122usize, 0usize, 112usize, 1usize, 0usize, 0usize, 0usize, 85usize, 2usize, 83usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 86usize, 23usize, 1usize];
const FN_290_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 0usize, 74usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 23usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_292_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_293_CALLEES: &[usize] = &[0usize, 1usize, 137usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 92usize, 138usize, 0usize];
const FN_294_CALLEES: &[usize] = &[0usize, 118usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 23usize, 1usize, 0usize, 0usize, 1usize, 7usize, 6usize, 92usize, 5usize, 2usize, 13usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 131usize, 0usize, 138usize, 1usize, 0usize, 0usize, 0usize, 0usize, 119usize, 16usize, 1usize, 87usize, 0usize, 7usize, 1usize, 74usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 6usize, 0usize, 1usize, 2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 1usize, 118usize, 1usize, 3usize, 5usize, 0usize, 6usize, 13usize, 92usize, 14usize, 73usize, 0usize, 95usize];
const FN_296_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 73usize, 92usize, 1usize, 0usize, 14usize, 95usize, 23usize, 2usize, 1usize, 8usize, 131usize, 7usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 23usize, 19usize, 18usize, 14usize, 19usize, 95usize];
const FN_298_CALLEES: &[usize] = &[0usize, 88usize, 80usize, 13usize, 23usize, 1usize, 2usize, 16usize, 1usize, 95usize];
const FN_299_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize, 73usize];
const FN_300_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_301_CALLEES: &[usize] = &[0usize, 118usize, 1usize, 12usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 23usize, 19usize, 1usize, 9usize, 4usize, 6usize, 5usize, 2usize, 10usize, 0usize, 92usize, 0usize, 14usize, 1usize, 95usize];
const FN_303_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize, 131usize, 73usize, 13usize, 14usize, 95usize];
const FN_304_CALLEES: &[usize] = &[0usize, 92usize, 2usize, 1usize, 21usize, 121usize, 122usize, 129usize, 119usize];
const FN_305_CALLEES: &[usize] = &[0usize, 118usize, 13usize, 14usize, 95usize, 92usize, 19usize, 0usize];
const FN_306_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 23usize, 19usize, 1usize, 2usize];
const FN_307_CALLEES: &[usize] = &[0usize, 71usize];
const FN_308_CALLEES: &[usize] = &[92usize];
const FN_326_CALLEES: &[usize] = &[92usize];
const FN_336_CALLEES: &[usize] = &[92usize];
const FN_337_CALLEES: &[usize] = &[92usize];
const FN_340_CALLEES: &[usize] = &[92usize];
const FN_341_CALLEES: &[usize] = &[92usize];
const FN_343_CALLEES: &[usize] = &[92usize];
const FN_345_CALLEES: &[usize] = &[92usize];
const FN_347_CALLEES: &[usize] = &[92usize];
const FN_352_CALLEES: &[usize] = &[92usize];
const FN_355_CALLEES: &[usize] = &[126usize];
const FN_357_CALLEES: &[usize] = &[92usize];
const FN_364_CALLEES: &[usize] = &[92usize];
const FN_370_CALLEES: &[usize] = &[92usize];
const FN_371_CALLEES: &[usize] = &[92usize];
const FN_372_CALLEES: &[usize] = &[92usize];
const FN_373_CALLEES: &[usize] = &[92usize];
const FN_374_CALLEES: &[usize] = &[92usize];
const FN_375_CALLEES: &[usize] = &[137usize];
const FN_376_CALLEES: &[usize] = &[118usize, 136usize];
const FN_380_CALLEES: &[usize] = &[92usize];
const FN_382_CALLEES: &[usize] = &[92usize];
const FN_383_CALLEES: &[usize] = &[92usize];
const FN_384_CALLEES: &[usize] = &[0usize, 92usize, 91usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_96cdc31491a4, step: None, globals: &[], callees: FN_290_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0360b08fd203, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_99e64eee5d68, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_386fc76c927a, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_386fc76c927a_step), globals: &[], callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_208_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fb11afb39efe, step: None, globals: &[], callees: FN_294_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_254_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_252_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_286_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4_step), globals: &[], callees: FN_284_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54_step), globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1_step), globals: &[], callees: FN_282_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_247_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_895d6a23e2c0, step: None, globals: &[], callees: FN_272_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_246_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480_step), globals: &[], callees: FN_274_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_4f6b6ae79126, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_4f6b6ae79126_step), globals: &[], callees: FN_296_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dcf85edc6eef, step: None, globals: &[], callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_280_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_219_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_08fed1f8a5e5, step: Some(ctb_wasm_sub_85899_99792_16::ChunkFns::f_08fed1f8a5e5_step), globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_380_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c_step), globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53_step), globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968_step), globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_374_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_75c632ca44b4, step: None, globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_224_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_383_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_ae92d5ac78e1, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_0c56c058efb8, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b1bc25a5822, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_92993bc7b2bc, step: Some(ctb_wasm_sub_85899_99792_16::ChunkFns::f_92993bc7b2bc_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_370_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_c6c426aca615, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_74bd4d312fe0, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7c83684e8043, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_262_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_382_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_373_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_384_CALLEES },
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
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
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
    (2229905u128, [0x01, 0xcd, 0xd1, 0xe7, 0xcf, 0x79, 0xf5, 0xe4, 0xde, 0x92, 0xe0, 0x99, 0x4a, 0xcf, 0x07, 0xd1, 0xe1, 0x3a, 0x76, 0x00, 0x41, 0xcd, 0xd8, 0xf0, 0xc6, 0x5e, 0x3a, 0x13, 0x47, 0x98, 0x5f, 0xb5]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590004115",
    accounting_version: 2u32,
    wasm_sha256: [0xb9, 0x9f, 0xf9, 0xa6, 0x8b, 0x16, 0x0c, 0x82, 0x3b, 0xb8, 0x61, 0xa8, 0xcb, 0xde, 0xab, 0x04, 0xd3, 0x1d, 0x97, 0xd8, 0x25, 0xaf, 0xec, 0xe3, 0xd7, 0xa2, 0x39, 0xd9, 0x6c, 0xa4, 0x47, 0x0a],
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
const FN_0_CALLEES: &[usize] = &[92usize];
const FN_1_CALLEES: &[usize] = &[0usize, 92usize];
const FN_2_CALLEES: &[usize] = &[0usize, 92usize];
const FN_3_CALLEES: &[usize] = &[0usize, 92usize];
const FN_4_CALLEES: &[usize] = &[0usize, 92usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 92usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 92usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_12_CALLEES: &[usize] = &[0usize, 111usize];
const FN_13_CALLEES: &[usize] = &[0usize, 111usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 92usize];
const FN_19_CALLEES: &[usize] = &[0usize, 92usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 92usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 111usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 92usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 92usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 92usize];
const FN_29_CALLEES: &[usize] = &[0usize, 92usize];
const FN_30_CALLEES: &[usize] = &[0usize, 92usize];
const FN_31_CALLEES: &[usize] = &[0usize, 92usize];
const FN_32_CALLEES: &[usize] = &[0usize, 92usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 112usize, 0usize, 92usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 112usize, 1usize, 92usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 92usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 92usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 112usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 112usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 113usize];
const FN_40_CALLEES: &[usize] = &[0usize, 113usize];
const FN_41_CALLEES: &[usize] = &[0usize, 113usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 112usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 112usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 111usize, 92usize, 2usize, 93usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 114usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 92usize];
const FN_58_CALLEES: &[usize] = &[0usize, 92usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_62_CALLEES: &[usize] = &[0usize, 92usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 112usize, 113usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 115usize, 0usize, 112usize, 113usize, 13usize, 9usize, 20usize, 94usize, 116usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 95usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 21usize, 117usize, 1usize, 118usize, 119usize, 120usize, 0usize, 19usize, 17usize, 115usize, 113usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 21usize, 117usize, 92usize, 14usize, 121usize, 122usize, 119usize, 1usize, 0usize, 95usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 92usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 92usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 21usize, 16usize, 19usize, 20usize, 95usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 95usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 111usize, 14usize, 15usize, 92usize, 13usize, 14usize, 14usize, 10usize, 113usize, 15usize, 20usize, 2usize, 22usize, 95usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 21usize, 120usize, 113usize, 116usize, 2usize, 95usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 23usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 23usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 92usize, 9usize, 1usize, 95usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 92usize, 23usize, 19usize, 13usize, 95usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 23usize, 19usize, 20usize, 21usize, 9usize, 95usize, 112usize, 94usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 92usize, 1usize, 5usize, 29usize, 9usize, 95usize, 112usize, 94usize, 116usize, 120usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 21usize, 117usize, 118usize, 119usize, 120usize];
const FN_92_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 123usize, 9usize, 21usize, 17usize, 0usize, 95usize];
const FN_93_CALLEES: &[usize] = &[0usize, 92usize];
const FN_94_CALLEES: &[usize] = &[0usize, 92usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 92usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 92usize];
const FN_100_CALLEES: &[usize] = &[0usize, 92usize];
const FN_101_CALLEES: &[usize] = &[0usize, 92usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 92usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 92usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 92usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 92usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 92usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_109_CALLEES: &[usize] = &[0usize, 124usize];
const FN_110_CALLEES: &[usize] = &[0usize, 124usize];
const FN_111_CALLEES: &[usize] = &[0usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize];
const FN_114_CALLEES: &[usize] = &[0usize, 42usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_117_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_118_GLOBALS: &[usize] = &[16usize];
const FN_118_CALLEES: &[usize] = &[0usize, 47usize];
const FN_119_GLOBALS: &[usize] = &[8usize];
const FN_119_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_120_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_120_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 124usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 124usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 92usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 92usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 92usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 92usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 92usize];
const FN_132_CALLEES: &[usize] = &[0usize, 92usize];
const FN_133_CALLEES: &[usize] = &[0usize, 92usize];
const FN_134_CALLEES: &[usize] = &[0usize, 92usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 92usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 112usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 124usize];
const FN_141_CALLEES: &[usize] = &[0usize, 46usize];
const FN_142_CALLEES: &[usize] = &[0usize, 53usize];
const FN_143_CALLEES: &[usize] = &[0usize, 54usize];
const FN_144_CALLEES: &[usize] = &[0usize, 55usize];
const FN_145_CALLEES: &[usize] = &[0usize, 56usize];
const FN_146_CALLEES: &[usize] = &[0usize, 52usize, 57usize];
const FN_147_CALLEES: &[usize] = &[0usize, 57usize];
const FN_148_CALLEES: &[usize] = &[0usize, 58usize];
const FN_149_CALLEES: &[usize] = &[0usize, 62usize];
const FN_150_CALLEES: &[usize] = &[0usize, 63usize];
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 24usize, 1usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 92usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 92usize, 24usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 92usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 0usize, 111usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 22usize, 1usize, 10usize, 1usize, 0usize, 15usize, 95usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 24usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 96usize];
const FN_172_CALLEES: &[usize] = &[0usize, 125usize];
const FN_173_CALLEES: &[usize] = &[0usize, 125usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_179_CALLEES: &[usize] = &[0usize, 92usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 24usize, 10usize, 15usize, 0usize, 95usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 24usize, 1usize, 2usize, 10usize, 15usize, 95usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 25usize, 24usize, 22usize, 0usize, 10usize, 1usize, 0usize, 95usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 22usize, 2usize, 24usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 92usize, 24usize, 25usize, 2usize, 1usize, 10usize, 1usize, 95usize, 53usize, 1usize, 112usize, 0usize, 0usize, 127usize, 22usize, 128usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 92usize];
const FN_191_CALLEES: &[usize] = &[0usize, 90usize, 73usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize];
const FN_196_CALLEES: &[usize] = &[0usize, 54usize];
const FN_197_CALLEES: &[usize] = &[0usize, 91usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize];
const FN_199_CALLEES: &[usize] = &[0usize, 92usize];
const FN_200_CALLEES: &[usize] = &[0usize, 93usize];
const FN_201_CALLEES: &[usize] = &[0usize, 24usize, 89usize, 23usize];
const FN_202_CALLEES: &[usize] = &[0usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_205_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_206_CALLEES: &[usize] = &[0usize, 92usize];
const FN_207_CALLEES: &[usize] = &[0usize, 92usize];
const FN_208_CALLEES: &[usize] = &[0usize, 92usize];
const FN_209_CALLEES: &[usize] = &[0usize, 0usize, 92usize, 1usize, 0usize];
const FN_210_CALLEES: &[usize] = &[0usize, 92usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_212_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_213_CALLEES: &[usize] = &[0usize, 1usize];
const FN_214_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_215_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_218_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_219_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_220_CALLEES: &[usize] = &[0usize, 92usize, 9usize, 11usize, 129usize, 13usize, 2usize, 26usize, 95usize];
const FN_221_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 92usize, 8usize, 130usize];
const FN_222_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 23usize, 11usize, 0usize, 1usize, 95usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 23usize, 39usize, 16usize, 1usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 92usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 0usize, 92usize, 1usize, 2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 9usize, 0usize, 92usize, 2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 92usize];
const FN_230_CALLEES: &[usize] = &[0usize, 0usize, 23usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 95usize, 92usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 20usize, 19usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 2usize, 14usize];
const FN_233_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 1usize, 20usize, 21usize, 72usize, 92usize, 19usize, 0usize, 1usize, 11usize, 2usize, 13usize, 14usize, 95usize, 10usize];
const FN_234_CALLEES: &[usize] = &[0usize, 92usize, 131usize];
const FN_235_CALLEES: &[usize] = &[0usize];
const FN_236_CALLEES: &[usize] = &[0usize];
const FN_237_CALLEES: &[usize] = &[0usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 92usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 9usize, 76usize, 14usize, 13usize, 14usize, 95usize, 11usize, 13usize, 2usize, 0usize, 10usize, 10usize, 8usize, 16usize, 8usize, 130usize, 110usize, 2usize, 77usize, 78usize, 79usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 13usize, 1usize, 23usize, 19usize, 1usize, 92usize, 14usize, 0usize, 15usize, 110usize, 95usize, 2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 5usize, 6usize, 14usize, 11usize, 13usize, 2usize, 0usize, 10usize, 9usize, 8usize, 4usize, 5usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 23usize, 19usize, 1usize, 2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 23usize, 19usize, 1usize, 12usize, 75usize, 0usize, 13usize, 10usize, 9usize, 14usize, 95usize];
const FN_243_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 23usize, 19usize, 1usize, 7usize, 8usize, 9usize, 14usize, 92usize, 14usize, 95usize, 3usize, 2usize, 0usize, 0usize];
const FN_244_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 23usize, 19usize, 1usize, 7usize, 8usize, 14usize, 9usize, 92usize, 14usize, 95usize, 72usize, 15usize, 16usize];
const FN_245_CALLEES: &[usize] = &[0usize, 132usize];
const FN_246_CALLEES: &[usize] = &[0usize, 104usize, 27usize, 132usize, 1usize, 92usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_248_CALLEES: &[usize] = &[0usize, 104usize, 27usize, 132usize, 1usize, 92usize, 14usize];
const FN_249_CALLEES: &[usize] = &[0usize, 27usize, 118usize, 1usize, 92usize, 8usize, 130usize, 14usize];
const FN_250_CALLEES: &[usize] = &[0usize, 118usize, 92usize];
const FN_251_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize];
const FN_252_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 23usize, 0usize, 4usize, 2usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 118usize, 2usize, 1usize, 0usize, 23usize, 1usize, 119usize, 121usize, 122usize, 133usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 118usize, 3usize, 0usize, 1usize, 0usize, 2usize, 23usize, 0usize, 0usize, 1usize, 0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 23usize, 132usize, 10usize, 92usize, 1usize, 131usize, 122usize, 134usize, 129usize];
const FN_256_CALLEES: &[usize] = &[0usize, 122usize, 73usize, 121usize, 13usize, 118usize, 14usize, 95usize, 92usize, 0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 118usize, 73usize, 23usize, 119usize, 1usize];
const FN_258_CALLEES: &[usize] = &[0usize, 23usize, 4usize, 1usize];
const FN_259_CALLEES: &[usize] = &[0usize, 118usize, 121usize, 122usize, 133usize, 1usize, 1usize];
const FN_260_CALLEES: &[usize] = &[0usize];
const FN_261_CALLEES: &[usize] = &[0usize, 20usize, 92usize, 135usize, 0usize, 11usize, 16usize, 118usize, 23usize, 9usize, 95usize];
const FN_262_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 0usize, 1usize];
const FN_263_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 23usize, 10usize, 131usize, 1usize, 18usize, 14usize, 92usize, 73usize, 95usize, 132usize, 1usize, 118usize, 0usize, 27usize, 6usize, 136usize, 5usize, 8usize, 130usize, 90usize, 28usize, 29usize, 2usize, 16usize];
const FN_264_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_265_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_266_CALLEES: &[usize] = &[0usize, 118usize];
const FN_267_CALLEES: &[usize] = &[0usize, 137usize, 118usize, 23usize, 82usize, 121usize, 122usize];
const FN_268_CALLEES: &[usize] = &[0usize, 118usize, 137usize];
const FN_269_CALLEES: &[usize] = &[0usize, 118usize, 137usize];
const FN_270_CALLEES: &[usize] = &[0usize, 132usize, 2usize, 23usize, 131usize, 118usize];
const FN_271_CALLEES: &[usize] = &[0usize, 23usize, 106usize, 1usize];
const FN_272_CALLEES: &[usize] = &[0usize, 23usize, 132usize, 108usize, 10usize, 92usize, 1usize, 2usize, 131usize, 73usize, 113usize, 118usize];
const FN_273_CALLEES: &[usize] = &[0usize, 73usize];
const FN_274_CALLEES: &[usize] = &[0usize, 118usize, 73usize, 84usize, 103usize, 23usize, 1usize, 13usize, 14usize, 95usize, 92usize, 2usize, 121usize, 122usize, 1usize, 138usize, 107usize, 83usize, 81usize, 105usize, 0usize, 119usize, 131usize];
const FN_275_CALLEES: &[usize] = &[0usize, 118usize];
const FN_276_CALLEES: &[usize] = &[0usize, 118usize];
const FN_277_CALLEES: &[usize] = &[0usize, 118usize, 0usize, 0usize, 16usize];
const FN_278_CALLEES: &[usize] = &[0usize, 85usize, 0usize, 0usize, 16usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 85usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_283_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_284_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_285_CALLEES: &[usize] = &[0usize, 122usize, 118usize, 121usize];
const FN_286_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 105usize, 0usize, 122usize, 1usize, 85usize, 2usize, 0usize, 74usize, 6usize, 83usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_288_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 0usize, 1usize, 122usize, 0usize, 74usize, 85usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_289_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 118usize, 74usize, 0usize, 6usize, 122usize, 0usize, 112usize, 1usize, 0usize, 0usize, 0usize, 85usize, 2usize, 83usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 86usize, 23usize, 1usize];
const FN_290_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 0usize, 74usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 23usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_292_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_293_CALLEES: &[usize] = &[0usize, 1usize, 137usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 92usize, 138usize, 0usize];
const FN_294_CALLEES: &[usize] = &[0usize, 118usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 23usize, 1usize, 0usize, 0usize, 1usize, 7usize, 6usize, 92usize, 5usize, 2usize, 13usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 131usize, 0usize, 138usize, 1usize, 0usize, 0usize, 0usize, 0usize, 119usize, 16usize, 1usize, 87usize, 0usize, 7usize, 1usize, 74usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 6usize, 0usize, 1usize, 2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 1usize, 118usize, 1usize, 3usize, 5usize, 0usize, 6usize, 1usize, 13usize, 16usize, 92usize, 14usize, 73usize, 0usize, 95usize];
const FN_296_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 73usize, 92usize, 1usize, 0usize, 14usize, 95usize, 23usize, 2usize, 1usize, 8usize, 131usize, 7usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 23usize, 19usize, 18usize, 14usize, 19usize, 95usize];
const FN_298_CALLEES: &[usize] = &[0usize, 88usize, 80usize, 13usize, 23usize, 1usize, 2usize, 16usize, 1usize, 95usize];
const FN_299_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize, 73usize];
const FN_300_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_301_CALLEES: &[usize] = &[0usize, 118usize, 1usize, 12usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 23usize, 19usize, 1usize, 9usize, 4usize, 6usize, 5usize, 2usize, 10usize, 0usize, 92usize, 0usize, 14usize, 1usize, 95usize];
const FN_303_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize, 131usize, 73usize, 13usize, 14usize, 95usize];
const FN_304_CALLEES: &[usize] = &[0usize, 92usize, 2usize, 1usize, 21usize, 121usize, 122usize, 129usize, 119usize];
const FN_305_CALLEES: &[usize] = &[0usize, 118usize, 13usize, 14usize, 95usize, 92usize, 19usize, 0usize];
const FN_306_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 23usize, 19usize, 1usize, 2usize];
const FN_307_CALLEES: &[usize] = &[0usize, 71usize];
const FN_308_CALLEES: &[usize] = &[92usize];
const FN_326_CALLEES: &[usize] = &[92usize];
const FN_336_CALLEES: &[usize] = &[92usize];
const FN_337_CALLEES: &[usize] = &[92usize];
const FN_340_CALLEES: &[usize] = &[92usize];
const FN_341_CALLEES: &[usize] = &[92usize];
const FN_343_CALLEES: &[usize] = &[92usize];
const FN_345_CALLEES: &[usize] = &[92usize];
const FN_347_CALLEES: &[usize] = &[92usize];
const FN_352_CALLEES: &[usize] = &[92usize];
const FN_355_CALLEES: &[usize] = &[126usize];
const FN_357_CALLEES: &[usize] = &[92usize];
const FN_364_CALLEES: &[usize] = &[92usize];
const FN_370_CALLEES: &[usize] = &[92usize];
const FN_371_CALLEES: &[usize] = &[92usize];
const FN_372_CALLEES: &[usize] = &[92usize];
const FN_373_CALLEES: &[usize] = &[92usize];
const FN_374_CALLEES: &[usize] = &[92usize];
const FN_375_CALLEES: &[usize] = &[137usize];
const FN_376_CALLEES: &[usize] = &[118usize, 136usize];
const FN_380_CALLEES: &[usize] = &[92usize];
const FN_382_CALLEES: &[usize] = &[92usize];
const FN_383_CALLEES: &[usize] = &[92usize];
const FN_384_CALLEES: &[usize] = &[0usize, 92usize, 91usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_96cdc31491a4, step: None, globals: &[], callees: FN_290_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0360b08fd203, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_15ca97116a9a, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_15ca97116a9a_step), globals: &[], callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_99e64eee5d68, step: None, globals: &[], callees: FN_288_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_208_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_e8da4f73cede, step: None, globals: &[], callees: FN_294_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_254_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_252_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_286_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4_step), globals: &[], callees: FN_284_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54_step), globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1_step), globals: &[], callees: FN_282_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_247_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_895d6a23e2c0, step: None, globals: &[], callees: FN_272_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_246_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480_step), globals: &[], callees: FN_274_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_296_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dcf85edc6eef, step: None, globals: &[], callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_280_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_219_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_08fed1f8a5e5, step: Some(ctb_wasm_sub_85899_99792_16::ChunkFns::f_08fed1f8a5e5_step), globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_380_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c_step), globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53_step), globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968_step), globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_374_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_75c632ca44b4, step: None, globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_224_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_383_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_ae92d5ac78e1, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_0c56c058efb8, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b1bc25a5822, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792_16::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_370_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_c6c426aca615, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_74bd4d312fe0, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7c83684e8043, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_262_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_382_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_373_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_384_CALLEES },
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
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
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
    (2229905u128, [0x50, 0x52, 0xbc, 0xae, 0x12, 0x98, 0xe9, 0x56, 0x1f, 0x72, 0x16, 0x45, 0x13, 0x06, 0xbe, 0xe9, 0x76, 0x88, 0x5e, 0x85, 0x0b, 0x6a, 0xd4, 0x06, 0x67, 0x95, 0x18, 0xdd, 0x56, 0x7c, 0xa1, 0x17]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590004134",
    accounting_version: 2u32,
    wasm_sha256: [0xef, 0x17, 0x20, 0xe4, 0x31, 0x8c, 0xee, 0x18, 0x2b, 0x38, 0xc8, 0x8a, 0x44, 0x04, 0x08, 0x0e, 0x18, 0x5c, 0x92, 0x48, 0xa7, 0x1e, 0xd9, 0xbf, 0xde, 0xf2, 0xca, 0x79, 0x9d, 0x50, 0x2f, 0x1b],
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

pub mod desc_4 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[92usize];
const FN_1_CALLEES: &[usize] = &[0usize, 92usize];
const FN_2_CALLEES: &[usize] = &[0usize, 92usize];
const FN_3_CALLEES: &[usize] = &[0usize, 92usize];
const FN_4_CALLEES: &[usize] = &[0usize, 92usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 92usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 92usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_12_CALLEES: &[usize] = &[0usize, 111usize];
const FN_13_CALLEES: &[usize] = &[0usize, 111usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 92usize];
const FN_19_CALLEES: &[usize] = &[0usize, 92usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 92usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 111usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 92usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 92usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 92usize];
const FN_29_CALLEES: &[usize] = &[0usize, 92usize];
const FN_30_CALLEES: &[usize] = &[0usize, 92usize];
const FN_31_CALLEES: &[usize] = &[0usize, 92usize];
const FN_32_CALLEES: &[usize] = &[0usize, 92usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 112usize, 0usize, 92usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 112usize, 1usize, 92usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 92usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 92usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 112usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 112usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 113usize];
const FN_40_CALLEES: &[usize] = &[0usize, 113usize];
const FN_41_CALLEES: &[usize] = &[0usize, 113usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 112usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 112usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 111usize, 92usize, 2usize, 93usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 114usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 92usize];
const FN_58_CALLEES: &[usize] = &[0usize, 92usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_62_CALLEES: &[usize] = &[0usize, 92usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 112usize, 113usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 115usize, 0usize, 112usize, 113usize, 13usize, 9usize, 20usize, 94usize, 116usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 95usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 21usize, 117usize, 1usize, 118usize, 119usize, 120usize, 0usize, 19usize, 17usize, 115usize, 113usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 21usize, 117usize, 92usize, 14usize, 121usize, 122usize, 119usize, 1usize, 0usize, 95usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 92usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 92usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 21usize, 16usize, 19usize, 20usize, 95usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 95usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 111usize, 14usize, 15usize, 92usize, 13usize, 14usize, 14usize, 10usize, 113usize, 15usize, 20usize, 2usize, 22usize, 95usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 21usize, 120usize, 113usize, 116usize, 2usize, 95usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 23usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 23usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 92usize, 9usize, 1usize, 95usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 92usize, 23usize, 19usize, 13usize, 95usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 23usize, 19usize, 20usize, 21usize, 9usize, 95usize, 112usize, 94usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 92usize, 1usize, 5usize, 29usize, 9usize, 95usize, 112usize, 94usize, 116usize, 120usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 21usize, 117usize, 118usize, 119usize, 120usize];
const FN_92_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 123usize, 9usize, 21usize, 17usize, 0usize, 95usize];
const FN_93_CALLEES: &[usize] = &[0usize, 92usize];
const FN_94_CALLEES: &[usize] = &[0usize, 92usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 92usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 92usize];
const FN_100_CALLEES: &[usize] = &[0usize, 92usize];
const FN_101_CALLEES: &[usize] = &[0usize, 92usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 92usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 92usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 92usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 92usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 92usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_109_CALLEES: &[usize] = &[0usize, 124usize];
const FN_110_CALLEES: &[usize] = &[0usize, 124usize];
const FN_111_CALLEES: &[usize] = &[0usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize];
const FN_114_CALLEES: &[usize] = &[0usize, 42usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_117_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_118_GLOBALS: &[usize] = &[16usize];
const FN_118_CALLEES: &[usize] = &[0usize, 47usize];
const FN_119_GLOBALS: &[usize] = &[8usize];
const FN_119_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_120_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_120_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 124usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 124usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 92usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 92usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 92usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 92usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 92usize];
const FN_132_CALLEES: &[usize] = &[0usize, 92usize];
const FN_133_CALLEES: &[usize] = &[0usize, 92usize];
const FN_134_CALLEES: &[usize] = &[0usize, 92usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 92usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 112usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 124usize];
const FN_141_CALLEES: &[usize] = &[0usize, 46usize];
const FN_142_CALLEES: &[usize] = &[0usize, 53usize];
const FN_143_CALLEES: &[usize] = &[0usize, 54usize];
const FN_144_CALLEES: &[usize] = &[0usize, 55usize];
const FN_145_CALLEES: &[usize] = &[0usize, 56usize];
const FN_146_CALLEES: &[usize] = &[0usize, 52usize, 57usize];
const FN_147_CALLEES: &[usize] = &[0usize, 57usize];
const FN_148_CALLEES: &[usize] = &[0usize, 58usize];
const FN_149_CALLEES: &[usize] = &[0usize, 62usize];
const FN_150_CALLEES: &[usize] = &[0usize, 63usize];
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 24usize, 1usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 92usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 92usize, 24usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 92usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 0usize, 111usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 22usize, 1usize, 10usize, 1usize, 0usize, 15usize, 95usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 24usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 96usize];
const FN_172_CALLEES: &[usize] = &[0usize, 125usize];
const FN_173_CALLEES: &[usize] = &[0usize, 125usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_179_CALLEES: &[usize] = &[0usize, 92usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 24usize, 10usize, 15usize, 0usize, 95usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 24usize, 1usize, 2usize, 10usize, 15usize, 95usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 25usize, 24usize, 22usize, 0usize, 10usize, 1usize, 0usize, 95usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 22usize, 2usize, 24usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 92usize, 24usize, 25usize, 2usize, 1usize, 10usize, 1usize, 95usize, 53usize, 1usize, 112usize, 0usize, 0usize, 127usize, 22usize, 128usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 92usize];
const FN_191_CALLEES: &[usize] = &[0usize, 90usize, 73usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize];
const FN_196_CALLEES: &[usize] = &[0usize, 54usize];
const FN_197_CALLEES: &[usize] = &[0usize, 91usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize];
const FN_199_CALLEES: &[usize] = &[0usize, 92usize];
const FN_200_CALLEES: &[usize] = &[0usize, 93usize];
const FN_201_CALLEES: &[usize] = &[0usize, 24usize, 89usize, 23usize];
const FN_202_CALLEES: &[usize] = &[0usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_205_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_206_CALLEES: &[usize] = &[0usize, 92usize];
const FN_207_CALLEES: &[usize] = &[0usize, 92usize];
const FN_208_CALLEES: &[usize] = &[0usize, 92usize];
const FN_209_CALLEES: &[usize] = &[0usize, 0usize, 92usize, 1usize, 0usize];
const FN_210_CALLEES: &[usize] = &[0usize, 92usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_212_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_213_CALLEES: &[usize] = &[0usize, 1usize];
const FN_214_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_215_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_218_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_219_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_220_CALLEES: &[usize] = &[0usize, 92usize, 9usize, 11usize, 129usize, 13usize, 2usize, 26usize, 95usize];
const FN_221_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 92usize, 8usize, 130usize];
const FN_222_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 23usize, 11usize, 0usize, 1usize, 95usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 23usize, 39usize, 16usize, 1usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 92usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 0usize, 92usize, 1usize, 2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 9usize, 0usize, 92usize, 2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 92usize];
const FN_230_CALLEES: &[usize] = &[0usize, 0usize, 23usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 95usize, 92usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 20usize, 19usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 2usize, 14usize];
const FN_233_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 1usize, 20usize, 21usize, 72usize, 92usize, 19usize, 0usize, 1usize, 11usize, 2usize, 13usize, 14usize, 95usize, 10usize];
const FN_234_CALLEES: &[usize] = &[0usize, 92usize, 131usize];
const FN_235_CALLEES: &[usize] = &[0usize];
const FN_236_CALLEES: &[usize] = &[0usize];
const FN_237_CALLEES: &[usize] = &[0usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 92usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 9usize, 76usize, 14usize, 13usize, 14usize, 95usize, 11usize, 13usize, 2usize, 0usize, 10usize, 10usize, 8usize, 16usize, 8usize, 130usize, 110usize, 2usize, 77usize, 78usize, 79usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 13usize, 1usize, 23usize, 19usize, 1usize, 92usize, 14usize, 0usize, 15usize, 110usize, 95usize, 2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 5usize, 6usize, 14usize, 11usize, 13usize, 2usize, 0usize, 10usize, 9usize, 8usize, 4usize, 5usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 23usize, 19usize, 1usize, 2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 23usize, 19usize, 1usize, 12usize, 75usize, 0usize, 13usize, 10usize, 9usize, 14usize, 95usize];
const FN_243_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 23usize, 19usize, 1usize, 7usize, 8usize, 9usize, 14usize, 92usize, 14usize, 95usize, 3usize, 2usize, 0usize, 0usize];
const FN_244_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 23usize, 19usize, 1usize, 7usize, 8usize, 14usize, 9usize, 92usize, 14usize, 95usize, 72usize, 15usize, 16usize];
const FN_245_CALLEES: &[usize] = &[0usize, 132usize];
const FN_246_CALLEES: &[usize] = &[0usize, 104usize, 27usize, 132usize, 1usize, 92usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_248_CALLEES: &[usize] = &[0usize, 104usize, 27usize, 132usize, 1usize, 92usize, 14usize];
const FN_249_CALLEES: &[usize] = &[0usize, 27usize, 118usize, 1usize, 92usize, 8usize, 130usize, 14usize];
const FN_250_CALLEES: &[usize] = &[0usize, 118usize, 92usize];
const FN_251_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize];
const FN_252_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 23usize, 0usize, 4usize, 2usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 118usize, 2usize, 1usize, 0usize, 23usize, 1usize, 119usize, 121usize, 122usize, 133usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 118usize, 3usize, 0usize, 1usize, 0usize, 2usize, 23usize, 0usize, 0usize, 1usize, 0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 23usize, 132usize, 10usize, 92usize, 1usize, 131usize, 122usize, 134usize, 129usize];
const FN_256_CALLEES: &[usize] = &[0usize, 122usize, 73usize, 121usize, 13usize, 118usize, 14usize, 95usize, 92usize, 0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 118usize, 73usize, 23usize, 119usize, 1usize];
const FN_258_CALLEES: &[usize] = &[0usize, 23usize, 4usize, 1usize];
const FN_259_CALLEES: &[usize] = &[0usize, 118usize, 121usize, 122usize, 133usize, 1usize, 1usize];
const FN_260_CALLEES: &[usize] = &[0usize];
const FN_261_CALLEES: &[usize] = &[0usize, 20usize, 92usize, 135usize, 0usize, 11usize, 16usize, 118usize, 23usize, 9usize, 95usize];
const FN_262_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 0usize, 1usize];
const FN_263_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 23usize, 10usize, 131usize, 1usize, 18usize, 14usize, 92usize, 73usize, 95usize, 132usize, 1usize, 118usize, 0usize, 27usize, 6usize, 136usize, 5usize, 8usize, 130usize, 90usize, 28usize, 29usize, 2usize, 16usize];
const FN_264_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_265_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_266_CALLEES: &[usize] = &[0usize, 118usize];
const FN_267_CALLEES: &[usize] = &[0usize, 137usize, 118usize, 23usize, 82usize, 121usize, 122usize];
const FN_268_CALLEES: &[usize] = &[0usize, 118usize, 137usize];
const FN_269_CALLEES: &[usize] = &[0usize, 118usize, 137usize];
const FN_270_CALLEES: &[usize] = &[0usize, 132usize, 2usize, 23usize, 131usize, 118usize];
const FN_271_CALLEES: &[usize] = &[0usize, 23usize, 106usize, 1usize];
const FN_272_CALLEES: &[usize] = &[0usize, 23usize, 132usize, 108usize, 10usize, 92usize, 1usize, 2usize, 131usize, 73usize, 113usize, 118usize];
const FN_273_CALLEES: &[usize] = &[0usize, 73usize];
const FN_274_CALLEES: &[usize] = &[0usize, 118usize, 73usize, 84usize, 103usize, 23usize, 1usize, 13usize, 14usize, 95usize, 92usize, 2usize, 121usize, 122usize, 1usize, 138usize, 107usize, 83usize, 81usize, 105usize, 0usize, 119usize, 131usize];
const FN_275_CALLEES: &[usize] = &[0usize, 118usize];
const FN_276_CALLEES: &[usize] = &[0usize, 118usize];
const FN_277_CALLEES: &[usize] = &[0usize, 118usize, 0usize, 0usize, 16usize];
const FN_278_CALLEES: &[usize] = &[0usize, 85usize, 0usize, 0usize, 16usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 85usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_283_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_284_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_285_CALLEES: &[usize] = &[0usize, 122usize, 118usize, 121usize];
const FN_286_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 105usize, 0usize, 122usize, 1usize, 85usize, 2usize, 0usize, 74usize, 6usize, 83usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_288_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 0usize, 1usize, 122usize, 0usize, 74usize, 85usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_289_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 118usize, 74usize, 0usize, 6usize, 122usize, 0usize, 112usize, 1usize, 0usize, 0usize, 0usize, 85usize, 2usize, 83usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 86usize, 23usize, 1usize];
const FN_290_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 0usize, 74usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 23usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_292_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_293_CALLEES: &[usize] = &[0usize, 1usize, 137usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 92usize, 138usize, 0usize];
const FN_294_CALLEES: &[usize] = &[0usize, 118usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 23usize, 1usize, 0usize, 0usize, 1usize, 7usize, 6usize, 92usize, 5usize, 2usize, 13usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 131usize, 0usize, 138usize, 1usize, 0usize, 0usize, 0usize, 0usize, 119usize, 16usize, 1usize, 87usize, 0usize, 7usize, 1usize, 74usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 6usize, 0usize, 1usize, 2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 1usize, 118usize, 1usize, 3usize, 5usize, 0usize, 6usize, 1usize, 13usize, 16usize, 92usize, 14usize, 73usize, 0usize, 95usize];
const FN_296_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 73usize, 92usize, 1usize, 0usize, 14usize, 95usize, 23usize, 2usize, 1usize, 8usize, 131usize, 7usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 23usize, 19usize, 18usize, 14usize, 19usize, 95usize];
const FN_298_CALLEES: &[usize] = &[0usize, 88usize, 80usize, 13usize, 23usize, 1usize, 2usize, 16usize, 1usize, 95usize];
const FN_299_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize, 73usize];
const FN_300_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_301_CALLEES: &[usize] = &[0usize, 118usize, 1usize, 12usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 23usize, 19usize, 1usize, 9usize, 4usize, 6usize, 5usize, 2usize, 10usize, 0usize, 92usize, 0usize, 14usize, 1usize, 95usize];
const FN_303_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize, 131usize, 73usize, 13usize, 14usize, 95usize];
const FN_304_CALLEES: &[usize] = &[0usize, 92usize, 2usize, 1usize, 21usize, 121usize, 122usize, 129usize, 119usize];
const FN_305_CALLEES: &[usize] = &[0usize, 118usize, 13usize, 14usize, 95usize, 92usize, 19usize, 0usize];
const FN_306_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 23usize, 19usize, 1usize, 2usize];
const FN_307_CALLEES: &[usize] = &[0usize, 71usize];
const FN_308_CALLEES: &[usize] = &[92usize];
const FN_326_CALLEES: &[usize] = &[92usize];
const FN_336_CALLEES: &[usize] = &[92usize];
const FN_337_CALLEES: &[usize] = &[92usize];
const FN_340_CALLEES: &[usize] = &[92usize];
const FN_341_CALLEES: &[usize] = &[92usize];
const FN_343_CALLEES: &[usize] = &[92usize];
const FN_345_CALLEES: &[usize] = &[92usize];
const FN_347_CALLEES: &[usize] = &[92usize];
const FN_352_CALLEES: &[usize] = &[92usize];
const FN_355_CALLEES: &[usize] = &[126usize];
const FN_357_CALLEES: &[usize] = &[92usize];
const FN_364_CALLEES: &[usize] = &[92usize];
const FN_370_CALLEES: &[usize] = &[92usize];
const FN_371_CALLEES: &[usize] = &[92usize];
const FN_372_CALLEES: &[usize] = &[92usize];
const FN_373_CALLEES: &[usize] = &[92usize];
const FN_374_CALLEES: &[usize] = &[92usize];
const FN_375_CALLEES: &[usize] = &[137usize];
const FN_376_CALLEES: &[usize] = &[118usize, 136usize];
const FN_380_CALLEES: &[usize] = &[92usize];
const FN_382_CALLEES: &[usize] = &[92usize];
const FN_383_CALLEES: &[usize] = &[92usize];
const FN_384_CALLEES: &[usize] = &[0usize, 92usize, 91usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_96cdc31491a4, step: None, globals: &[], callees: FN_290_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0360b08fd203, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_15ca97116a9a, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_15ca97116a9a_step), globals: &[], callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_99e64eee5d68, step: None, globals: &[], callees: FN_288_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_208_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_e8da4f73cede, step: None, globals: &[], callees: FN_294_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_254_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_252_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_286_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4_step), globals: &[], callees: FN_284_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54_step), globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1_step), globals: &[], callees: FN_282_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_247_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_895d6a23e2c0, step: None, globals: &[], callees: FN_272_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_246_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480_step), globals: &[], callees: FN_274_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_296_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dcf85edc6eef, step: None, globals: &[], callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_280_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_219_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_380_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c_step), globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53_step), globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968_step), globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_374_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_5c847cc229be, step: None, globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_224_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_383_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_ae92d5ac78e1, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_0c56c058efb8, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b1bc25a5822, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792_16::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_370_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_c6c426aca615, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_74bd4d312fe0, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7c83684e8043, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_262_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_382_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_373_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_384_CALLEES },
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
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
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
    (2229905u128, [0x8a, 0xa9, 0x09, 0x07, 0x9a, 0xaf, 0x19, 0xff, 0xba, 0xd4, 0xda, 0x66, 0x64, 0x3a, 0xf2, 0x94, 0x61, 0xa9, 0x88, 0x4d, 0x3e, 0x4d, 0x39, 0x0f, 0xd3, 0xa0, 0xdc, 0x23, 0x18, 0x05, 0x7c, 0x03]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590004215",
    accounting_version: 2u32,
    wasm_sha256: [0x9e, 0x6b, 0x1a, 0x5d, 0xaf, 0x6e, 0xcf, 0x3e, 0xb2, 0xea, 0xef, 0xdc, 0x0e, 0xc0, 0x65, 0x91, 0x51, 0x87, 0x94, 0x9b, 0xe9, 0xfc, 0xeb, 0x10, 0x62, 0xb1, 0x1e, 0xd0, 0xae, 0xe3, 0xd5, 0xc0],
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

pub mod desc_5 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[92usize];
const FN_1_CALLEES: &[usize] = &[0usize, 92usize];
const FN_2_CALLEES: &[usize] = &[0usize, 92usize];
const FN_3_CALLEES: &[usize] = &[0usize, 92usize];
const FN_4_CALLEES: &[usize] = &[0usize, 92usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 92usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 92usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_12_CALLEES: &[usize] = &[0usize, 111usize];
const FN_13_CALLEES: &[usize] = &[0usize, 111usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 92usize];
const FN_19_CALLEES: &[usize] = &[0usize, 92usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 92usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 111usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 92usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 92usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 92usize];
const FN_29_CALLEES: &[usize] = &[0usize, 92usize];
const FN_30_CALLEES: &[usize] = &[0usize, 92usize];
const FN_31_CALLEES: &[usize] = &[0usize, 92usize];
const FN_32_CALLEES: &[usize] = &[0usize, 92usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 112usize, 0usize, 92usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 112usize, 1usize, 92usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 92usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 92usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 112usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 112usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 113usize];
const FN_40_CALLEES: &[usize] = &[0usize, 113usize];
const FN_41_CALLEES: &[usize] = &[0usize, 113usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 112usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 112usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 111usize, 92usize, 2usize, 93usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 114usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 92usize];
const FN_58_CALLEES: &[usize] = &[0usize, 92usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_62_CALLEES: &[usize] = &[0usize, 92usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 112usize, 113usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 115usize, 0usize, 112usize, 113usize, 13usize, 9usize, 20usize, 94usize, 116usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 95usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 21usize, 117usize, 1usize, 118usize, 119usize, 120usize, 0usize, 19usize, 17usize, 115usize, 113usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 21usize, 117usize, 92usize, 14usize, 121usize, 122usize, 119usize, 1usize, 0usize, 95usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 92usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 92usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 21usize, 16usize, 19usize, 20usize, 95usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 95usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 111usize, 14usize, 15usize, 92usize, 13usize, 14usize, 14usize, 10usize, 113usize, 15usize, 20usize, 2usize, 22usize, 95usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 21usize, 120usize, 113usize, 116usize, 2usize, 95usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 23usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 23usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 92usize, 9usize, 1usize, 95usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 92usize, 23usize, 19usize, 13usize, 95usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 23usize, 19usize, 20usize, 21usize, 9usize, 95usize, 112usize, 94usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 23usize, 19usize, 92usize, 1usize, 5usize, 29usize, 9usize, 95usize, 112usize, 94usize, 116usize, 120usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 21usize, 117usize, 118usize, 119usize, 120usize];
const FN_92_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 123usize, 9usize, 21usize, 17usize, 0usize, 95usize];
const FN_93_CALLEES: &[usize] = &[0usize, 92usize];
const FN_94_CALLEES: &[usize] = &[0usize, 92usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 92usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 92usize];
const FN_100_CALLEES: &[usize] = &[0usize, 92usize];
const FN_101_CALLEES: &[usize] = &[0usize, 92usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 92usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 92usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 92usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 92usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 92usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_109_CALLEES: &[usize] = &[0usize, 124usize];
const FN_110_CALLEES: &[usize] = &[0usize, 124usize];
const FN_111_CALLEES: &[usize] = &[0usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize];
const FN_114_CALLEES: &[usize] = &[0usize, 42usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_117_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_118_GLOBALS: &[usize] = &[16usize];
const FN_118_CALLEES: &[usize] = &[0usize, 47usize];
const FN_119_GLOBALS: &[usize] = &[8usize];
const FN_119_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_120_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_120_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 124usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 124usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 92usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 92usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 92usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 124usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 92usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 92usize];
const FN_132_CALLEES: &[usize] = &[0usize, 92usize];
const FN_133_CALLEES: &[usize] = &[0usize, 92usize];
const FN_134_CALLEES: &[usize] = &[0usize, 92usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 92usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 112usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 124usize];
const FN_141_CALLEES: &[usize] = &[0usize, 46usize];
const FN_142_CALLEES: &[usize] = &[0usize, 53usize];
const FN_143_CALLEES: &[usize] = &[0usize, 54usize];
const FN_144_CALLEES: &[usize] = &[0usize, 55usize];
const FN_145_CALLEES: &[usize] = &[0usize, 56usize];
const FN_146_CALLEES: &[usize] = &[0usize, 52usize, 57usize];
const FN_147_CALLEES: &[usize] = &[0usize, 57usize];
const FN_148_CALLEES: &[usize] = &[0usize, 58usize];
const FN_149_CALLEES: &[usize] = &[0usize, 62usize];
const FN_150_CALLEES: &[usize] = &[0usize, 63usize];
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 24usize, 1usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 92usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 92usize, 24usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 92usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 0usize, 111usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 22usize, 1usize, 10usize, 1usize, 0usize, 15usize, 95usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 24usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 96usize];
const FN_172_CALLEES: &[usize] = &[0usize, 125usize];
const FN_173_CALLEES: &[usize] = &[0usize, 125usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_179_CALLEES: &[usize] = &[0usize, 92usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 24usize, 10usize, 15usize, 0usize, 95usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 24usize, 1usize, 2usize, 10usize, 15usize, 95usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 25usize, 24usize, 22usize, 0usize, 10usize, 1usize, 0usize, 95usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 22usize, 2usize, 24usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 92usize, 24usize, 25usize, 2usize, 1usize, 10usize, 1usize, 95usize, 53usize, 1usize, 112usize, 0usize, 0usize, 127usize, 22usize, 128usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 92usize];
const FN_191_CALLEES: &[usize] = &[0usize, 90usize, 73usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize];
const FN_196_CALLEES: &[usize] = &[0usize, 54usize];
const FN_197_CALLEES: &[usize] = &[0usize, 91usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize];
const FN_199_CALLEES: &[usize] = &[0usize, 92usize];
const FN_200_CALLEES: &[usize] = &[0usize, 93usize];
const FN_201_CALLEES: &[usize] = &[0usize, 24usize, 89usize, 23usize];
const FN_202_CALLEES: &[usize] = &[0usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_205_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_206_CALLEES: &[usize] = &[0usize, 92usize];
const FN_207_CALLEES: &[usize] = &[0usize, 92usize];
const FN_208_CALLEES: &[usize] = &[0usize, 92usize];
const FN_209_CALLEES: &[usize] = &[0usize, 0usize, 92usize, 1usize, 0usize];
const FN_210_CALLEES: &[usize] = &[0usize, 92usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_212_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_213_CALLEES: &[usize] = &[0usize, 1usize];
const FN_214_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_215_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_218_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_219_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_220_CALLEES: &[usize] = &[0usize, 92usize, 9usize, 11usize, 129usize, 13usize, 2usize, 26usize, 95usize];
const FN_221_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 92usize, 8usize, 130usize];
const FN_222_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 23usize, 11usize, 0usize, 1usize, 95usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 23usize, 39usize, 16usize, 1usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 92usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 0usize, 92usize, 1usize, 2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 9usize, 0usize, 92usize, 2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 92usize];
const FN_230_CALLEES: &[usize] = &[0usize, 0usize, 23usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 95usize, 92usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 20usize, 19usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 2usize, 14usize];
const FN_233_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 1usize, 20usize, 21usize, 72usize, 92usize, 19usize, 0usize, 1usize, 11usize, 2usize, 13usize, 14usize, 95usize, 10usize];
const FN_234_CALLEES: &[usize] = &[0usize, 92usize, 131usize];
const FN_235_CALLEES: &[usize] = &[0usize];
const FN_236_CALLEES: &[usize] = &[0usize];
const FN_237_CALLEES: &[usize] = &[0usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 92usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 9usize, 76usize, 14usize, 13usize, 14usize, 95usize, 11usize, 13usize, 2usize, 0usize, 10usize, 10usize, 8usize, 16usize, 8usize, 130usize, 110usize, 2usize, 77usize, 78usize, 79usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 13usize, 1usize, 23usize, 19usize, 1usize, 92usize, 14usize, 0usize, 15usize, 110usize, 95usize, 2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 1usize, 23usize, 19usize, 1usize, 5usize, 6usize, 14usize, 11usize, 13usize, 2usize, 0usize, 10usize, 9usize, 8usize, 4usize, 5usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 23usize, 19usize, 1usize, 2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 23usize, 19usize, 1usize, 12usize, 75usize, 0usize, 13usize, 10usize, 9usize, 14usize, 95usize];
const FN_243_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 23usize, 19usize, 1usize, 7usize, 8usize, 9usize, 14usize, 92usize, 14usize, 95usize, 3usize, 2usize, 0usize, 0usize];
const FN_244_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 23usize, 19usize, 1usize, 7usize, 8usize, 14usize, 9usize, 92usize, 14usize, 95usize, 72usize, 15usize, 16usize];
const FN_245_CALLEES: &[usize] = &[0usize, 132usize];
const FN_246_CALLEES: &[usize] = &[0usize, 104usize, 27usize, 132usize, 1usize, 92usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_248_CALLEES: &[usize] = &[0usize, 104usize, 27usize, 132usize, 1usize, 92usize, 14usize];
const FN_249_CALLEES: &[usize] = &[0usize, 27usize, 118usize, 1usize, 92usize, 8usize, 130usize, 14usize];
const FN_250_CALLEES: &[usize] = &[0usize, 118usize, 92usize];
const FN_251_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize];
const FN_252_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 23usize, 0usize, 4usize, 2usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 118usize, 2usize, 1usize, 0usize, 23usize, 1usize, 119usize, 121usize, 122usize, 133usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 118usize, 3usize, 0usize, 1usize, 0usize, 2usize, 23usize, 0usize, 0usize, 1usize, 0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 23usize, 132usize, 10usize, 92usize, 1usize, 131usize, 122usize, 134usize, 129usize];
const FN_256_CALLEES: &[usize] = &[0usize, 122usize, 73usize, 121usize, 13usize, 118usize, 14usize, 95usize, 92usize, 0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 118usize, 73usize, 23usize, 119usize, 1usize];
const FN_258_CALLEES: &[usize] = &[0usize, 23usize, 4usize, 1usize];
const FN_259_CALLEES: &[usize] = &[0usize, 118usize, 121usize, 122usize, 133usize, 1usize, 1usize];
const FN_260_CALLEES: &[usize] = &[0usize];
const FN_261_CALLEES: &[usize] = &[0usize, 20usize, 92usize, 135usize, 0usize, 11usize, 16usize, 118usize, 23usize, 9usize, 95usize];
const FN_262_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 0usize, 1usize];
const FN_263_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 23usize, 10usize, 131usize, 1usize, 18usize, 14usize, 92usize, 73usize, 95usize, 132usize, 1usize, 118usize, 0usize, 27usize, 6usize, 136usize, 5usize, 8usize, 130usize, 90usize, 28usize, 29usize, 2usize, 16usize];
const FN_264_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_265_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_266_CALLEES: &[usize] = &[0usize, 118usize];
const FN_267_CALLEES: &[usize] = &[0usize, 137usize, 118usize, 23usize, 82usize, 121usize, 122usize];
const FN_268_CALLEES: &[usize] = &[0usize, 118usize, 137usize];
const FN_269_CALLEES: &[usize] = &[0usize, 118usize, 137usize];
const FN_270_CALLEES: &[usize] = &[0usize, 132usize, 2usize, 23usize, 131usize, 118usize];
const FN_271_CALLEES: &[usize] = &[0usize, 23usize, 106usize, 1usize];
const FN_272_CALLEES: &[usize] = &[0usize, 23usize, 132usize, 108usize, 10usize, 92usize, 1usize, 2usize, 131usize, 73usize, 113usize, 118usize];
const FN_273_CALLEES: &[usize] = &[0usize, 73usize];
const FN_274_CALLEES: &[usize] = &[0usize, 118usize, 73usize, 84usize, 103usize, 23usize, 1usize, 13usize, 14usize, 95usize, 92usize, 2usize, 121usize, 122usize, 1usize, 138usize, 107usize, 83usize, 81usize, 105usize, 0usize, 119usize, 131usize];
const FN_275_CALLEES: &[usize] = &[0usize, 118usize];
const FN_276_CALLEES: &[usize] = &[0usize, 118usize];
const FN_277_CALLEES: &[usize] = &[0usize, 118usize, 0usize, 0usize, 16usize];
const FN_278_CALLEES: &[usize] = &[0usize, 85usize, 0usize, 0usize, 16usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 85usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_283_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_284_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_285_CALLEES: &[usize] = &[0usize, 122usize, 118usize, 121usize];
const FN_286_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 105usize, 0usize, 122usize, 1usize, 85usize, 2usize, 0usize, 74usize, 6usize, 83usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_288_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 0usize, 1usize, 122usize, 0usize, 74usize, 85usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_289_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 118usize, 74usize, 0usize, 6usize, 122usize, 0usize, 112usize, 1usize, 0usize, 0usize, 0usize, 85usize, 2usize, 83usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 86usize, 23usize, 1usize];
const FN_290_CALLEES: &[usize] = &[0usize, 3usize, 118usize, 0usize, 74usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 23usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_292_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_293_CALLEES: &[usize] = &[0usize, 1usize, 137usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 92usize, 138usize, 0usize];
const FN_294_CALLEES: &[usize] = &[0usize, 118usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 23usize, 1usize, 0usize, 0usize, 1usize, 7usize, 6usize, 92usize, 5usize, 2usize, 13usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 131usize, 0usize, 138usize, 1usize, 0usize, 0usize, 0usize, 0usize, 119usize, 16usize, 1usize, 87usize, 0usize, 7usize, 1usize, 74usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 6usize, 0usize, 1usize, 2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 1usize, 118usize, 1usize, 3usize, 5usize, 0usize, 6usize, 1usize, 13usize, 16usize, 92usize, 14usize, 73usize, 0usize, 95usize];
const FN_296_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 73usize, 92usize, 1usize, 0usize, 14usize, 95usize, 23usize, 2usize, 1usize, 8usize, 131usize, 7usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 23usize, 19usize, 18usize, 14usize, 19usize, 95usize];
const FN_298_CALLEES: &[usize] = &[0usize, 88usize, 80usize, 13usize, 23usize, 1usize, 2usize, 16usize, 1usize, 95usize];
const FN_299_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize, 73usize];
const FN_300_CALLEES: &[usize] = &[0usize, 23usize, 131usize, 1usize];
const FN_301_CALLEES: &[usize] = &[0usize, 118usize, 1usize, 12usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 23usize, 19usize, 1usize, 9usize, 4usize, 6usize, 5usize, 2usize, 10usize, 0usize, 92usize, 0usize, 14usize, 1usize, 95usize];
const FN_303_CALLEES: &[usize] = &[0usize, 118usize, 23usize, 92usize, 131usize, 73usize, 13usize, 14usize, 95usize];
const FN_304_CALLEES: &[usize] = &[0usize, 92usize, 2usize, 1usize, 21usize, 121usize, 122usize, 129usize, 119usize];
const FN_305_CALLEES: &[usize] = &[0usize, 118usize, 13usize, 14usize, 95usize, 92usize, 19usize, 0usize];
const FN_306_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 23usize, 19usize, 1usize, 2usize];
const FN_307_CALLEES: &[usize] = &[0usize, 71usize];
const FN_308_CALLEES: &[usize] = &[92usize];
const FN_326_CALLEES: &[usize] = &[92usize];
const FN_336_CALLEES: &[usize] = &[92usize];
const FN_337_CALLEES: &[usize] = &[92usize];
const FN_340_CALLEES: &[usize] = &[92usize];
const FN_341_CALLEES: &[usize] = &[92usize];
const FN_343_CALLEES: &[usize] = &[92usize];
const FN_345_CALLEES: &[usize] = &[92usize];
const FN_347_CALLEES: &[usize] = &[92usize];
const FN_352_CALLEES: &[usize] = &[92usize];
const FN_355_CALLEES: &[usize] = &[126usize];
const FN_357_CALLEES: &[usize] = &[92usize];
const FN_364_CALLEES: &[usize] = &[92usize];
const FN_370_CALLEES: &[usize] = &[92usize];
const FN_371_CALLEES: &[usize] = &[92usize];
const FN_372_CALLEES: &[usize] = &[92usize];
const FN_373_CALLEES: &[usize] = &[92usize];
const FN_374_CALLEES: &[usize] = &[92usize];
const FN_375_CALLEES: &[usize] = &[137usize];
const FN_376_CALLEES: &[usize] = &[118usize, 136usize];
const FN_380_CALLEES: &[usize] = &[92usize];
const FN_382_CALLEES: &[usize] = &[92usize];
const FN_383_CALLEES: &[usize] = &[92usize];
const FN_384_CALLEES: &[usize] = &[0usize, 92usize, 91usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_96cdc31491a4, step: None, globals: &[], callees: FN_290_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0360b08fd203, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_15ca97116a9a, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_15ca97116a9a_step), globals: &[], callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_99e64eee5d68, step: None, globals: &[], callees: FN_288_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_208_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_e8da4f73cede, step: None, globals: &[], callees: FN_294_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_254_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_252_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_286_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4_step), globals: &[], callees: FN_284_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54_step), globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1_step), globals: &[], callees: FN_282_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_247_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_895d6a23e2c0, step: None, globals: &[], callees: FN_272_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_246_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480_step), globals: &[], callees: FN_274_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_296_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dcf85edc6eef, step: None, globals: &[], callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_280_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_219_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_380_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c_step), globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53_step), globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968_step), globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_374_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_5c847cc229be, step: None, globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_224_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_383_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_ae92d5ac78e1, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_0c56c058efb8, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b1bc25a5822, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792_16::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_370_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_c6c426aca615, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_74bd4d312fe0, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7c83684e8043, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_262_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_382_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_373_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_384_CALLEES },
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
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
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
    (2229905u128, [0xe8, 0x21, 0x2c, 0xc7, 0xf0, 0x43, 0x37, 0xbf, 0x41, 0xd9, 0xbd, 0xe1, 0x0e, 0x5a, 0xbe, 0x8d, 0x8a, 0xc3, 0x5b, 0x45, 0x4b, 0x10, 0x86, 0x8a, 0x67, 0xd5, 0x87, 0x50, 0xfb, 0x5c, 0x87, 0x0c]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590004986",
    accounting_version: 2u32,
    wasm_sha256: [0xef, 0xc3, 0xae, 0x56, 0x46, 0xe6, 0x66, 0xd5, 0xaa, 0x91, 0x3a, 0x37, 0x6e, 0x13, 0x5e, 0xd9, 0xe9, 0xf9, 0xd0, 0x30, 0x15, 0x4f, 0xd0, 0x66, 0xb3, 0xcf, 0xce, 0x35, 0xf7, 0x7e, 0x89, 0x8d],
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

