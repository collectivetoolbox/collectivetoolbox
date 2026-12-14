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

//! Generated native Rust WebAssembly substitute chunk `85899_92792_7`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_2e5aa08de2e1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i64 = 0i64;
    let mut l234: i64 = 0i64;
    let mut l235: i64 = 0i64;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i64 = 0i64;
    let mut l261: i64 = 0i64;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i64 = 0i64;
    let mut l327: i64 = 0i64;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i64 = 0i64;
    let mut l333: i64 = 0i64;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i64 = 0i64;
    let mut l347: i64 = 0i64;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i64 = 0i64;
    let mut l360: i64 = 0i64;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i64 = 0i64;
    let mut l371: i64 = 0i64;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut l379: i32 = 0i32;
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i64 = 0i64;
    let mut l384: i32 = 0i32;
    let mut l385: i32 = 0i32;
    let mut l386: i32 = 0i32;
    let mut l387: i32 = 0i32;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i32 = 0i32;
    let mut l391: i32 = 0i32;
    let mut l392: i32 = 0i32;
    let mut l393: i32 = 0i32;
    let mut l394: i32 = 0i32;
    let mut l395: i32 = 0i32;
    let mut l396: i32 = 0i32;
    let mut l397: i32 = 0i32;
    let mut l398: i32 = 0i32;
    let mut l399: i32 = 0i32;
    let mut l400: i32 = 0i32;
    let mut l401: i32 = 0i32;
    let mut l402: i32 = 0i32;
    let mut l403: i32 = 0i32;
    let mut l404: i32 = 0i32;
    let mut l405: i32 = 0i32;
    let mut l406: i32 = 0i32;
    let mut l407: i32 = 0i32;
    let mut l408: i32 = 0i32;
    let mut l409: i32 = 0i32;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i32 = 0i32;
    let mut l423: i32 = 0i32;
    let mut l424: i32 = 0i32;
    let mut l425: i32 = 0i32;
    let mut l426: i32 = 0i32;
    let mut l427: i32 = 0i32;
    let mut l428: i32 = 0i32;
    let mut l429: i32 = 0i32;
    let mut l430: i32 = 0i32;
    let mut l431: i32 = 0i32;
    let mut l432: i32 = 0i32;
    let mut l433: i32 = 0i32;
    let mut l434: i32 = 0i32;
    let mut l435: i32 = 0i32;
    let mut l436: i32 = 0i32;
    let mut l437: i32 = 0i32;
    let mut l438: i32 = 0i32;
    let mut l439: i32 = 0i32;
    let mut l440: i32 = 0i32;
    let mut l441: i32 = 0i32;
    let mut l442: i32 = 0i32;
    let mut l443: i32 = 0i32;
    let mut l444: i32 = 0i32;
    let mut l445: i32 = 0i32;
    let mut l446: i32 = 0i32;
    let mut l447: i32 = 0i32;
    let mut l448: i32 = 0i32;
    let mut l449: i32 = 0i32;
    let mut l450: i32 = 0i32;
    let mut l451: i32 = 0i32;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i32 = 0i32;
    let mut l455: i32 = 0i32;
    let mut l456: i32 = 0i32;
    let mut l457: i32 = 0i32;
    let mut l458: i32 = 0i32;
    let mut l459: i32 = 0i32;
    let mut l460: i32 = 0i32;
    let mut l461: i32 = 0i32;
    let mut l462: i32 = 0i32;
    let mut l463: i32 = 0i32;
    let mut l464: i32 = 0i32;
    let mut l465: i32 = 0i32;
    let mut l466: i32 = 0i32;
    let mut l467: i64 = 0i64;
    let mut l468: i64 = 0i64;
    let mut l469: i32 = 0i32;
    let mut l470: i32 = 0i32;
    let mut l471: i32 = 0i32;
    let mut l472: i32 = 0i32;
    let mut l473: i32 = 0i32;
    let mut l474: i32 = 0i32;
    let mut l475: i32 = 0i32;
    let mut l476: i32 = 0i32;
    let mut l477: i32 = 0i32;
    let mut l478: i32 = 0i32;
    let mut l479: i32 = 0i32;
    let mut l480: i32 = 0i32;
    let mut l481: i32 = 0i32;
    let mut l482: i32 = 0i32;
    let mut l483: i32 = 0i32;
    let mut l484: i32 = 0i32;
    let mut l485: i32 = 0i32;
    let mut l486: i32 = 0i32;
    let mut l487: i32 = 0i32;
    let mut l488: i32 = 0i32;
    let mut l489: i32 = 0i32;
    let mut l490: i32 = 0i32;
    let mut l491: i32 = 0i32;
    let mut l492: i32 = 0i32;
    let mut l493: i32 = 0i32;
    let mut l494: i32 = 0i32;
    let mut l495: i32 = 0i32;
    let mut l496: i32 = 0i32;
    let mut l497: i32 = 0i32;
    let mut l498: i32 = 0i32;
    let mut l499: i32 = 0i32;
    let mut l500: i32 = 0i32;
    let mut l501: i32 = 0i32;
    let mut l502: i32 = 0i32;
    let mut l503: i32 = 0i32;
    let mut l504: i32 = 0i32;
    let mut l505: i32 = 0i32;
    let mut l506: i32 = 0i32;
    let mut l507: i32 = 0i32;
    let mut l508: i32 = 0i32;
    let mut l509: i32 = 0i32;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i32 = 0i32;
    let mut l513: i32 = 0i32;
    let mut l514: i32 = 0i32;
    let mut l515: i32 = 0i32;
    let mut l516: i32 = 0i32;
    let mut l517: i32 = 0i32;
    let mut l518: i32 = 0i32;
    let mut l519: i32 = 0i32;
    let mut l520: i32 = 0i32;
    let mut l521: i32 = 0i32;
    let mut l522: i32 = 0i32;
    let mut l523: i32 = 0i32;
    let mut l524: i32 = 0i32;
    let mut l525: i32 = 0i32;
    let mut l526: i32 = 0i32;
    let mut l527: i32 = 0i32;
    let mut l528: i32 = 0i32;
    let mut l529: i32 = 0i32;
    let mut l530: i32 = 0i32;
    let mut l531: i32 = 0i32;
    let mut l532: i32 = 0i32;
    let mut l533: i32 = 0i32;
    let mut l534: i32 = 0i32;
    let mut l535: i32 = 0i32;
    let mut l536: i32 = 0i32;
    let mut l537: i32 = 0i32;
    let mut l538: i32 = 0i32;
    let mut l539: i32 = 0i32;
    let mut l540: i32 = 0i32;
    let mut l541: i32 = 0i32;
    let mut l542: i32 = 0i32;
    let mut l543: i32 = 0i32;
    let mut l544: i32 = 0i32;
    let mut l545: i32 = 0i32;
    let mut l546: i32 = 0i32;
    let mut l547: i64 = 0i64;
    let mut l548: i64 = 0i64;
    let mut l549: i64 = 0i64;
    let mut l550: i32 = 0i32;
    let mut l551: i64 = 0i64;
    let mut l552: i64 = 0i64;
    let mut l553: i64 = 0i64;
    let mut l554: i32 = 0i32;
    let mut l555: i32 = 0i32;
    let mut l556: i32 = 0i32;
    let mut l557: i64 = 0i64;
    let mut l558: i64 = 0i64;
    let mut l559: i32 = 0i32;
    let mut l560: i32 = 0i32;
    let mut l561: i32 = 0i32;
    let mut l562: i64 = 0i64;
    let mut l563: i64 = 0i64;
    let mut l564: i64 = 0i64;
    let mut l565: i64 = 0i64;
    let mut l566: i64 = 0i64;
    let mut l567: i32 = 0i32;
    let mut l568: i32 = 0i32;
    let mut l569: i32 = 0i32;
    let mut l570: i64 = 0i64;
    let mut l571: i64 = 0i64;
    let mut l572: i32 = 0i32;
    let mut l573: i32 = 0i32;
    let mut l574: i32 = 0i32;
    let mut l575: i32 = 0i32;
    let mut l576: i32 = 0i32;
    let mut l577: i32 = 0i32;
    let mut l578: i32 = 0i32;
    let mut l579: i32 = 0i32;
    let mut l580: i32 = 0i32;
    let mut l581: i32 = 0i32;
    let mut l582: i32 = 0i32;
    let mut l583: i32 = 0i32;
    let mut l584: i32 = 0i32;
    let mut l585: i32 = 0i32;
    let mut l586: i32 = 0i32;
    let mut l587: i32 = 0i32;
    let mut l588: i32 = 0i32;
    let mut l589: i32 = 0i32;
    let mut l590: i32 = 0i32;
    let mut l591: i32 = 0i32;
    let mut l592: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    l3 = l0;
    l4 = 0i64;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l3, l4, host)?;
    l2 = s_i64_0;
    l5 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 54i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 8017287467666271557i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 6008721594768520814i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 6300347206925382260i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 8031728383256523617i64)?;
            ops::i32_store8(vm, 0, l7, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l7, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l7, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l7, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l7, 52u32, 111i32)?;
            ops::i32_store8(vm, 0, l7, 53u32, 110i32)?;
            l8 = l7;
            let __t0 = l8;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
        } else {
        }
    }
    l9 = l0;
    l10 = l2;
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l9, l10, l14, host)?;
    l15 = s_i32_0;
    l16 = l1;
    l17 = l15;
    l18 = 1116720i64;
    l19 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l16, l17, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l23 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l23)?;
            ops::i32_store(vm, 0, l27, 4u32, l25)?;
            ops::i32_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l28));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 5u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 66i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l29, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l29, 40u32, 2338621054691339372i64)?;
            ops::i64_store(vm, 0, l29, 48u32, 7599578554797876578i64)?;
            ops::i64_store(vm, 0, l29, 56u32, 3905219437600467060i64)?;
            ops::i32_store8(vm, 0, l29, 64u32, 48i32)?;
            ops::i32_store8(vm, 0, l29, 65u32, 56i32)?;
            l30 = l29;
            let __t1 = l30;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t1);
        } else {
        }
    }
    l31 = l0;
    l32 = l2;
    l33 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l32, l33, host)?;
    l34 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l31, l34, host)?;
    l2 = s_i64_0;
    l35 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
    l36 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l35, l36, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 66i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l37, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l37, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l37, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l37, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l37, 48u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l37, 56u32, 7308626857453232221i64)?;
            ops::i32_store8(vm, 0, l37, 64u32, 110i32)?;
            ops::i32_store8(vm, 0, l37, 65u32, 116i32)?;
            l38 = l37;
            let __t2 = l38;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t2);
        } else {
        }
    }
    l39 = 0i32;
    l40 = l0;
    l41 = l2;
    l42 = 1114112i64;
    l43 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i64_store(vm, 0, l44, 0u32, l42)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    l45 = l44;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l40, l41, l45, host)?;
    l46 = s_i32_0;
    l47 = 1114370i64;
    l48 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    l50 = l49;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l46, l50, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l39 = 1i32;
            l51 = l0;
            l52 = l2;
            l53 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l52, l53, host)?;
            l54 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l51, l54, host)?;
            l2 = s_i64_0;
        } else {
        }
    }
    l55 = l0;
    l56 = l2;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l55, l56, host)?;
    l57 = s_i32_0;
    l58 = l57;
    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
    l59 = s_i32_0;
    l60 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l59, l60, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
            l61 = s_i32_0;
            l62 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l61, 8u32)?;
            l63 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l62, l63, host)?;
            l2 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
            l64 = s_i32_0;
            l65 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            l68 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l65)?;
            ops::i32_store(vm, 0, l69, 4u32, l67)?;
            ops::i32_store(vm, 0, l69, 8u32, l68)?;
            l70 = l69;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l70));
        }
    }
    l71 = s_i32_0;
    'blk_7: {
        if l39 != 0 {
            l72 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
            l73 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l72, l73, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l74 = l0;
                    l75 = l2;
                    l76 = 1114112i64;
                    l77 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                    l79 = l78;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l74, l75, l79, host)?;
                    l80 = s_i32_0;
                    l81 = 1114371i64;
                    l82 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                    l84 = l83;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l80, l84, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 84i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 68i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 68i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l85, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l85, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l85, 32u32, 2321945572294214702i64)?;
                    ops::i64_store(vm, 0, l85, 40u32, 7310579615589884272i64)?;
                    ops::i64_store(vm, 0, l85, 48u32, 7593478464387358834i64)?;
                    ops::i64_store(vm, 0, l85, 56u32, 4836987397590902126i64)?;
                    ops::i64_store(vm, 0, l85, 64u32, 7152970142848544367i64)?;
                    ops::i64_store(vm, 0, l85, 72u32, 8022150560166868051i64)?;
                    ops::i32_store8(vm, 0, l85, 80u32, 87i32)?;
                    ops::i32_store8(vm, 0, l85, 81u32, 97i32)?;
                    ops::i32_store8(vm, 0, l85, 82u32, 115i32)?;
                    ops::i32_store8(vm, 0, l85, 83u32, 109i32)?;
                    l86 = l85;
                    let __t3 = l86;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t3);
                } else {
                }
            }
            l87 = l0;
            l88 = l2;
            l89 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l88, l89, host)?;
            l90 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l87, l90, host)?;
            l2 = s_i64_0;
        } else {
        }
    }
    l91 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
    l92 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l91, l92, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 88i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 72i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 72i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l93, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l93, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l93, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l93, 40u32, 8243122676036563822i64)?;
            ops::i64_store(vm, 0, l93, 48u32, 8390880615077987104i64)?;
            ops::i64_store(vm, 0, l93, 56u32, 7453010373643559748i64)?;
            ops::i64_store(vm, 0, l93, 64u32, 6566368599027969876i64)?;
            ops::i64_store(vm, 0, l93, 72u32, 2332133905960957043i64)?;
            ops::i64_store(vm, 0, l93, 80u32, 8389754676633367137i64)?;
            l94 = l93;
            let __t4 = l94;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t4);
        } else {
        }
    }
    l96 = l71;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l96, host)?;
    l95 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
    l97 = s_i64_0;
    l98 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l97, l98, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 83i32, host)?;
            vm.deduct_1(host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l99, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l99, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l99, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l99, 40u32, 7165055622724282226i64)?;
            ops::i64_store(vm, 0, l99, 48u32, 8026294645344791925i64)?;
            ops::i64_store(vm, 0, l99, 56u32, 7935469461478405230i64)?;
            ops::i64_store(vm, 0, l99, 64u32, 8391722768137527407i64)?;
            ops::i64_store(vm, 0, l99, 72u32, 7741533966962549345i64)?;
            ops::i32_store8(vm, 0, l99, 80u32, 101i32)?;
            ops::i32_store8(vm, 0, l99, 81u32, 110i32)?;
            ops::i32_store8(vm, 0, l99, 82u32, 115i32)?;
            l100 = l99;
            let __t5 = l100;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t5);
        } else {
        }
    }
    l101 = l95;
    vm.deduct_1(host)?;
    l102 = 0i64;
    l103 = 1114112i64;
    l104 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l105 = s_i32_0;
    ops::i64_store(vm, 0, l105, 0u32, l103)?;
    ops::i64_store(vm, 0, l105, 8u32, l104)?;
    l106 = l105;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l101, l102, l106, host)?;
    l107 = s_i32_0;
    l109 = l107;
    l110 = 1114753i64;
    l111 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i64_store(vm, 0, l112, 0u32, l110)?;
    ops::i64_store(vm, 0, l112, 8u32, l111)?;
    l113 = l112;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l109, l113, host)?;
    l108 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l108, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l114 = l107;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l114, host)?;
            l115 = s_i32_0;
            l116 = 8589934592i64;
            l117 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l118 = s_i32_0;
            ops::i64_store(vm, 0, l118, 0u32, l116)?;
            ops::i64_store(vm, 0, l118, 8u32, l117)?;
            l119 = l118;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l115, l119, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l120 = l1;
            l121 = l107;
            l122 = 1114753i64;
            l123 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l124 = s_i32_0;
            ops::i64_store(vm, 0, l124, 0u32, l122)?;
            ops::i64_store(vm, 0, l124, 8u32, l123)?;
            l125 = l124;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l120, l121, l125, host)?;
            l126 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l126, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l127 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                    ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                    l129 = l128;
                    s_i32_0 = ops::i32_load(vm, 0, l126, 8u32)?;
                    l130 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store(vm, 0, l131, 0u32, l127)?;
                    ops::i32_store(vm, 0, l131, 4u32, l129)?;
                    ops::i32_store(vm, 0, l131, 8u32, l130)?;
                    l132 = l131;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l132));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 5u32)?;
            l108 = s_i32_0;
        } else {
        }
    }
    'blk_15: {
        if l108 != 0 {
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, s_i64_0, host)?;
            l133 = s_i32_0;
            l134 = l133;
            l135 = 1114753i64;
            l136 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l137 = s_i32_0;
            ops::i64_store(vm, 0, l137, 0u32, l135)?;
            ops::i64_store(vm, 0, l137, 8u32, l136)?;
            l138 = l137;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l134, l138, host)?;
            l139 = l95;
            l140 = 1i64;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
            l141 = s_i64_0;
            l142 = l140;
            l143 = l141;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 21usize, l142, l143, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l144 = l141;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l139, host)?;
                    l145 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 21usize, l144, l145, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    l146 = 1i32;
                    l147 = l139;
                    l148 = l140;
                    l149 = l141;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 22usize, l147, l148, l149, host)?;
                    l150 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l151 = s_i32_0;
                    ops::i32_store8(vm, 0, l151, 0u32, l146)?;
                    ops::i32_store(vm, 0, l151, 4u32, l150)?;
                    s_i32_0 = l151;
                } else {
                    l152 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l153 = s_i32_0;
                    ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
                    ops::i32_store(vm, 0, l153, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l153, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
                    l154 = l153;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l155 = s_i32_0;
                    ops::i32_store8(vm, 0, l155, 0u32, l152)?;
                    ops::i32_store(vm, 0, l155, 4u32, l154)?;
                    s_i32_0 = l155;
                }
            }
            l156 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l156, 0u32)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l156, 4u32)?;
                    l157 = s_i32_0;
                    l158 = l133;
                    l159 = l157;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l158, l159, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l133, host)?;
            l160 = s_i32_0;
            l161 = l160;
            l162 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, l161, l162, host)?;
            l163 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
            l164 = s_i32_0;
            l165 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l164, l165, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l163, 4u32)?;
                    l166 = s_i32_0;
                    l167 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l167, host)?;
                    l168 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l168, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l168, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l169 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l170 = s_i32_0;
                            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                            ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                            l171 = l170;
                            s_i32_0 = ops::i32_load(vm, 0, l168, 12u32)?;
                            l172 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l173 = s_i32_0;
                            ops::i32_store(vm, 0, l173, 0u32, l169)?;
                            ops::i32_store(vm, 0, l173, 4u32, l171)?;
                            ops::i32_store(vm, 0, l173, 8u32, l172)?;
                            l174 = l173;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l174));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l168, 8u32)?;
                    l175 = s_i32_0;
                    l176 = 0i64;
                    l177 = l176;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l175, host)?;
                    l178 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l177, l178, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            l179 = 1i32;
                            l180 = l175;
                            l181 = l176;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 28usize, l180, l181, host)?;
                            l182 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l183 = s_i32_0;
                            ops::i32_store8(vm, 0, l183, 0u32, l179)?;
                            ops::i32_store(vm, 0, l183, 4u32, l182)?;
                            s_i32_0 = l183;
                        } else {
                            l184 = 0i32;
                            l185 = 0i64;
                            l186 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l187 = s_i32_0;
                            ops::i64_store(vm, 0, l187, 0u32, l185)?;
                            ops::i64_store(vm, 0, l187, 8u32, l186)?;
                            l188 = l187;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l189 = s_i32_0;
                            ops::i32_store8(vm, 0, l189, 0u32, l184)?;
                            ops::i32_store(vm, 0, l189, 4u32, l188)?;
                            s_i32_0 = l189;
                        }
                    }
                    l190 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l190, 0u32)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l190, 4u32)?;
                            l191 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l166, 0u32)?;
                            l192 = s_i32_0;
                            l193 = l191;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l192, l193, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 85i32, host)?;
                                    l194 = s_i32_0;
                                    ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
                                    ops::i32_store(vm, 0, l194, 4u32, 69i32)?;
                                    ops::i32_store(vm, 0, l194, 8u32, 69i32)?;
                                    ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l194, 16u32, 8026576111581163081i64)?;
                                    ops::i64_store(vm, 0, l194, 24u32, 4909051611330737507i64)?;
                                    ops::i64_store(vm, 0, l194, 32u32, 7597607967075475555i64)?;
                                    ops::i64_store(vm, 0, l194, 40u32, 7234299854336630894i64)?;
                                    ops::i64_store(vm, 0, l194, 48u32, 7311146993687011443i64)?;
                                    ops::i64_store(vm, 0, l194, 56u32, 2334102031857971232i64)?;
                                    ops::i64_store(vm, 0, l194, 64u32, 7431059667674167635i64)?;
                                    ops::i64_store(vm, 0, l194, 72u32, 7020675452145525106i64)?;
                                    ops::i32_store8(vm, 0, l194, 80u32, 112i32)?;
                                    ops::i32_store8(vm, 0, l194, 81u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l194, 82u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l194, 83u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l194, 84u32, 116i32)?;
                                    l195 = l194;
                                    let __t6 = l195;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t6);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l196 = l95;
                    s_i64_0 = ops::i64_load(vm, 0, l166, 8u32)?;
                    l197 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
                    l198 = s_i64_0;
                    l199 = l197;
                    l200 = l198;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 21usize, l199, l200, host)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l201 = l198;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l196, host)?;
                            l202 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 21usize, l201, l202, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_25: {
                        if s_i32_0 != 0 {
                            l203 = 1i32;
                            l204 = l196;
                            l205 = l197;
                            l206 = l198;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 22usize, l204, l205, l206, host)?;
                            l207 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l208 = s_i32_0;
                            ops::i32_store8(vm, 0, l208, 0u32, l203)?;
                            ops::i32_store(vm, 0, l208, 4u32, l207)?;
                            s_i32_0 = l208;
                        } else {
                            l209 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l210 = s_i32_0;
                            ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
                            ops::i32_store(vm, 0, l210, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l210, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
                            l211 = l210;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l212 = s_i32_0;
                            ops::i32_store8(vm, 0, l212, 0u32, l209)?;
                            ops::i32_store(vm, 0, l212, 4u32, l211)?;
                            s_i32_0 = l212;
                        }
                    }
                    l213 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l213, 0u32)?;
                    'blk_26: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l213, 4u32)?;
                            l214 = s_i32_0;
                            l215 = l214;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l215, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l216 = s_i32_0;
                            ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
                            ops::i32_store(vm, 0, l216, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l216, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
                            s_i32_0 = l216;
                        }
                    }
                    l95 = s_i32_0;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
                    l217 = s_i32_0;
                    l218 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l217, l218, host)?;
                    'blk_27: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 75i32, host)?;
                            l219 = s_i32_0;
                            ops::i32_store(vm, 0, l219, 0u32, ops::i32_add(l219, 16i32))?;
                            ops::i32_store(vm, 0, l219, 4u32, 59i32)?;
                            ops::i32_store(vm, 0, l219, 8u32, 59i32)?;
                            ops::i32_store(vm, 0, l219, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l219, 16u32, 2334106421097295433i64)?;
                            ops::i64_store(vm, 0, l219, 24u32, 2334956330749617516i64)?;
                            ops::i64_store(vm, 0, l219, 32u32, 8315162648046563419i64)?;
                            ops::i64_store(vm, 0, l219, 40u32, 7957695015410037347i64)?;
                            ops::i64_store(vm, 0, l219, 48u32, 7306080439996325981i64)?;
                            ops::i64_store(vm, 0, l219, 56u32, 2338605601487156256i64)?;
                            ops::i64_store(vm, 0, l219, 64u32, 7887319652481655620i64)?;
                            ops::i32_store8(vm, 0, l219, 72u32, 101i32)?;
                            ops::i32_store8(vm, 0, l219, 73u32, 110i32)?;
                            ops::i32_store8(vm, 0, l219, 74u32, 116i32)?;
                            l220 = l219;
                            let __t7 = l220;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t7);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l163, 8u32)?;
                            l221 = s_i32_0;
                            l222 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l223 = s_i32_0;
                            ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
                            ops::i32_store(vm, 0, l223, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l223, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
                            l224 = l223;
                            l225 = l221;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l226 = s_i32_0;
                            ops::i32_store(vm, 0, l226, 0u32, l222)?;
                            ops::i32_store(vm, 0, l226, 4u32, l224)?;
                            ops::i32_store(vm, 0, l226, 8u32, l225)?;
                            l227 = l226;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l227));
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
            vm.deduct_1(host)?;
            l228 = s_i64_0;
            l229 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l228, l229, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 78i32, host)?;
                    l230 = s_i32_0;
                    ops::i32_store(vm, 0, l230, 0u32, ops::i32_add(l230, 16i32))?;
                    ops::i32_store(vm, 0, l230, 4u32, 62i32)?;
                    ops::i32_store(vm, 0, l230, 8u32, 62i32)?;
                    ops::i32_store(vm, 0, l230, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l230, 16u32, 4909051572709908820i64)?;
                    ops::i64_store(vm, 0, l230, 24u32, 7308626840223228003i64)?;
                    ops::i64_store(vm, 0, l230, 32u32, 7022359143660942446i64)?;
                    ops::i64_store(vm, 0, l230, 40u32, 8749489599638892137i64)?;
                    ops::i64_store(vm, 0, l230, 48u32, 7232620925712097568i64)?;
                    ops::i64_store(vm, 0, l230, 56u32, 7598822069473866597i64)?;
                    ops::i64_store(vm, 0, l230, 64u32, 7935452968665509487i64)?;
                    ops::i32_store8(vm, 0, l230, 72u32, 111i32)?;
                    ops::i32_store8(vm, 0, l230, 73u32, 32i32)?;
                    ops::i32_store8(vm, 0, l230, 74u32, 98i32)?;
                    ops::i32_store8(vm, 0, l230, 75u32, 111i32)?;
                    ops::i32_store8(vm, 0, l230, 76u32, 100i32)?;
                    ops::i32_store8(vm, 0, l230, 77u32, 121i32)?;
                    l231 = l230;
                    let __t8 = l231;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t8);
                } else {
                }
            }
        } else {
        }
    }
    l232 = l95;
    l233 = 0i64;
    l234 = 1114112i64;
    l235 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l236 = s_i32_0;
    ops::i64_store(vm, 0, l236, 0u32, l234)?;
    ops::i64_store(vm, 0, l236, 8u32, l235)?;
    l237 = l236;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l232, l233, l237, host)?;
    l238 = s_i32_0;
    l239 = l238;
    l240 = 1116039i64;
    l241 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l242 = s_i32_0;
    ops::i64_store(vm, 0, l242, 0u32, l240)?;
    ops::i64_store(vm, 0, l242, 8u32, l241)?;
    l243 = l242;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l239, l243, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l244 = l95;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l244, host)?;
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l245 = l1;
            l246 = l95;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l245, l246, host)?;
            l247 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l247, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_31: {
                if s_i32_0 != 0 {
                    l248 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l249 = s_i32_0;
                    ops::i32_store(vm, 0, l249, 0u32, ops::i32_add(l249, 16i32))?;
                    ops::i32_store(vm, 0, l249, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l249, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l249, 12u32, 1i32)?;
                    l250 = l249;
                    s_i32_0 = ops::i32_load(vm, 0, l247, 8u32)?;
                    l251 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l252 = s_i32_0;
                    ops::i32_store(vm, 0, l252, 0u32, l248)?;
                    ops::i32_store(vm, 0, l252, 4u32, l250)?;
                    ops::i32_store(vm, 0, l252, 8u32, l251)?;
                    l253 = l252;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l253));
                } else {
                }
            }
            l254 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l247, 8u32)?;
            l255 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l256 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l256, 0u32, ops::i32_add(l256, 16i32))?;
            ops::i32_store(vm, 0, l256, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l256, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l256, 12u32, 1i32)?;
            l257 = l256;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l258 = s_i32_0;
            ops::i32_store(vm, 0, l258, 0u32, l254)?;
            ops::i32_store(vm, 0, l258, 4u32, l255)?;
            ops::i32_store(vm, 0, l258, 8u32, l257)?;
            l259 = l258;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l259));
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
    l260 = s_i64_0;
    l261 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l260, l261, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            l262 = l1;
            l263 = l238;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l262, l263, host)?;
            l264 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, l264, host)?;
            l265 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l265, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l265, 4u32)?;
            l266 = s_i32_0;
            l267 = 2i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, l266, l267, host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    l268 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l269 = s_i32_0;
                    ops::i32_store(vm, 0, l269, 0u32, ops::i32_add(l269, 16i32))?;
                    ops::i32_store(vm, 0, l269, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l269, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l269, 12u32, 1i32)?;
                    l270 = l269;
                    s_i32_0 = ops::i32_load(vm, 0, l265, 8u32)?;
                    l271 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l272 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l272, 0u32, l268)?;
                    ops::i32_store(vm, 0, l272, 4u32, l270)?;
                    ops::i32_store(vm, 0, l272, 8u32, l271)?;
                    l273 = l272;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l273));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l265, 4u32)?;
            l274 = s_i32_0;
            l275 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, l274, l275, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    l276 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l265, 8u32)?;
                    l277 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l276, l277, host)?;
                    l278 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l278, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            l279 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l280 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l280, 0u32, ops::i32_add(l280, 16i32))?;
                            ops::i32_store(vm, 0, l280, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l280, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l280, 12u32, 1i32)?;
                            l281 = l280;
                            s_i32_0 = ops::i32_load(vm, 0, l278, 8u32)?;
                            l282 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l283 = s_i32_0;
                            ops::i32_store(vm, 0, l283, 0u32, l279)?;
                            ops::i32_store(vm, 0, l283, 4u32, l281)?;
                            ops::i32_store(vm, 0, l283, 8u32, l282)?;
                            l284 = l283;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l284));
                        } else {
                        }
                    }
                    l285 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l278, 8u32)?;
                    l286 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l287 = s_i32_0;
                    ops::i32_store(vm, 0, l287, 0u32, ops::i32_add(l287, 16i32))?;
                    ops::i32_store(vm, 0, l287, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l287, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l287, 12u32, 1i32)?;
                    l288 = l287;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l289 = s_i32_0;
                    ops::i32_store(vm, 0, l289, 0u32, l285)?;
                    ops::i32_store(vm, 0, l289, 4u32, l286)?;
                    ops::i32_store(vm, 0, l289, 8u32, l288)?;
                    l290 = l289;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l290));
                } else {
                }
            }
        } else {
        }
    }
    l291 = l1;
    l292 = l238;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l291, l292, host)?;
    l293 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l293, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l293, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_36: {
        if s_i32_0 != 0 {
            l294 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l295 = s_i32_0;
            ops::i32_store(vm, 0, l295, 0u32, ops::i32_add(l295, 16i32))?;
            ops::i32_store(vm, 0, l295, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l295, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l295, 12u32, 1i32)?;
            l296 = l295;
            s_i32_0 = ops::i32_load(vm, 0, l293, 12u32)?;
            l297 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l298 = s_i32_0;
            ops::i32_store(vm, 0, l298, 0u32, l294)?;
            ops::i32_store(vm, 0, l298, 4u32, l296)?;
            ops::i32_store(vm, 0, l298, 8u32, l297)?;
            l299 = l298;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l299));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l293, 8u32)?;
    l300 = s_i32_0;
    vm.deduct_1(host)?;
    l301 = l300;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l302 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 36usize, l301, l302, host)?;
    'blk_37: {
        if s_i32_0 != 0 {
            l303 = l1;
            l304 = l95;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l303, l304, host)?;
            l305 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l305, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    l306 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l307 = s_i32_0;
                    ops::i32_store(vm, 0, l307, 0u32, ops::i32_add(l307, 16i32))?;
                    ops::i32_store(vm, 0, l307, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l307, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l307, 12u32, 1i32)?;
                    l308 = l307;
                    s_i32_0 = ops::i32_load(vm, 0, l305, 8u32)?;
                    l309 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l310 = s_i32_0;
                    ops::i32_store(vm, 0, l310, 0u32, l306)?;
                    ops::i32_store(vm, 0, l310, 4u32, l308)?;
                    ops::i32_store(vm, 0, l310, 8u32, l309)?;
                    l311 = l310;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l311));
                } else {
                }
            }
            l312 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l305, 8u32)?;
            l313 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l314 = s_i32_0;
            ops::i32_store(vm, 0, l314, 0u32, ops::i32_add(l314, 16i32))?;
            ops::i32_store(vm, 0, l314, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l314, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l314, 12u32, 1i32)?;
            l315 = l314;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l316 = s_i32_0;
            ops::i32_store(vm, 0, l316, 0u32, l312)?;
            ops::i32_store(vm, 0, l316, 4u32, l313)?;
            ops::i32_store(vm, 0, l316, 8u32, l315)?;
            l317 = l316;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l317));
        } else {
        }
    }
    l318 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l318, host)?;
    l319 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l319, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l319, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_39: {
        if s_i32_0 != 0 {
            l320 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l321 = s_i32_0;
            ops::i32_store(vm, 0, l321, 0u32, ops::i32_add(l321, 16i32))?;
            ops::i32_store(vm, 0, l321, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l321, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l321, 12u32, 1i32)?;
            l322 = l321;
            s_i32_0 = ops::i32_load(vm, 0, l319, 12u32)?;
            l323 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l324 = s_i32_0;
            ops::i32_store(vm, 0, l324, 0u32, l320)?;
            ops::i32_store(vm, 0, l324, 4u32, l322)?;
            ops::i32_store(vm, 0, l324, 8u32, l323)?;
            l325 = l324;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l325));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l319, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
    l326 = s_i64_0;
    l327 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l326, l327, host)?;
    'blk_40: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 80i32, host)?;
            l328 = s_i32_0;
            ops::i32_store(vm, 0, l328, 0u32, ops::i32_add(l328, 16i32))?;
            ops::i32_store(vm, 0, l328, 4u32, 64i32)?;
            ops::i32_store(vm, 0, l328, 8u32, 64i32)?;
            ops::i32_store(vm, 0, l328, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l328, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l328, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l328, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l328, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l328, 48u32, 8101242550510120480i64)?;
            ops::i64_store(vm, 0, l328, 56u32, 7310595060052031860i64)?;
            ops::i64_store(vm, 0, l328, 64u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l328, 72u32, 8390039475830484595i64)?;
            l329 = l328;
            let __t9 = l329;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t9);
        } else {
        }
    }
    l330 = l1;
    l331 = l300;
    l332 = 1116039i64;
    l333 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l334 = s_i32_0;
    ops::i64_store(vm, 0, l334, 0u32, l332)?;
    ops::i64_store(vm, 0, l334, 8u32, l333)?;
    l335 = l334;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 37usize, l330, l331, l335, host)?;
    l336 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l336, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l336, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_41: {
        if s_i32_0 != 0 {
            l337 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l338 = s_i32_0;
            ops::i32_store(vm, 0, l338, 0u32, ops::i32_add(l338, 16i32))?;
            ops::i32_store(vm, 0, l338, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l338, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l338, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l339 = l338;
            s_i32_0 = ops::i32_load(vm, 0, l336, 12u32)?;
            l340 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l341 = s_i32_0;
            ops::i32_store(vm, 0, l341, 0u32, l337)?;
            ops::i32_store(vm, 0, l341, 4u32, l339)?;
            ops::i32_store(vm, 0, l341, 8u32, l340)?;
            l342 = l341;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l342));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l336, 8u32)?;
    l343 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l345 = s_i32_0;
    ops::i32_store(vm, 0, l345, 0u32, ops::i32_add(l345, 16i32))?;
    ops::i32_store(vm, 0, l345, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l345, 8u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l345, 12u32, 1i32)?;
    l344 = l345;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l343, host)?;
    l346 = s_i64_0;
    l347 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l346, l347, host)?;
    'blk_42: {
        if s_i32_0 != 0 {
            l348 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 38usize, l348, host)?;
            l349 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l349, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l349, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_43: {
                if s_i32_0 != 0 {
                    l350 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l351 = s_i32_0;
                    ops::i32_store(vm, 0, l351, 0u32, ops::i32_add(l351, 16i32))?;
                    ops::i32_store(vm, 0, l351, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l351, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l351, 12u32, 1i32)?;
                    l352 = l351;
                    s_i32_0 = ops::i32_load(vm, 0, l349, 12u32)?;
                    l353 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l354 = s_i32_0;
                    ops::i32_store(vm, 0, l354, 0u32, l350)?;
                    ops::i32_store(vm, 0, l354, 4u32, l352)?;
                    ops::i32_store(vm, 0, l354, 8u32, l353)?;
                    l355 = l354;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l355));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l349, 8u32)?;
            l344 = s_i32_0;
            l356 = l1;
            l357 = l344;
            l358 = l300;
            l359 = 1116039i64;
            l360 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l361 = s_i32_0;
            ops::i64_store(vm, 0, l361, 0u32, l359)?;
            ops::i64_store(vm, 0, l361, 8u32, l360)?;
            l362 = l361;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 39usize, l356, l357, l358, l362, host)?;
            l363 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l363, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l363, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_44: {
                if s_i32_0 != 0 {
                    l364 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l365 = s_i32_0;
                    ops::i32_store(vm, 0, l365, 0u32, ops::i32_add(l365, 16i32))?;
                    ops::i32_store(vm, 0, l365, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l365, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l365, 12u32, 1i32)?;
                    l366 = l365;
                    s_i32_0 = ops::i32_load(vm, 0, l363, 12u32)?;
                    l367 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l368 = s_i32_0;
                    ops::i32_store(vm, 0, l368, 0u32, l364)?;
                    ops::i32_store(vm, 0, l368, 4u32, l366)?;
                    ops::i32_store(vm, 0, l368, 8u32, l367)?;
                    l369 = l368;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l369));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l363, 8u32)?;
            l343 = s_i32_0;
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l343, host)?;
    l370 = s_i64_0;
    l371 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l370, l371, host)?;
    'blk_45: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 83i32, host)?;
            l372 = s_i32_0;
            ops::i32_store(vm, 0, l372, 0u32, ops::i32_add(l372, 16i32))?;
            ops::i32_store(vm, 0, l372, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l372, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l372, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l372, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l372, 24u32, 8243124909658808421i64)?;
            ops::i64_store(vm, 0, l372, 32u32, 8391736016636110196i64)?;
            ops::i64_store(vm, 0, l372, 40u32, 7142834830620061289i64)?;
            ops::i64_store(vm, 0, l372, 48u32, 8462094514329837928i64)?;
            ops::i64_store(vm, 0, l372, 56u32, 8742366960238486638i64)?;
            ops::i64_store(vm, 0, l372, 64u32, 7021788157996004467i64)?;
            ops::i64_store(vm, 0, l372, 72u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l372, 80u32, 104i32)?;
            ops::i32_store8(vm, 0, l372, 81u32, 111i32)?;
            ops::i32_store8(vm, 0, l372, 82u32, 116i32)?;
            l373 = l372;
            let __t10 = l373;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t10);
        } else {
        }
    }
    l374 = l95;
    l375 = l343;
    s_i32_0 = ops::i32_load(vm, 0, l375, 0u32)?;
    l376 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l375, 4u32)?;
    l377 = s_i32_0;
    l378 = 0i32;
    'blk_46: {
        'blk_47: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l378, l377) != 0 {
                break 'blk_46;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l376, ops::i32_mul(l378, 4i32)), 0u32)?;
            l379 = s_i32_0;
            'blk_48: {
                l380 = l374;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l380, host)?;
                l381 = s_i32_0;
                l382 = l381;
                l383 = 0i64;
                s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                l384 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l382, l383, l384, host)?;
                l385 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 40usize, l385, host)?;
                l386 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l379, 12u32)?;
                l387 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 40usize, l387, host)?;
                l388 = s_i32_0;
                l389 = 1927i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l388, l389, host)?;
                l390 = s_i32_0;
                l391 = l386;
                l392 = 2192i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l391, l392, host)?;
                l393 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l379, 8u32)?;
                l394 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 40usize, l394, host)?;
                l395 = s_i32_0;
                l396 = 2221i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l395, l396, host)?;
                l397 = s_i32_0;
                l398 = l386;
                l399 = 2221i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l398, l399, host)?;
                'blk_49: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l400 = l386;
                        l401 = 2192i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l400, l401, host)?;
                    }
                }
                l402 = s_i32_0;
                l403 = l374;
                'blk_50: {
                    if l390 != 0 {
                        s_i32_0 = l393;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_51: {
                    if s_i32_0 != 0 {
                        l404 = l1;
                        l405 = l374;
                        l406 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 41usize, l404, l405, l406, host)?;
                        l407 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l407, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l407, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_52: {
                            if s_i32_0 != 0 {
                                l408 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l409 = s_i32_0;
                                ops::i32_store(vm, 0, l409, 0u32, ops::i32_add(l409, 16i32))?;
                                ops::i32_store(vm, 0, l409, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l409, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l409, 12u32, 1i32)?;
                                l410 = l409;
                                s_i32_0 = ops::i32_load(vm, 0, l407, 8u32)?;
                                l411 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l412 = s_i32_0;
                                ops::i32_store(vm, 0, l412, 0u32, l408)?;
                                ops::i32_store(vm, 0, l412, 4u32, l410)?;
                                ops::i32_store(vm, 0, l412, 8u32, l411)?;
                                l413 = l412;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l413));
                            } else {
                            }
                        }
                        l414 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l407, 8u32)?;
                        l415 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l414, l415, host)?;
                        l416 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l416, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l416, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_53: {
                            if s_i32_0 != 0 {
                                l417 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l418 = s_i32_0;
                                ops::i32_store(vm, 0, l418, 0u32, ops::i32_add(l418, 16i32))?;
                                ops::i32_store(vm, 0, l418, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l418, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l418, 12u32, 1i32)?;
                                l419 = l418;
                                s_i32_0 = ops::i32_load(vm, 0, l416, 8u32)?;
                                l420 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l421 = s_i32_0;
                                ops::i32_store(vm, 0, l421, 0u32, l417)?;
                                ops::i32_store(vm, 0, l421, 4u32, l419)?;
                                ops::i32_store(vm, 0, l421, 8u32, l420)?;
                                l422 = l421;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l422));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l416, 8u32)?;
                        l403 = s_i32_0;
                    } else {
                        'blk_54: {
                            if l397 != 0 {
                                s_i32_0 = l402;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_55: {
                            if s_i32_0 != 0 {
                                l423 = l1;
                                l424 = l374;
                                l425 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 41usize, l423, l424, l425, host)?;
                                l426 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l426, 0u32)?;
                                l1 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l426, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                'blk_56: {
                                    if s_i32_0 != 0 {
                                        l427 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l428 = s_i32_0;
                                        ops::i32_store(vm, 0, l428, 0u32, ops::i32_add(l428, 16i32))?;
                                        ops::i32_store(vm, 0, l428, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l428, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l428, 12u32, 1i32)?;
                                        l429 = l428;
                                        s_i32_0 = ops::i32_load(vm, 0, l426, 8u32)?;
                                        l430 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                        l431 = s_i32_0;
                                        ops::i32_store(vm, 0, l431, 0u32, l427)?;
                                        ops::i32_store(vm, 0, l431, 4u32, l429)?;
                                        ops::i32_store(vm, 0, l431, 8u32, l430)?;
                                        l432 = l431;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l432));
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l426, 8u32)?;
                                l403 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l379, 18u32)?;
                l433 = s_i32_0;
                l434 = 0i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, l433, l434, host)?;
                'blk_57: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l379, 19u32)?;
                        'blk_58: {
                            if s_i32_0 != 0 {
                                l435 = l1;
                                s_i32_0 = ops::i32_load(vm, 0, l379, 24u32)?;
                                l436 = s_i32_0;
                                l437 = l403;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 43usize, l435, l436, l437, host)?;
                            } else {
                                l438 = l1;
                                s_i32_0 = ops::i32_load(vm, 0, l379, 20u32)?;
                                l439 = s_i32_0;
                                l440 = l403;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 44usize, l438, l439, l440, host)?;
                            }
                        }
                        l441 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l441, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l441, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_59: {
                            if s_i32_0 != 0 {
                                l442 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l443 = s_i32_0;
                                ops::i32_store(vm, 0, l443, 0u32, ops::i32_add(l443, 16i32))?;
                                ops::i32_store(vm, 0, l443, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l443, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l443, 12u32, 1i32)?;
                                l444 = l443;
                                s_i32_0 = ops::i32_load(vm, 0, l441, 8u32)?;
                                vm.deduct_1(host)?;
                                l445 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l446 = s_i32_0;
                                ops::i32_store(vm, 0, l446, 0u32, l442)?;
                                ops::i32_store(vm, 0, l446, 4u32, l444)?;
                                ops::i32_store(vm, 0, l446, 8u32, l445)?;
                                l447 = l446;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l447));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l441, 8u32)?;
                        l374 = s_i32_0;
                    } else {
                        l448 = 0i32;
                        l449 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l451 = s_i32_0;
                        ops::i32_store(vm, 0, l451, 0u32, ops::i32_add(l451, 16i32))?;
                        ops::i32_store(vm, 0, l451, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l451, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l451, 12u32, 1i32)?;
                        l450 = l451;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l453 = s_i32_0;
                        ops::i32_store(vm, 0, l453, 0u32, ops::i32_add(l453, 16i32))?;
                        ops::i32_store(vm, 0, l453, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l453, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l453, 12u32, 1i32)?;
                        l452 = l453;
                        l454 = l343;
                        vm.deduct_1(host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l454, 0u32)?;
                        l455 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l454, 4u32)?;
                        l456 = s_i32_0;
                        l457 = 0i32;
                        'blk_60: {
                            'blk_61: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l457, l456) != 0 {
                                    break 'blk_60;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l455, ops::i32_mul(l457, 4i32)), 0u32)?;
                                l458 = s_i32_0;
                                'blk_62: {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l458, 18u32)?;
                                    l459 = s_i32_0;
                                    l460 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, l459, l460, host)?;
                                    'blk_63: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l458, 17u32)?;
                                            'blk_64: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l458, 8u32)?;
                                                    l461 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 40usize, l461, host)?;
                                                    l462 = s_i32_0;
                                                    l463 = 2192i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l462, l463, host)?;
                                                    'blk_65: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l458, 12u32)?;
                                                            l464 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 40usize, l464, host)?;
                                                            l465 = s_i32_0;
                                                            l466 = 1927i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l465, l466, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_66: {
                                        if s_i32_0 != 0 {
                                            l448 = 1i32;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l458, 19u32)?;
                                            l449 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l458, 20u32)?;
                                            l450 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l458, 24u32)?;
                                            l452 = s_i32_0;
                                            break 'blk_60;
                                        } else {
                                        }
                                    }
                                }
                                l457 = ops::i32_add(l457, 1i32);
                                continue 'blk_61;
                                break 'blk_61;
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l448, host)?;
                        'blk_67: {
                            if s_i32_0 != 0 {
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l344, host)?;
                                l467 = s_i64_0;
                                l468 = 0i64;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l467, l468, host)?;
                                'blk_68: {
                                    if s_i32_0 != 0 {
                                        l469 = l1;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 38usize, l469, host)?;
                                        l470 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l470, 0u32)?;
                                        l1 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l470, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                        'blk_69: {
                                            if s_i32_0 != 0 {
                                                l471 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l472 = s_i32_0;
                                                ops::i32_store(vm, 0, l472, 0u32, ops::i32_add(l472, 16i32))?;
                                                ops::i32_store(vm, 0, l472, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l472, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l472, 12u32, 1i32)?;
                                                l473 = l472;
                                                s_i32_0 = ops::i32_load(vm, 0, l470, 12u32)?;
                                                l474 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                                l475 = s_i32_0;
                                                ops::i32_store(vm, 0, l475, 0u32, l471)?;
                                                ops::i32_store(vm, 0, l475, 4u32, l473)?;
                                                ops::i32_store(vm, 0, l475, 8u32, l474)?;
                                                l476 = l475;
                                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l476));
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l470, 8u32)?;
                                        l344 = s_i32_0;
                                    } else {
                                    }
                                }
                                l477 = l344;
                                s_i32_0 = ops::i32_load(vm, 0, l477, 0u32)?;
                                l478 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l477, 4u32)?;
                                l479 = s_i32_0;
                                l480 = 0i32;
                                'blk_70: {
                                    'blk_71: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l480, l479) != 0 {
                                            break 'blk_70;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l478, ops::i32_mul(l480, 4i32)), 0u32)?;
                                        l481 = s_i32_0;
                                        'blk_72: {
                                            s_i32_0 = ops::i32_load(vm, 0, l481, 8u32)?;
                                            l482 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 40usize, l482, host)?;
                                            l483 = s_i32_0;
                                            l484 = 2192i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l483, l484, host)?;
                                            'blk_73: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l481, 12u32)?;
                                                    l485 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 40usize, l485, host)?;
                                                    l486 = s_i32_0;
                                                    l487 = 1927i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l486, l487, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_74: {
                                                if s_i32_0 != 0 {
                                                    l488 = l1;
                                                    s_i32_0 = ops::i32_load(vm, 0, l481, 0u32)?;
                                                    l489 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l488, l489, host)?;
                                                    l490 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l490, 0u32)?;
                                                    l1 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l490, 4u32)?;
                                                    l491 = s_i32_0;
                                                    l492 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, l491, l492, host)?;
                                                    'blk_75: {
                                                        if s_i32_0 != 0 {
                                                            l493 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l494 = s_i32_0;
                                                            ops::i32_store(vm, 0, l494, 0u32, ops::i32_add(l494, 16i32))?;
                                                            ops::i32_store(vm, 0, l494, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l494, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l494, 12u32, 1i32)?;
                                                            l495 = l494;
                                                            s_i32_0 = ops::i32_load(vm, 0, l490, 8u32)?;
                                                            l496 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                                            l497 = s_i32_0;
                                                            ops::i32_store(vm, 0, l497, 0u32, l493)?;
                                                            ops::i32_store(vm, 0, l497, 4u32, l495)?;
                                                            ops::i32_store(vm, 0, l497, 8u32, l496)?;
                                                            l498 = l497;
                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l498));
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l490, 4u32)?;
                                                    l499 = s_i32_0;
                                                    l500 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, l499, l500, host)?;
                                                    'blk_76: {
                                                        if s_i32_0 != 0 {
                                                            l448 = 1i32;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l490, 5u32)?;
                                                            l449 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l490, 8u32)?;
                                                            l450 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l490, 12u32)?;
                                                            l452 = s_i32_0;
                                                            break 'blk_70;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l480 = ops::i32_add(l480, 1i32);
                                        continue 'blk_71;
                                        break 'blk_71;
                                    }
                                }
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l448, host)?;
                        'blk_77: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 81i32, host)?;
                                l501 = s_i32_0;
                                ops::i32_store(vm, 0, l501, 0u32, ops::i32_add(l501, 16i32))?;
                                ops::i32_store(vm, 0, l501, 4u32, 65i32)?;
                                ops::i32_store(vm, 0, l501, 8u32, 65i32)?;
                                ops::i32_store(vm, 0, l501, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l501, 16u32, 8532478939210215246i64)?;
                                ops::i64_store(vm, 0, l501, 24u32, 5504919787791392869i64)?;
                                ops::i64_store(vm, 0, l501, 32u32, 5571869006667674669i64)?;
                                ops::i64_store(vm, 0, l501, 40u32, 8390880615077995296i64)?;
                                ops::i64_store(vm, 0, l501, 48u32, 7236850772546187877i64)?;
                                ops::i64_store(vm, 0, l501, 56u32, 8391183928654719264i64)?;
                                ops::i64_store(vm, 0, l501, 64u32, 7525622121320443237i64)?;
                                ops::i64_store(vm, 0, l501, 72u32, 8027793262296068896i64)?;
                                ops::i32_store8(vm, 0, l501, 80u32, 116i32)?;
                                l502 = l501;
                                let __t11 = l502;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t11);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l379, 0u32)?;
                        l503 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 45usize, l503, host)?;
                        l504 = s_i32_0;
                        l505 = l1;
                        l506 = l504;
                        l507 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 41usize, l505, l506, l507, host)?;
                        l508 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l508, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l508, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_78: {
                            if s_i32_0 != 0 {
                                l509 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l510 = s_i32_0;
                                ops::i32_store(vm, 0, l510, 0u32, ops::i32_add(l510, 16i32))?;
                                ops::i32_store(vm, 0, l510, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l510, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l510, 12u32, 1i32)?;
                                l511 = l510;
                                s_i32_0 = ops::i32_load(vm, 0, l508, 8u32)?;
                                l512 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l513 = s_i32_0;
                                ops::i32_store(vm, 0, l513, 0u32, l509)?;
                                ops::i32_store(vm, 0, l513, 4u32, l511)?;
                                ops::i32_store(vm, 0, l513, 8u32, l512)?;
                                l514 = l513;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l514));
                            } else {
                            }
                        }
                        l515 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l508, 8u32)?;
                        l516 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l515, l516, host)?;
                        l517 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l517, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l517, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_79: {
                            if s_i32_0 != 0 {
                                l518 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l519 = s_i32_0;
                                ops::i32_store(vm, 0, l519, 0u32, ops::i32_add(l519, 16i32))?;
                                ops::i32_store(vm, 0, l519, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l519, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l519, 12u32, 1i32)?;
                                l520 = l519;
                                s_i32_0 = ops::i32_load(vm, 0, l517, 8u32)?;
                                l521 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l522 = s_i32_0;
                                ops::i32_store(vm, 0, l522, 0u32, l518)?;
                                ops::i32_store(vm, 0, l522, 4u32, l520)?;
                                ops::i32_store(vm, 0, l522, 8u32, l521)?;
                                l523 = l522;
                                vm.deduct_1(host)?;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l523));
                            } else {
                            }
                        }
                        'blk_80: {
                            if l449 != 0 {
                                l524 = l1;
                                l525 = l452;
                                s_i32_0 = ops::i32_load(vm, 0, l517, 8u32)?;
                                l526 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 43usize, l524, l525, l526, host)?;
                            } else {
                                l527 = l1;
                                l528 = l450;
                                s_i32_0 = ops::i32_load(vm, 0, l517, 8u32)?;
                                l529 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 44usize, l527, l528, l529, host)?;
                            }
                        }
                        l530 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l530, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l530, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_81: {
                            if s_i32_0 != 0 {
                                l531 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l532 = s_i32_0;
                                ops::i32_store(vm, 0, l532, 0u32, ops::i32_add(l532, 16i32))?;
                                ops::i32_store(vm, 0, l532, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l532, 8u32, 0i32)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l532, 12u32, 1i32)?;
                                l533 = l532;
                                s_i32_0 = ops::i32_load(vm, 0, l530, 8u32)?;
                                l534 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l535 = s_i32_0;
                                ops::i32_store(vm, 0, l535, 0u32, l531)?;
                                ops::i32_store(vm, 0, l535, 4u32, l533)?;
                                ops::i32_store(vm, 0, l535, 8u32, l534)?;
                                l536 = l535;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l536));
                            } else {
                            }
                        }
                        l537 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l530, 8u32)?;
                        l538 = s_i32_0;
                        l539 = l403;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 44usize, l537, l538, l539, host)?;
                        l540 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l540, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l540, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        vm.deduct_1(host)?;
                        'blk_82: {
                            if s_i32_0 != 0 {
                                l541 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l542 = s_i32_0;
                                ops::i32_store(vm, 0, l542, 0u32, ops::i32_add(l542, 16i32))?;
                                ops::i32_store(vm, 0, l542, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l542, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l542, 12u32, 1i32)?;
                                l543 = l542;
                                s_i32_0 = ops::i32_load(vm, 0, l540, 8u32)?;
                                l544 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l545 = s_i32_0;
                                ops::i32_store(vm, 0, l545, 0u32, l541)?;
                                ops::i32_store(vm, 0, l545, 4u32, l543)?;
                                ops::i32_store(vm, 0, l545, 8u32, l544)?;
                                l546 = l545;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l546));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l540, 8u32)?;
                        l374 = s_i32_0;
                    }
                }
            }
            l378 = ops::i32_add(l378, 1i32);
            continue 'blk_47;
            break 'blk_47;
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l374, host)?;
    l547 = s_i64_0;
    l548 = l547;
    l549 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l548, l549, host)?;
    'blk_83: {
        if s_i32_0 != 0 {
            l550 = l374;
            l551 = 0i64;
            l552 = 1114112i64;
            l553 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l554 = s_i32_0;
            ops::i64_store(vm, 0, l554, 0u32, l552)?;
            ops::i64_store(vm, 0, l554, 8u32, l553)?;
            l555 = l554;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l550, l551, l555, host)?;
            l556 = s_i32_0;
            vm.deduct_1(host)?;
            l557 = 1116039i64;
            l558 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l559 = s_i32_0;
            ops::i64_store(vm, 0, l559, 0u32, l557)?;
            ops::i64_store(vm, 0, l559, 8u32, l558)?;
            l560 = l559;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l556, l560, host)?;
            'blk_84: {
                if s_i32_0 != 0 {
                    l561 = l374;
                    l562 = l547;
                    l563 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 46usize, l562, l563, host)?;
                    l564 = s_i64_0;
                    l565 = 1114112i64;
                    l566 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l567 = s_i32_0;
                    ops::i64_store(vm, 0, l567, 0u32, l565)?;
                    ops::i64_store(vm, 0, l567, 8u32, l566)?;
                    l568 = l567;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l561, l564, l568, host)?;
                    l569 = s_i32_0;
                    l570 = 1116040i64;
                    l571 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l572 = s_i32_0;
                    ops::i64_store(vm, 0, l572, 0u32, l570)?;
                    ops::i64_store(vm, 0, l572, 8u32, l571)?;
                    l573 = l572;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l569, l573, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_85: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l574 = l374;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l574, host)?;
        }
    }
    l575 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l575, host)?;
    'blk_86: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 87i32, host)?;
            l576 = s_i32_0;
            ops::i32_store(vm, 0, l576, 0u32, ops::i32_add(l576, 16i32))?;
            ops::i32_store(vm, 0, l576, 4u32, 71i32)?;
            ops::i32_store(vm, 0, l576, 8u32, 71i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l576, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l576, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l576, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l576, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l576, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l576, 48u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l576, 56u32, 8030604369593581911i64)?;
            ops::i64_store(vm, 0, l576, 64u32, 7152886227910357607i64)?;
            ops::i64_store(vm, 0, l576, 72u32, 4912915058108477728i64)?;
            ops::i32_store8(vm, 0, l576, 80u32, 99i32)?;
            ops::i32_store8(vm, 0, l576, 81u32, 32i32)?;
            ops::i32_store8(vm, 0, l576, 82u32, 49i32)?;
            ops::i32_store8(vm, 0, l576, 83u32, 57i32)?;
            ops::i32_store8(vm, 0, l576, 84u32, 50i32)?;
            ops::i32_store8(vm, 0, l576, 85u32, 56i32)?;
            ops::i32_store8(vm, 0, l576, 86u32, 41i32)?;
            l577 = l576;
            let __t12 = l577;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t12);
        } else {
        }
    }
    l578 = l1;
    l579 = l374;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l578, l579, host)?;
    l580 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l580, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_87: {
        if s_i32_0 != 0 {
            l581 = 1i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l582 = s_i32_0;
            ops::i32_store(vm, 0, l582, 0u32, ops::i32_add(l582, 16i32))?;
            ops::i32_store(vm, 0, l582, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l582, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l582, 12u32, 1i32)?;
            l583 = l582;
            s_i32_0 = ops::i32_load(vm, 0, l580, 8u32)?;
            l584 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l585 = s_i32_0;
            ops::i32_store(vm, 0, l585, 0u32, l581)?;
            ops::i32_store(vm, 0, l585, 4u32, l583)?;
            ops::i32_store(vm, 0, l585, 8u32, l584)?;
            l586 = l585;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l586));
        } else {
        }
    }
    l587 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l580, 8u32)?;
    l588 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l589 = s_i32_0;
    ops::i32_store(vm, 0, l589, 0u32, ops::i32_add(l589, 16i32))?;
    ops::i32_store(vm, 0, l589, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l589, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l589, 12u32, 1i32)?;
    l590 = l589;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l591 = s_i32_0;
    ops::i32_store(vm, 0, l591, 0u32, l587)?;
    ops::i32_store(vm, 0, l591, 4u32, l588)?;
    ops::i32_store(vm, 0, l591, 8u32, l590)?;
    l592 = l591;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l592));
    }

    #[inline(never)]
    pub fn f_2e5aa08de2e1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2e5aa08de2e1_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_fb0eff161a9b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 17u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = l0;
            l3 = 1i32;
            l4 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l2)?;
            ops::i32_store8(vm, 0, l7, 4u32, l3)?;
            ops::i32_store(vm, 0, l7, 8u32, l4)?;
            ops::i32_store(vm, 0, l7, 12u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    l9 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    l13 = s_i32_0;
    l14 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l13, l14, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l15 = l12;
            l16 = 2i32;
            l17 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l15)?;
            ops::i32_store8(vm, 0, l19, 4u32, l16)?;
            ops::i32_store(vm, 0, l19, 8u32, l17)?;
            ops::i32_store(vm, 0, l19, 12u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    l21 = s_i32_0;
    l22 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l21, l22, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l23 = l1;
            l24 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l25 = s_i32_0;
            vm.memory_copy(0, 0, l25, l23, 28i32, host)?;
            ops::i32_store8(vm, 0, l25, 17u32, l24)?;
            l26 = l25;
            l27 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l28 = s_i32_0;
            vm.memory_copy(0, 0, l28, l26, 28i32, host)?;
            ops::i32_store8(vm, 0, l28, 18u32, l27)?;
            l29 = l28;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 5u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l31 = s_i32_0;
            vm.memory_copy(0, 0, l31, l29, 28i32, host)?;
            ops::i32_store8(vm, 0, l31, 19u32, l30)?;
            l32 = l31;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l34 = s_i32_0;
            vm.memory_copy(0, 0, l34, l32, 28i32, host)?;
            ops::i32_store(vm, 0, l34, 20u32, l33)?;
            l35 = l34;
            s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l37 = s_i32_0;
            vm.memory_copy(0, 0, l37, l35, 28i32, host)?;
            ops::i32_store(vm, 0, l37, 24u32, l36)?;
            l38 = l37;
            l39 = l12;
            l40 = 1i32;
            l41 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, l39)?;
            ops::i32_store8(vm, 0, l44, 4u32, l40)?;
            ops::i32_store(vm, 0, l44, 8u32, l41)?;
            ops::i32_store(vm, 0, l44, 12u32, l43)?;
            l45 = l44;
            return Ok(l45);
        } else {
        }
    }
    l46 = l12;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l47 = s_i32_0;
    l48 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l46, l47, l48, host)?;
    l49 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
    l50 = s_i32_0;
    l51 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l50, l51, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l52 = l12;
            l53 = 2i32;
            l54 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l52)?;
            ops::i32_store8(vm, 0, l56, 4u32, l53)?;
            ops::i32_store(vm, 0, l56, 8u32, l54)?;
            ops::i32_store(vm, 0, l56, 12u32, l55)?;
            l57 = l56;
            return Ok(l57);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
    l58 = s_i32_0;
    l59 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l58, l59, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l60 = l1;
            l61 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l62 = s_i32_0;
            vm.memory_copy(0, 0, l62, l60, 28i32, host)?;
            ops::i32_store8(vm, 0, l62, 17u32, l61)?;
            l63 = l62;
            l64 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l65 = s_i32_0;
            vm.memory_copy(0, 0, l65, l63, 28i32, host)?;
            ops::i32_store8(vm, 0, l65, 18u32, l64)?;
            l66 = l65;
            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
            l67 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l68 = s_i32_0;
            vm.memory_copy(0, 0, l68, l66, 28i32, host)?;
            ops::i32_store(vm, 0, l68, 20u32, l67)?;
            l69 = l68;
            l70 = l12;
            l71 = 1i32;
            l72 = l69;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            l74 = l73;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, l70)?;
            ops::i32_store8(vm, 0, l75, 4u32, l71)?;
            ops::i32_store(vm, 0, l75, 8u32, l72)?;
            ops::i32_store(vm, 0, l75, 12u32, l74)?;
            l76 = l75;
            return Ok(l76);
        } else {
        }
    }
    l77 = l12;
    l78 = 0i32;
    l79 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
    l81 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, l77)?;
    ops::i32_store8(vm, 0, l82, 4u32, l78)?;
    ops::i32_store(vm, 0, l82, 8u32, l79)?;
    ops::i32_store(vm, 0, l82, 12u32, l81)?;
    l83 = l82;
    return Ok(l83);
    }

    #[inline(never)]
    pub fn f_e208ae20a6ad(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l2, ops::i32_mul(l4, 4i32)), 0u32)?;
            l5 = s_i32_0;
            'blk_3: {
                l6 = l5;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
                l7 = s_i32_0;
                l8 = l7;
                s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                l9 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, l9, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l10 = l7;
                        s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                        l11 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l11, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l12 = 1i32;
                        return Ok(l12);
                    } else {
                    }
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l13 = 0i32;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_62ae803dfa47(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l3;
    l5 = l2;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l3;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l7)?;
            ops::i32_store8(vm, 0, l12, 4u32, l8)?;
            ops::i32_store(vm, 0, l12, 8u32, l10)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
    l16 = s_i32_0;
    l17 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l20, l19) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
            l21 = s_i32_0;
            'blk_4: {
                l22 = l21;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l22, host)?;
                l23 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                l24 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                l26 = s_i32_0;
                l27 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l27, l26) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l25, ops::i32_mul(l27, 4i32)), 0u32)?;
                        l28 = s_i32_0;
                        'blk_7: {
                            l29 = l28;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l29, host)?;
                            l30 = s_i32_0;
                            l31 = l3;
                            l32 = 1114414i64;
                            l33 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l34 = s_i32_0;
                            ops::i64_store(vm, 0, l34, 0u32, l32)?;
                            ops::i64_store(vm, 0, l34, 8u32, l33)?;
                            l35 = l34;
                            l36 = l23;
                            l37 = l30;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                            ops::i32_store(vm, 0, l38, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l38, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l38, 16u32, l35)?;
                            ops::i32_store(vm, 0, l38, 20u32, l36)?;
                            ops::i32_store(vm, 0, l38, 24u32, l37)?;
                            l39 = l38;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l31, l39, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l41 = l3;
                                    l42 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l43 = s_i32_0;
                                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                                    l44 = l43;
                                    s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                                    l45 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, l41)?;
                                    ops::i32_store8(vm, 0, l46, 4u32, l42)?;
                                    ops::i32_store(vm, 0, l46, 8u32, l44)?;
                                    ops::i32_store(vm, 0, l46, 12u32, l45)?;
                                    l47 = l46;
                                    return Ok(l47);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                            l48 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
                            l50 = s_i32_0;
                            l51 = 0i32;
                            'blk_9: {
                                'blk_10: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l51, l50) != 0 {
                                        break 'blk_9;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l49, ops::i32_mul(l51, 4i32)), 0u32)?;
                                    l52 = s_i32_0;
                                    'blk_11: {
                                        l53 = l14;
                                        l54 = l52;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l53, l54, host)?;
                                        'blk_12: {
                                            if s_i32_0 != 0 {
                                                break 'blk_11;
                                            } else {
                                            }
                                        }
                                        l55 = l14;
                                        l56 = l52;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l55, l56, host)?;
                                        l14 = s_i32_0;
                                        l57 = l3;
                                        l58 = 1i32;
                                        l59 = 1114722i64;
                                        l60 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l61 = s_i32_0;
                                        ops::i64_store(vm, 0, l61, 0u32, l59)?;
                                        ops::i64_store(vm, 0, l61, 8u32, l60)?;
                                        l62 = l61;
                                        l63 = 0i32;
                                        s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                        l64 = s_i32_0;
                                        l65 = 1i32;
                                        l66 = l52;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l66, host)?;
                                        l67 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l57, l58, l62, l63, l64, l65, l67, host)?;
                                        l68 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
                                        l3 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                        'blk_13: {
                                            if s_i32_0 != 0 {
                                                l69 = l3;
                                                l70 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l71 = s_i32_0;
                                                ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                                ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                                l72 = l71;
                                                s_i32_0 = ops::i32_load(vm, 0, l68, 12u32)?;
                                                l73 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l74 = s_i32_0;
                                                ops::i32_store(vm, 0, l74, 0u32, l69)?;
                                                ops::i32_store8(vm, 0, l74, 4u32, l70)?;
                                                ops::i32_store(vm, 0, l74, 8u32, l72)?;
                                                ops::i32_store(vm, 0, l74, 12u32, l73)?;
                                                l75 = l74;
                                                return Ok(l75);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
                                        l76 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l76, 0u32)?;
                                        l77 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
                                        l78 = s_i32_0;
                                        l79 = 0i32;
                                        'blk_14: {
                                            'blk_15: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l79, l78) != 0 {
                                                    break 'blk_14;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l77, ops::i32_mul(l79, 4i32)), 0u32)?;
                                                l80 = s_i32_0;
                                                'blk_16: {
                                                    s_i32_0 = ops::i32_load(vm, 0, l80, 8u32)?;
                                                    l81 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l81, host)?;
                                                    l82 = s_i32_0;
                                                    l83 = l82;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l83, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    l84 = l3;
                                                    l85 = l82;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l84, l85, host)?;
                                                    l86 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                                                    l3 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
                                                    l87 = s_i32_0;
                                                    l88 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l87, l88, host)?;
                                                    'blk_18: {
                                                        if s_i32_0 != 0 {
                                                            l89 = l3;
                                                            l90 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l91 = s_i32_0;
                                                            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                                            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                                            l92 = l91;
                                                            s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                                                            l93 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l94 = s_i32_0;
                                                            ops::i32_store(vm, 0, l94, 0u32, l89)?;
                                                            ops::i32_store8(vm, 0, l94, 4u32, l90)?;
                                                            ops::i32_store(vm, 0, l94, 8u32, l92)?;
                                                            ops::i32_store(vm, 0, l94, 12u32, l93)?;
                                                            l95 = l94;
                                                            return Ok(l95);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
                                                    l96 = s_i32_0;
                                                    l97 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l96, l97, host)?;
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                                                    l98 = s_i32_0;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 16usize, l98, host)?;
                                                    l99 = s_i64_0;
                                                    l100 = 3i64;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l99, l100, host)?;
                                                    'blk_20: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    l101 = l98;
                                                    l102 = 0i64;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l103 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l101, l102, l103, host)?;
                                                    l104 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l104, host)?;
                                                    l105 = s_i32_0;
                                                    l106 = 584i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l105, l106, host)?;
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l107 = l98;
                                                            l108 = 2i64;
                                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                            l109 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l107, l108, l109, host)?;
                                                            l110 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l110, host)?;
                                                            l111 = s_i32_0;
                                                            l112 = 595i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l111, l112, host)?;
                                                        }
                                                    }
                                                    'blk_22: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    l113 = l98;
                                                    l114 = 1i64;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l115 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l113, l114, l115, host)?;
                                                    l116 = s_i32_0;
                                                    l117 = l116;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l117, host)?;
                                                    l118 = s_i32_0;
                                                    l119 = l15;
                                                    l120 = l118;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l119, l120, host)?;
                                                    'blk_23: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    l121 = l15;
                                                    l122 = l118;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l121, l122, host)?;
                                                    l15 = s_i32_0;
                                                    l123 = l3;
                                                    l124 = l118;
                                                    l125 = 1114392i64;
                                                    l126 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l127 = s_i32_0;
                                                    ops::i64_store(vm, 0, l127, 0u32, l125)?;
                                                    ops::i64_store(vm, 0, l127, 8u32, l126)?;
                                                    l128 = l127;
                                                    l129 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 21usize, l123, l124, l128, l129, host)?;
                                                    l130 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l130, 0u32)?;
                                                    l3 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l130, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                    'blk_24: {
                                                        if s_i32_0 != 0 {
                                                            l131 = l3;
                                                            l132 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l133 = s_i32_0;
                                                            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                                                            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                                                            l134 = l133;
                                                            s_i32_0 = ops::i32_load(vm, 0, l130, 8u32)?;
                                                            l135 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l136 = s_i32_0;
                                                            ops::i32_store(vm, 0, l136, 0u32, l131)?;
                                                            ops::i32_store8(vm, 0, l136, 4u32, l132)?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store(vm, 0, l136, 8u32, l134)?;
                                                            ops::i32_store(vm, 0, l136, 12u32, l135)?;
                                                            l137 = l136;
                                                            return Ok(l137);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l130, 5u32)?;
                                                    l138 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l138, host)?;
                                                    'blk_25: {
                                                        if s_i32_0 != 0 {
                                                            l139 = l3;
                                                            l140 = l116;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l139, l140, host)?;
                                                            l141 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l141, 0u32)?;
                                                            l3 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l141, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                            'blk_26: {
                                                                if s_i32_0 != 0 {
                                                                    l142 = l3;
                                                                    l143 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l144 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
                                                                    vm.deduct_1(host)?;
                                                                    ops::i32_store(vm, 0, l144, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l144, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
                                                                    l145 = l144;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l141, 8u32)?;
                                                                    l146 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l147 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l147, 0u32, l142)?;
                                                                    ops::i32_store8(vm, 0, l147, 4u32, l143)?;
                                                                    ops::i32_store(vm, 0, l147, 8u32, l145)?;
                                                                    ops::i32_store(vm, 0, l147, 12u32, l146)?;
                                                                    l148 = l147;
                                                                    return Ok(l148);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l141, 5u32)?;
                                                            l138 = s_i32_0;
                                                        } else {
                                                        }
                                                    }
                                                    'blk_27: {
                                                        if l138 != 0 {
                                                            l149 = l16;
                                                            l150 = l116;
                                                            l151 = l118;
                                                            l152 = l23;
                                                            vm.deduct_1(host)?;
                                                            l153 = l30;
                                                            l154 = 0i32;
                                                            l155 = 0i32;
                                                            l156 = 0i32;
                                                            l157 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l158 = s_i32_0;
                                                            ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                                                            ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                                                            l159 = l158;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l160 = s_i32_0;
                                                            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                                                            ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                                                            l161 = l160;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                                                            l162 = s_i32_0;
                                                            ops::i32_store(vm, 0, l162, 0u32, l150)?;
                                                            ops::i32_store(vm, 0, l162, 4u32, l151)?;
                                                            ops::i32_store(vm, 0, l162, 8u32, l152)?;
                                                            ops::i32_store(vm, 0, l162, 12u32, l153)?;
                                                            ops::i32_store8(vm, 0, l162, 16u32, l154)?;
                                                            ops::i32_store8(vm, 0, l162, 17u32, l155)?;
                                                            ops::i32_store8(vm, 0, l162, 18u32, l156)?;
                                                            ops::i32_store8(vm, 0, l162, 19u32, l157)?;
                                                            ops::i32_store(vm, 0, l162, 20u32, l159)?;
                                                            ops::i32_store(vm, 0, l162, 24u32, l161)?;
                                                            l163 = l162;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l149, l163, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l79 = ops::i32_add(l79, 1i32);
                                                continue 'blk_15;
                                                break 'blk_15;
                                            }
                                        }
                                    }
                                    l51 = ops::i32_add(l51, 1i32);
                                    continue 'blk_10;
                                    break 'blk_10;
                                }
                            }
                        }
                        l27 = ops::i32_add(l27, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l16, host)?;
    l164 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 16usize, l164, host)?;
    l165 = s_i64_0;
    l166 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 25usize, l165, l166, host)?;
    'blk_28: {
        if s_i32_0 != 0 {
            l167 = l3;
            l168 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l169 = s_i32_0;
            ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
            ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
            l170 = l169;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l171 = s_i32_0;
            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
            ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
            l172 = l171;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l173 = s_i32_0;
            ops::i32_store(vm, 0, l173, 0u32, l167)?;
            ops::i32_store8(vm, 0, l173, 4u32, l168)?;
            ops::i32_store(vm, 0, l173, 8u32, l170)?;
            ops::i32_store(vm, 0, l173, 12u32, l172)?;
            l174 = l173;
            return Ok(l174);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 16usize, l164, host)?;
    l175 = s_i64_0;
    l176 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 26usize, l175, l176, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 16usize, l164, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
            l177 = s_i32_0;
            l178 = l164;
            s_i32_0 = ops::i32_load(vm, 0, l178, 0u32)?;
            l179 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l178, 4u32)?;
            l180 = s_i32_0;
            l181 = 0i32;
            'blk_30: {
                'blk_31: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l181, l180) != 0 {
                        break 'blk_30;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l179, ops::i32_mul(l181, 4i32)), 0u32)?;
                    l182 = s_i32_0;
                    'blk_32: {
                        l183 = l3;
                        s_i32_0 = ops::i32_load(vm, 0, l182, 0u32)?;
                        l184 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l183, l184, host)?;
                        l185 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l185, 0u32)?;
                        l3 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l185, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        'blk_33: {
                            if s_i32_0 != 0 {
                                l186 = l3;
                                l187 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l188 = s_i32_0;
                                ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                                ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                                l189 = l188;
                                s_i32_0 = ops::i32_load(vm, 0, l185, 8u32)?;
                                l190 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l191 = s_i32_0;
                                ops::i32_store(vm, 0, l191, 0u32, l186)?;
                                ops::i32_store8(vm, 0, l191, 4u32, l187)?;
                                ops::i32_store(vm, 0, l191, 8u32, l189)?;
                                ops::i32_store(vm, 0, l191, 12u32, l190)?;
                                l192 = l191;
                                return Ok(l192);
                            } else {
                            }
                        }
                        l193 = l177;
                        l194 = l182;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l185, 5u32)?;
                        l195 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                        l196 = s_i32_0;
                        vm.memory_copy(0, 0, l196, l194, 28i32, host)?;
                        ops::i32_store8(vm, 0, l196, 16u32, l195)?;
                        l197 = l196;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l193, l197, host)?;
                    }
                    l181 = ops::i32_add(l181, 1i32);
                    continue 'blk_31;
                    break 'blk_31;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l177, host)?;
            l198 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, l198, host)?;
            l164 = s_i32_0;
        } else {
        }
    }
    l199 = l164;
    s_i32_0 = ops::i32_load(vm, 0, l199, 0u32)?;
    l200 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l199, 4u32)?;
    l201 = s_i32_0;
    l202 = 0i32;
    'blk_34: {
        'blk_35: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l202, l201) != 0 {
                break 'blk_34;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l200, ops::i32_mul(l202, 4i32)), 0u32)?;
            l203 = s_i32_0;
            'blk_36: {
                l204 = l3;
                l205 = l203;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l204, l205, host)?;
                l206 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l206, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l206, 4u32)?;
                l207 = s_i32_0;
                l208 = 2i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l207, l208, host)?;
                'blk_37: {
                    if s_i32_0 != 0 {
                        l209 = l3;
                        l210 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l211 = s_i32_0;
                        ops::i32_store(vm, 0, l211, 0u32, ops::i32_add(l211, 16i32))?;
                        ops::i32_store(vm, 0, l211, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l211, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l211, 12u32, 1i32)?;
                        l212 = l211;
                        s_i32_0 = ops::i32_load(vm, 0, l206, 12u32)?;
                        l213 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l214 = s_i32_0;
                        ops::i32_store(vm, 0, l214, 0u32, l209)?;
                        ops::i32_store8(vm, 0, l214, 4u32, l210)?;
                        ops::i32_store(vm, 0, l214, 8u32, l212)?;
                        ops::i32_store(vm, 0, l214, 12u32, l213)?;
                        l215 = l214;
                        return Ok(l215);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l206, 4u32)?;
                l216 = s_i32_0;
                l217 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l216, l217, host)?;
                'blk_38: {
                    if s_i32_0 != 0 {
                        l218 = l3;
                        l219 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l206, 8u32)?;
                        l220 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                        l221 = s_i32_0;
                        ops::i32_store(vm, 0, l221, 0u32, ops::i32_add(l221, 16i32))?;
                        ops::i32_store(vm, 0, l221, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l221, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l221, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l221, 16u32, l220)?;
                        l222 = l221;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l223 = s_i32_0;
                        ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
                        ops::i32_store(vm, 0, l223, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l223, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
                        l224 = l223;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l225 = s_i32_0;
                        ops::i32_store(vm, 0, l225, 0u32, l218)?;
                        ops::i32_store8(vm, 0, l225, 4u32, l219)?;
                        ops::i32_store(vm, 0, l225, 8u32, l222)?;
                        ops::i32_store(vm, 0, l225, 12u32, l224)?;
                        l226 = l225;
                        return Ok(l226);
                    } else {
                    }
                }
            }
            l202 = ops::i32_add(l202, 1i32);
            continue 'blk_35;
            break 'blk_35;
        }
    }
    l227 = l3;
    l228 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l229 = s_i32_0;
    ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
    ops::i32_store(vm, 0, l229, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l229, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
    l230 = l229;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l231 = s_i32_0;
    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
    l232 = l231;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l233 = s_i32_0;
    ops::i32_store(vm, 0, l233, 0u32, l227)?;
    ops::i32_store8(vm, 0, l233, 4u32, l228)?;
    ops::i32_store(vm, 0, l233, 8u32, l230)?;
    ops::i32_store(vm, 0, l233, 12u32, l232)?;
    l234 = l233;
    return Ok(l234);
    }

    #[inline(never)]
    pub fn f_59becd7aa267(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 16i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            return Ok(l4);
        } else {
        }
    }
    l5 = l0;
    l6 = 0i64;
    l7 = 8i64;
    l8 = l6;
    l9 = l7;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = l7;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l5, host)?;
            l11 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l10, l11, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l12 = 1i32;
            l13 = l5;
            l14 = l6;
            l15 = l7;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l13, l14, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l12)?;
            ops::i32_store(vm, 0, l17, 4u32, l16)?;
            s_i32_0 = l17;
        } else {
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l18)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            s_i32_0 = l21;
        }
    }
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
            l23 = s_i32_0;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, -5798225140317777676i64)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l24, l26, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l27 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l27, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l28 = 0i32;
            return Ok(l28);
        } else {
        }
    }
    l29 = l0;
    l30 = l1;
    l31 = 8i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l30, l31, host)?;
    l32 = s_i64_0;
    l33 = l1;
    l34 = l32;
    l35 = l33;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l34, l35, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l36 = l33;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l29, host)?;
            l37 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l36, l37, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l38 = 1i32;
            l39 = l29;
            l40 = l32;
            l41 = l33;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l39, l40, l41, host)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l43 = s_i32_0;
            ops::i32_store8(vm, 0, l43, 0u32, l38)?;
            ops::i32_store(vm, 0, l43, 4u32, l42)?;
            s_i32_0 = l43;
        } else {
            l44 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l44)?;
            ops::i32_store(vm, 0, l47, 4u32, l46)?;
            s_i32_0 = l47;
        }
    }
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
            l49 = s_i32_0;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l51, 16u32, -8602278857622908684i64)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l50, l52, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l53 = s_i32_0;
    return Ok(l53);
    }

    #[inline(never)]
    pub fn f_7018130b957d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 6i64, host)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = 1116051i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l7, host)?;
    l8 = l2;
    l9 = 1114729i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l8, l12, host)?;
    l13 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
    l14 = s_i32_0;
    l15 = l14;
    l16 = 1114315i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l19, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l20 = l14;
            l21 = 1114367i64;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, l24, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l25 = l14;
                    l26 = 1114728i64;
                    l27 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l25, l29, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l30 = l2;
            l31 = 1114367i64;
            l32 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l30, l34, host)?;
        } else {
        }
    }
    l35 = l2;
    l36 = l14;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l35, l36, host)?;
    l37 = l2;
    l38 = 1114712i64;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    l41 = l40;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l37, l41, host)?;
    l42 = l2;
    l43 = 1114730i64;
    l44 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i64_store(vm, 0, l45, 0u32, l43)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    l46 = l45;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l42, l46, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l47, host)?;
    l48 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l48, host)?;
    l49 = s_i32_0;
    l50 = l49;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l51 = s_i32_0;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l51, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l51, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l51, 18u32, 132i32)?;
    ops::i32_store8(vm, 0, l51, 19u32, 188i32)?;
    l52 = l51;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l50, l52, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l53 = l0;
            l54 = 0i32;
            l55 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l58 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            l59 = l58;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l53)?;
            ops::i32_store8(vm, 0, l60, 4u32, l54)?;
            ops::i32_store8(vm, 0, l60, 5u32, l55)?;
            ops::i32_store(vm, 0, l60, 8u32, l57)?;
            ops::i32_store(vm, 0, l60, 12u32, l59)?;
            l61 = l60;
            return Ok(l61);
        } else {
        }
    }
    l62 = l49;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l63, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l63, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l63, 18u32, 136i32)?;
    ops::i32_store8(vm, 0, l63, 19u32, 134i32)?;
    vm.deduct_1(host)?;
    l64 = l63;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l62, l64, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l65 = l0;
            l66 = 2i32;
            l67 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            l69 = l68;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l70, 16u32, 7954874407375302472i64)?;
            ops::i64_store(vm, 0, l70, 24u32, 3539938451365586281i64)?;
            ops::i64_store(vm, 0, l70, 32u32, 7306087014279492409i64)?;
            ops::i32_store8(vm, 0, l70, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l70, 41u32, 113i32)?;
            ops::i32_store8(vm, 0, l70, 42u32, 117i32)?;
            ops::i32_store8(vm, 0, l70, 43u32, 101i32)?;
            ops::i32_store8(vm, 0, l70, 44u32, 114i32)?;
            ops::i32_store8(vm, 0, l70, 45u32, 121i32)?;
            l71 = l70;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l71, host)?;
            l72 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, l65)?;
            ops::i32_store8(vm, 0, l73, 4u32, l66)?;
            ops::i32_store8(vm, 0, l73, 5u32, l67)?;
            ops::i32_store(vm, 0, l73, 8u32, l69)?;
            ops::i32_store(vm, 0, l73, 12u32, l72)?;
            l74 = l73;
            return Ok(l74);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l49, host)?;
    l75 = s_i64_0;
    l76 = 4i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l75, l76, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l77 = l49;
            l78 = 0i64;
            l79 = 4i64;
            l80 = l78;
            l81 = l79;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l80, l81, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l82 = l79;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l77, host)?;
                    l83 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l82, l83, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l84 = 1i32;
                    l85 = l77;
                    l86 = l78;
                    l87 = l79;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, l85, l86, l87, host)?;
                    l88 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store8(vm, 0, l89, 0u32, l84)?;
                    ops::i32_store(vm, 0, l89, 4u32, l88)?;
                    s_i32_0 = l89;
                } else {
                    l90 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    l92 = l91;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store8(vm, 0, l93, 0u32, l90)?;
                    ops::i32_store(vm, 0, l93, 4u32, l92)?;
                    s_i32_0 = l93;
                }
            }
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
                    l95 = s_i32_0;
                    l96 = l95;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                    ops::i32_store(vm, 0, l97, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l97, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l97, 16u32, 244i32)?;
                    ops::i32_store8(vm, 0, l97, 17u32, 144i32)?;
                    ops::i32_store8(vm, 0, l97, 18u32, 136i32)?;
                    ops::i32_store8(vm, 0, l97, 19u32, 168i32)?;
                    l98 = l97;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l96, l98, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l99 = s_i32_0;
            'blk_10: {
                if l99 != 0 {
                    l100 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l100, host)?;
                    l101 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l101, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l102 = l0;
                            l103 = 2i32;
                            l104 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l105 = s_i32_0;
                            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                            ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                            l106 = l105;
                            s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
                            l107 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, l102)?;
                            ops::i32_store8(vm, 0, l108, 4u32, l103)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l108, 5u32, l104)?;
                            ops::i32_store(vm, 0, l108, 8u32, l106)?;
                            ops::i32_store(vm, 0, l108, 12u32, l107)?;
                            l109 = l108;
                            return Ok(l109);
                        } else {
                        }
                    }
                    l110 = l0;
                    l111 = 2i32;
                    l112 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l113 = s_i32_0;
                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                    l114 = l113;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                    ops::i32_store(vm, 0, l115, 4u32, 37i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l115, 8u32, 37i32)?;
                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l115, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l115, 24u32, 3691035384780955748i64)?;
                    ops::i64_store(vm, 0, l115, 32u32, 7286935679126085689i64)?;
                    ops::i64_store(vm, 0, l115, 40u32, 8315177770693915250i64)?;
                    ops::i32_store8(vm, 0, l115, 48u32, 112i32)?;
                    ops::i32_store8(vm, 0, l115, 49u32, 111i32)?;
                    ops::i32_store8(vm, 0, l115, 50u32, 110i32)?;
                    ops::i32_store8(vm, 0, l115, 51u32, 115i32)?;
                    ops::i32_store8(vm, 0, l115, 52u32, 101i32)?;
                    l116 = l115;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l116, host)?;
                    l117 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store(vm, 0, l118, 0u32, l110)?;
                    ops::i32_store8(vm, 0, l118, 4u32, l111)?;
                    ops::i32_store8(vm, 0, l118, 5u32, l112)?;
                    ops::i32_store(vm, 0, l118, 8u32, l114)?;
                    ops::i32_store(vm, 0, l118, 12u32, l117)?;
                    l119 = l118;
                    return Ok(l119);
                } else {
                }
            }
        } else {
        }
    }
    l120 = l49;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l120, host)?;
    l121 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l121, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_0, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l122 = l0;
            l123 = 2i32;
            l124 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l125 = s_i32_0;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            l126 = l125;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 36i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l127, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l127, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l127, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l127, 32u32, 8223684401619148857i64)?;
            ops::i64_store(vm, 0, l127, 40u32, 8102931695413780837i64)?;
            ops::i32_store8(vm, 0, l127, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l127, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l127, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l127, 51u32, 101i32)?;
            l128 = l127;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l128, host)?;
            l129 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store(vm, 0, l130, 0u32, l122)?;
            ops::i32_store8(vm, 0, l130, 4u32, l123)?;
            ops::i32_store8(vm, 0, l130, 5u32, l124)?;
            ops::i32_store(vm, 0, l130, 8u32, l126)?;
            ops::i32_store(vm, 0, l130, 12u32, l129)?;
            l131 = l130;
            return Ok(l131);
        } else {
        }
    }
    l132 = l0;
    l133 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l121, 1u32)?;
    l134 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
    l135 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l136 = s_i32_0;
    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
    l137 = l136;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l138 = s_i32_0;
    ops::i32_store(vm, 0, l138, 0u32, l132)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l138, 4u32, l133)?;
    ops::i32_store8(vm, 0, l138, 5u32, l134)?;
    ops::i32_store(vm, 0, l138, 8u32, l135)?;
    ops::i32_store(vm, 0, l138, 12u32, l137)?;
    l139 = l138;
    return Ok(l139);
    }

    #[inline(never)]
    pub fn f_6fdfe6a8ac3e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    l1 = s_i32_0;
    l2 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 4u32, l4)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 5u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            l8 = s_i32_0;
            l9 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l8)?;
            ops::i32_store8(vm, 0, l11, 4u32, l9)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            l15 = s_i32_0;
            l16 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l17, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l17, 24u32, 4708267632547209316i64)?;
            ops::i64_store(vm, 0, l17, 32u32, 2325639042904902995i64)?;
            ops::i32_store8(vm, 0, l17, 40u32, 112i32)?;
            ops::i32_store8(vm, 0, l17, 41u32, 97i32)?;
            ops::i32_store8(vm, 0, l17, 42u32, 121i32)?;
            ops::i32_store8(vm, 0, l17, 43u32, 108i32)?;
            ops::i32_store8(vm, 0, l17, 44u32, 111i32)?;
            ops::i32_store8(vm, 0, l17, 45u32, 97i32)?;
            ops::i32_store8(vm, 0, l17, 46u32, 100i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l18, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l15)?;
            ops::i32_store8(vm, 0, l20, 4u32, l16)?;
            ops::i32_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l22 = s_i32_0;
    l23 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, l22)?;
    ops::i32_store8(vm, 0, l25, 4u32, l23)?;
    ops::i32_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    return Ok(l26);
    }

    #[inline(never)]
    pub fn f_8e7fd681cc06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l5, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l5, 18u32, 136i32)?;
    ops::i32_store8(vm, 0, l5, 19u32, 134i32)?;
    l6 = l5;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 2319411228337791812i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 8097862596032687976i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 2340029477534917217i64)?;
            ops::i32_store8(vm, 0, l9, 40u32, 100i32)?;
            ops::i32_store8(vm, 0, l9, 41u32, 101i32)?;
            ops::i32_store8(vm, 0, l9, 42u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 43u32, 105i32)?;
            ops::i32_store8(vm, 0, l9, 44u32, 101i32)?;
            ops::i32_store8(vm, 0, l9, 45u32, 100i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l7)?;
            ops::i32_store8(vm, 0, l12, 4u32, l8)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l3, host)?;
    l14 = s_i64_0;
    l15 = 4i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l14, l15, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l16 = l3;
            l17 = 0i64;
            l18 = 4i64;
            l19 = l17;
            l20 = l18;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l19, l20, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l21 = l18;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l16, host)?;
                    l22 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l21, l22, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l23 = 1i32;
                    l24 = l16;
                    l25 = l17;
                    l26 = l18;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l24, l25, l26, host)?;
                    l27 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l23)?;
                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                    s_i32_0 = l28;
                } else {
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
                    ops::i32_store(vm, 0, l32, 4u32, l31)?;
                    s_i32_0 = l32;
                }
            }
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                    l34 = s_i32_0;
                    l35 = l34;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l36, 16u32, 244i32)?;
                    ops::i32_store8(vm, 0, l36, 17u32, 144i32)?;
                    ops::i32_store8(vm, 0, l36, 18u32, 136i32)?;
                    ops::i32_store8(vm, 0, l36, 19u32, 168i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l35, l37, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l38 = s_i32_0;
            'blk_6: {
                if l38 != 0 {
                    l39 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l39, host)?;
                    l40 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l41 = l0;
                            l42 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store(vm, 0, l44, 0u32, l41)?;
                            ops::i32_store8(vm, 0, l44, 4u32, l42)?;
                            ops::i32_store(vm, 0, l44, 8u32, l43)?;
                            l45 = l44;
                            return Ok(l45);
                        } else {
                        }
                    }
                    l46 = l0;
                    l47 = 0i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l48, 16u32, 2319411228337791812i64)?;
                    ops::i64_store(vm, 0, l48, 24u32, 7309940821043868261i64)?;
                    ops::i64_store(vm, 0, l48, 32u32, 7863396495837327475i64)?;
                    ops::i64_store(vm, 0, l48, 40u32, 7234308714703252577i64)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l49, host)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l46)?;
                    ops::i32_store8(vm, 0, l51, 4u32, l47)?;
                    ops::i32_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    return Ok(l52);
                } else {
                }
            }
        } else {
        }
    }
    l53 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l53, host)?;
    l54 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l54, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l55 = l0;
            l56 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l57, 16u32, 7308623593077498189i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l57, 24u32, 3763092978818883684i64)?;
            ops::i64_store(vm, 0, l57, 32u32, 8391737126163521584i64)?;
            ops::i64_store(vm, 0, l57, 40u32, 8317708090562933280i64)?;
            ops::i32_store8(vm, 0, l57, 48u32, 101i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l58, host)?;
            l59 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l55)?;
            ops::i32_store8(vm, 0, l60, 4u32, l56)?;
            ops::i32_store(vm, 0, l60, 8u32, l59)?;
            l61 = l60;
            return Ok(l61);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
    l62 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l62, host)?;
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l64 = l0;
            l65 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 37i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l66, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l66, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l66, 24u32, 3763092978818883684i64)?;
            ops::i64_store(vm, 0, l66, 32u32, 8391737126163521584i64)?;
            ops::i64_store(vm, 0, l66, 40u32, 7021147305506194464i64)?;
            ops::i32_store8(vm, 0, l66, 48u32, 121i32)?;
            ops::i32_store8(vm, 0, l66, 49u32, 108i32)?;
            ops::i32_store8(vm, 0, l66, 50u32, 111i32)?;
            ops::i32_store8(vm, 0, l66, 51u32, 97i32)?;
            ops::i32_store8(vm, 0, l66, 52u32, 100i32)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l67, host)?;
            l68 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l64)?;
            ops::i32_store8(vm, 0, l69, 4u32, l65)?;
            ops::i32_store(vm, 0, l69, 8u32, l68)?;
            l70 = l69;
            return Ok(l70);
        } else {
        }
    }
    l71 = l0;
    l72 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
    l73 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l74 = s_i32_0;
    ops::i32_store(vm, 0, l74, 0u32, l71)?;
    ops::i32_store8(vm, 0, l74, 4u32, l72)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l74, 8u32, l73)?;
    l75 = l74;
    return Ok(l75);
    }

    #[inline(never)]
    pub fn f_6960cfdca8f4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = 1114376i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    l7 = l2;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
    l9 = s_i32_0;
    l11 = 4i64;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l1, host)?;
    l12 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l9, host)?;
    l13 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l12, l13, host)?;
    l14 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, l14, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
    l10 = s_i32_0;
    l15 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l16, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l16, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l16, 18u32, 158i32)?;
    ops::i32_store8(vm, 0, l16, 19u32, 148i32)?;
    l17 = l16;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l15, l17, host)?;
    l18 = l10;
    l19 = l1;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l18, l19, host)?;
    l20 = l10;
    l21 = l9;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l20, l21, host)?;
    l22 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l10, host)?;
    l23 = s_i32_0;
    let __t0 = l22;
    let __t1 = l23;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 9usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_6960cfdca8f4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_6960cfdca8f4_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4d70bf5b84f6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_ge_u(l0, 2512i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2546i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_3: {
                if ops::i32_ge_u(l0, 2580i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 2585i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 2616i32);
                }
            }
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_92fe54de52f3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_ge_u(l0, 647i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 1928i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l1 = 1i32;
            return Ok(l1);
        } else {
        }
    }
    'blk_3: {
        if ops::i32_eq(l0, 256i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_4: {
                if ops::i32_ge_u(l0, 260i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 263i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 268i32);
                }
            }
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(l2);
        } else {
        }
    }
    'blk_7: {
        if ops::i32_eq(l0, 275i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_8: {
                if ops::i32_eq(l0, 276i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_9: {
                        if ops::i32_eq(l0, 279i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l0, 280i32);
                        }
                    }
                }
            }
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            return Ok(l3);
        } else {
        }
    }
    'blk_11: {
        if ops::i32_eq(l0, 307i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_12: {
                if ops::i32_ge_u(l0, 310i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 312i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 316i32);
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            return Ok(l4);
        } else {
        }
    }
    'blk_15: {
        if ops::i32_ge_u(l0, 514i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 515i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_17: {
                if ops::i32_ge_u(l0, 540i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 541i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_19: {
                        if ops::i32_ge_u(l0, 559i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l0, 560i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    'blk_20: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            return Ok(l5);
        } else {
        }
    }
    'blk_21: {
        if ops::i32_eq(l0, 565i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_22: {
                if ops::i32_ge_u(l0, 584i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 585i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 610i32);
                }
            }
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            return Ok(l6);
        } else {
        }
    }
    'blk_25: {
        if ops::i32_eq(l0, 616i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l0, 638i32);
        }
    }
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_015f9073be43(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l0, 199i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l0, 203i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_ge_u(l0, 207i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l0, 212i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l1 = 1i32;
            return Ok(l1);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l0, 214i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_6: {
                if ops::i32_eq(l0, 215i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l0, 1424i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_8: {
                                if ops::i32_eq(l0, 1425i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l0, 1426i32);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_f31bc0eb602c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    l3 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l3, l2) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, 204i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    l4 = s_i64_0;
    l5 = l3;
    l6 = l4;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            'blk_6: {
                if ops::i64_lt_u(l6, l3) != 0 {
                    s_i32_0 = ops::i64_eq(l5, l3);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l5 = l6;
                } else {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 1i64, host)?;
                    l6 = s_i64_0;
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, l5, host)?;
    l7 = s_i64_0;
    l8 = 0i64;
    'blk_8: {
        if ops::i64_gt_u(l7, 0i64) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            'blk_9: {
                if ops::i32_eq(s_i32_0, 195i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l8, 1i64, host)?;
                    l8 = s_i64_0;
                } else {
                }
            }
            'blk_10: {
                if ops::i64_gt_u(l7, 1i64) != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 2i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 195i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l8, 1i64, host)?;
                    l8 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l7, 2i32, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_0, 3i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, l8, host)?;
    l9 = s_i64_0;
    'blk_12: {
        if ops::i64_eq(l5, l4) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, 21i64, l9, host)?;
            l10 = s_i64_0;
            l11 = 1i32;
        } else {
            l12 = 0i64;
            l13 = l4;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l13, l5)) != 0 {
                        break 'blk_13;
                    }
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l13, host)?;
                    s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l12, s_i64_1, host)?;
                    l12 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l13, 1i64, host)?;
                    l13 = s_i64_0;
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l12, l9, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, 37i64, s_i64_1, host)?;
            l10 = s_i64_0;
            l11 = 1i32;
        }
    }
    'blk_15: {
        if ops::i64_lt_u(l3, l2) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 1i64, host)?;
        } else {
            s_i64_0 = l2;
        }
    }
    l14 = s_i64_0;
    l15 = l14;
    'blk_16: {
        if ops::i32_eqz(l11) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l16 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    l18 = l17;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_7c50f761e7a0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l5, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                    l6 = s_i64_0;
                    'blk_4: {
                        if ops::i64_ge_u(l6, l1) != 0 {
                            l7 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l8 = s_i32_0;
                            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                            l9 = l8;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l10 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l11 = s_i32_0;
                            ops::i32_store8(vm, 0, l11, 0u32, l7)?;
                            ops::i32_store(vm, 0, l11, 4u32, l9)?;
                            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
                            l12 = l11;
                            return Ok(l12);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                    l13 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l13, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 2i64, host)?;
                    l3 = s_i64_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l5, 203i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l5, 204i32);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l14 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l15 = s_i32_0;
                            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                            l16 = l15;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l17 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l18 = s_i32_0;
                            ops::i32_store8(vm, 0, l18, 0u32, l14)?;
                            ops::i32_store(vm, 0, l18, 4u32, l16)?;
                            ops::i32_store8(vm, 0, l18, 8u32, l17)?;
                            l19 = l18;
                            return Ok(l19);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l4, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                            l3 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l20 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l21 = s_i32_0;
    l22 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l23 = s_i32_0;
    ops::i32_store8(vm, 0, l23, 0u32, l20)?;
    ops::i32_store(vm, 0, l23, 4u32, l21)?;
    ops::i32_store8(vm, 0, l23, 8u32, l22)?;
    l24 = l23;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_0165bc20e83f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l1 = s_i32_0;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 4i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
                l7 = s_i32_0;
                'blk_4: {
                    if ops::i32_eq(l7, 255i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_5: {
                            if ops::i32_eq(l7, 203i32) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = ops::i32_eq(l7, 204i32);
                            }
                        }
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 255i32, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, l6, host)?;
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_2a5a8902b3f5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l5 = s_i32_0;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l8)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_b9dddb3681d3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    l2 = 1114111i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                } else {
                    s_i32_0 = l7;
                }
            }
            l8 = s_i32_0;
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l10)?;
            l12 = l11;
            l13 = 0i64;
            l14 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l5)?;
            ops::i32_store(vm, 0, l17, 4u32, l8)?;
            ops::i32_store(vm, 0, l17, 8u32, l9)?;
            ops::i32_store(vm, 0, l17, 12u32, l12)?;
            ops::i32_store(vm, 0, l17, 16u32, l16)?;
            s_i32_0 = l17;
        } else {
            l18 = 2228223i64;
            l19 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l20, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l21 = 1114112i64;
                    l22 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_1;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l1, l23, host)?;
                    l24 = s_i32_0;
                    l25 = 0i64;
                    l26 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    l28 = l27;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                        } else {
                            s_i32_0 = l28;
                        }
                    }
                    l29 = s_i32_0;
                    l30 = 1i32;
                    l31 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l29, host)?;
                    l32 = s_i32_0;
                    l33 = 0i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                        } else {
                            s_i32_0 = l33;
                        }
                    }
                    l34 = s_i32_0;
                    l35 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l35)?;
                    l37 = l36;
                    l38 = 0i64;
                    l39 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l30)?;
                    ops::i32_store(vm, 0, l42, 4u32, l31)?;
                    ops::i32_store(vm, 0, l42, 8u32, l34)?;
                    ops::i32_store(vm, 0, l42, 12u32, l37)?;
                    ops::i32_store(vm, 0, l42, 16u32, l41)?;
                    s_i32_0 = l42;
                } else {
                    l43 = 3342335i64;
                    l44 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l45 = s_i32_1;
                    ops::i64_store(vm, 0, l45, 0u32, l43)?;
                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l45, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l46 = 2228224i64;
                            l47 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l48 = s_i32_1;
                            ops::i64_store(vm, 0, l48, 0u32, l46)?;
                            ops::i64_store(vm, 0, l48, 8u32, l47)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l1, l48, host)?;
                            l49 = s_i32_0;
                            l50 = 0i64;
                            l51 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l52 = s_i32_0;
                            ops::i64_store(vm, 0, l52, 0u32, l50)?;
                            ops::i64_store(vm, 0, l52, 8u32, l51)?;
                            l53 = l52;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                } else {
                                    s_i32_0 = l53;
                                }
                            }
                            l54 = s_i32_0;
                            l55 = 2i32;
                            l56 = 0i32;
                            l57 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l54, host)?;
                            l58 = s_i32_0;
                            l59 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                                } else {
                                    s_i32_0 = l59;
                                }
                            }
                            l60 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store(vm, 0, l61, 0u32, l60)?;
                            l62 = l61;
                            l63 = 0i64;
                            l64 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i64_store(vm, 0, l65, 0u32, l63)?;
                            ops::i64_store(vm, 0, l65, 8u32, l64)?;
                            l66 = l65;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l67 = s_i32_0;
                            ops::i32_store(vm, 0, l67, 0u32, l55)?;
                            ops::i32_store(vm, 0, l67, 4u32, l56)?;
                            ops::i32_store(vm, 0, l67, 8u32, l57)?;
                            ops::i32_store(vm, 0, l67, 12u32, l62)?;
                            ops::i32_store(vm, 0, l67, 16u32, l66)?;
                            s_i32_0 = l67;
                        } else {
                            l68 = 3i32;
                            l69 = 0i32;
                            l70 = 0i32;
                            l71 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l72 = s_i32_0;
                            ops::i32_store(vm, 0, l72, 0u32, l71)?;
                            l73 = l72;
                            l74 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store(vm, 0, l75, 0u32, l68)?;
                            ops::i32_store(vm, 0, l75, 4u32, l69)?;
                            ops::i32_store(vm, 0, l75, 8u32, l70)?;
                            ops::i32_store(vm, 0, l75, 12u32, l73)?;
                            ops::i32_store(vm, 0, l75, 16u32, l74)?;
                            s_i32_0 = l75;
                        }
                    }
                }
            }
        }
    }
    l76 = s_i32_0;
    return Ok(l76);
    }

    #[inline(never)]
    pub fn f_541c00244dce_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 2228224i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, s_i32_1, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    l6 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
        } else {
            s_i32_0 = l8;
        }
    }
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_541c00244dce(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_541c00244dce_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_32ce52164137(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 0i32;
            l4 = 0i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l3)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    l10 = l1;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l2)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l12 = 0i32;
                    l13 = 0i64;
                    l14 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = l15;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, l12)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    l18 = l17;
                    return Ok(l18);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l19, host)?;
                    l20 = s_i32_0;
                    l21 = 48i64;
                    l22 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l23 = s_i32_1;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l20, l23, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l24 = 57i64;
                            l25 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l26 = s_i32_1;
                            ops::i64_store(vm, 0, l26, 0u32, l24)?;
                            ops::i64_store(vm, 0, l26, 8u32, l25)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, l26, host)?;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l27 = 0i32;
                            l28 = 0i64;
                            l29 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l30 = s_i32_0;
                            ops::i64_store(vm, 0, l30, 0u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            l31 = l30;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, l27)?;
                            ops::i32_store(vm, 0, l32, 4u32, l31)?;
                            l33 = l32;
                            return Ok(l33);
                        } else {
                        }
                    }
                }
            }
            l34 = l10;
            l35 = 1i64;
            l36 = ops::i64_add(l34, l35);
            'blk_7: {
                if ops::i64_ge_u(l36, l34) != 0 {
                    l37 = 1i32;
                    l38 = l36;
                    l39 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l37)?;
                    ops::i64_store(vm, 0, l40, 8u32, l38)?;
                    ops::i32_store8(vm, 0, l40, 16u32, l39)?;
                    s_i32_0 = l40;
                } else {
                    l41 = 0i32;
                    l42 = 0i64;
                    l43 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store8(vm, 0, l44, 0u32, l41)?;
                    ops::i64_store(vm, 0, l44, 8u32, l42)?;
                    ops::i32_store8(vm, 0, l44, 16u32, l43)?;
                    s_i32_0 = l44;
                }
            }
            l45 = s_i32_0;
            l46 = l2;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
                } else {
                    s_i64_0 = l46;
                }
            }
            l10 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l48 = 0i64;
    l49 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l50 = s_i32_0;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    l47 = l50;
    l51 = l1;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l51, l2)) != 0 {
                break 'blk_9;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l51, host)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l53 = 0i32;
                    l54 = 0i64;
                    l55 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, l53)?;
                    ops::i32_store(vm, 0, l58, 4u32, l57)?;
                    l59 = l58;
                    return Ok(l59);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                    l60 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l60, host)?;
                    l61 = 48i64;
                    l62 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l63 = s_i32_1;
                    ops::i64_store(vm, 0, l63, 0u32, l61)?;
                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l63, host)?;
                    l64 = s_i32_0;
                    l65 = 0i64;
                    l66 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    l68 = l67;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                        } else {
                            s_i32_0 = l68;
                        }
                    }
                    l69 = s_i32_0;
                    l70 = 10i64;
                    l71 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l72 = s_i32_1;
                    ops::i64_store(vm, 0, l72, 0u32, l70)?;
                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l47, l72, host)?;
                    l73 = s_i32_0;
                    l74 = l73;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 8u32)?;
                            l75 = s_i32_0;
                            l76 = 1i32;
                            l77 = 0i64;
                            l78 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l79 = s_i32_0;
                            ops::i64_store(vm, 0, l79, 0u32, l77)?;
                            ops::i64_store(vm, 0, l79, 8u32, l78)?;
                            l80 = l79;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, l76)?;
                            ops::i32_store(vm, 0, l81, 4u32, l80)?;
                            l82 = l81;
                            return Ok(l82);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                            l83 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l83, l69, host)?;
                            l84 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 8u32)?;
                                    l85 = s_i32_0;
                                    l86 = 1i32;
                                    l87 = 0i64;
                                    l88 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i64_store(vm, 0, l89, 0u32, l87)?;
                                    ops::i64_store(vm, 0, l89, 8u32, l88)?;
                                    l90 = l89;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l91 = s_i32_0;
                                    ops::i32_store(vm, 0, l91, 0u32, l86)?;
                                    ops::i32_store(vm, 0, l91, 4u32, l90)?;
                                    l92 = l91;
                                    return Ok(l92);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
                                    l93 = s_i32_0;
                                    l47 = l93;
                                }
                            }
                        }
                    }
                }
            }
            l94 = l51;
            l95 = 1i64;
            l96 = ops::i64_add(l94, l95);
            'blk_15: {
                if ops::i64_ge_u(l96, l94) != 0 {
                    l97 = 1i32;
                    l98 = l96;
                    l99 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store8(vm, 0, l100, 0u32, l97)?;
                    ops::i64_store(vm, 0, l100, 8u32, l98)?;
                    ops::i32_store8(vm, 0, l100, 16u32, l99)?;
                    s_i32_0 = l100;
                } else {
                    l101 = 0i32;
                    l102 = 0i64;
                    l103 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store8(vm, 0, l104, 0u32, l101)?;
                    ops::i64_store(vm, 0, l104, 8u32, l102)?;
                    ops::i32_store8(vm, 0, l104, 16u32, l103)?;
                    s_i32_0 = l104;
                }
            }
            l105 = s_i32_0;
            l106 = l2;
            s_i32_0 = ops::i32_load8_u(vm, 0, l105, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l105, 8u32)?;
                } else {
                    s_i64_0 = l106;
                }
            }
            l51 = s_i64_0;
            continue 'blk_10;
            break 'blk_10;
        }
    }
    l107 = 2i32;
    l108 = l47;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l109 = s_i32_0;
    ops::i32_store(vm, 0, l109, 0u32, l107)?;
    ops::i32_store(vm, 0, l109, 4u32, l108)?;
    l110 = l109;
    return Ok(l110);
    }

    #[inline(never)]
    pub fn f_a7eaab79b88b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    l7 = l1;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l9 = 0i32;
                    l10 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, l9)?;
                    ops::i32_store(vm, 0, l11, 4u32, l10)?;
                    l12 = l11;
                    return Ok(l12);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l13, host)?;
                    l14 = s_i32_0;
                    l15 = 48i64;
                    l16 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l17 = s_i32_1;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l17, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l18 = 57i64;
                            l19 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l20 = s_i32_1;
                            ops::i64_store(vm, 0, l20, 0u32, l18)?;
                            ops::i64_store(vm, 0, l20, 8u32, l19)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l20, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l21 = s_i32_0;
                    l22 = 97i64;
                    l23 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l24 = s_i32_1;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l24, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l25 = 102i64;
                            l26 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l27 = s_i32_1;
                            ops::i64_store(vm, 0, l27, 0u32, l25)?;
                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l27, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l28 = s_i32_0;
                    'blk_7: {
                        if l21 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l28;
                        }
                    }
                    'blk_8: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l29 = 0i32;
                            l30 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l31 = s_i32_0;
                            ops::i32_store(vm, 0, l31, 0u32, l29)?;
                            ops::i32_store(vm, 0, l31, 4u32, l30)?;
                            l32 = l31;
                            return Ok(l32);
                        } else {
                        }
                    }
                }
            }
            l33 = l7;
            l34 = 1i64;
            l35 = ops::i64_add(l33, l34);
            'blk_9: {
                if ops::i64_ge_u(l35, l33) != 0 {
                    l36 = 1i32;
                    l37 = l35;
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l36)?;
                    ops::i64_store(vm, 0, l39, 8u32, l37)?;
                    ops::i32_store8(vm, 0, l39, 16u32, l38)?;
                    s_i32_0 = l39;
                } else {
                    l40 = 0i32;
                    l41 = 0i64;
                    l42 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store8(vm, 0, l43, 0u32, l40)?;
                    ops::i64_store(vm, 0, l43, 8u32, l41)?;
                    ops::i32_store8(vm, 0, l43, 16u32, l42)?;
                    s_i32_0 = l43;
                }
            }
            l44 = s_i32_0;
            l45 = l2;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l44, 8u32)?;
                } else {
                    s_i64_0 = l45;
                }
            }
            l7 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l46 = 0i32;
    l47 = l1;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l47, l2)) != 0 {
                break 'blk_11;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l47, host)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l49 = 0i32;
                    l50 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l49)?;
                    ops::i32_store(vm, 0, l51, 4u32, l50)?;
                    l52 = l51;
                    return Ok(l52);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l53, host)?;
                    l54 = s_i32_0;
                    l55 = 57i64;
                    l56 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l57 = s_i32_1;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l54, l57, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l58 = 48i64;
                            l59 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l60 = s_i32_1;
                            ops::i64_store(vm, 0, l60, 0u32, l58)?;
                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l54, l60, host)?;
                            l61 = s_i32_0;
                            l62 = 0i64;
                            l63 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l64 = s_i32_0;
                            ops::i64_store(vm, 0, l64, 0u32, l62)?;
                            ops::i64_store(vm, 0, l64, 8u32, l63)?;
                            l65 = l64;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                                } else {
                                    s_i32_0 = l65;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                            l66 = s_i32_0;
                            l67 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
                                } else {
                                    s_i32_0 = l67;
                                }
                            }
                        } else {
                            l68 = 87i64;
                            l69 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l70 = s_i32_1;
                            ops::i64_store(vm, 0, l70, 0u32, l68)?;
                            ops::i64_store(vm, 0, l70, 8u32, l69)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l54, l70, host)?;
                            l71 = s_i32_0;
                            l72 = 0i64;
                            l73 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l74 = s_i32_0;
                            ops::i64_store(vm, 0, l74, 0u32, l72)?;
                            ops::i64_store(vm, 0, l74, 8u32, l73)?;
                            l75 = l74;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
                                } else {
                                    s_i32_0 = l75;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                            l76 = s_i32_0;
                            l77 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l76, 0u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
                                } else {
                                    s_i32_0 = l77;
                                }
                            }
                        }
                    }
                    l78 = s_i32_0;
                    l79 = l46;
                    l80 = 16i32;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(l79), ops::i64_extend_i32_u(l80), host)?;
                    l81 = s_i64_0;
                    'blk_19: {
                        if ops::i64_le_u(l81, 4294967295i64) != 0 {
                            l82 = 1i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l81, host)?;
                            l83 = s_i32_0;
                            l84 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l85 = s_i32_0;
                            ops::i32_store8(vm, 0, l85, 0u32, l82)?;
                            ops::i32_store(vm, 0, l85, 4u32, l83)?;
                            ops::i32_store8(vm, 0, l85, 8u32, l84)?;
                            s_i32_0 = l85;
                        } else {
                            l86 = 0i32;
                            l87 = 0i32;
                            l88 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l89 = s_i32_0;
                            ops::i32_store8(vm, 0, l89, 0u32, l86)?;
                            ops::i32_store(vm, 0, l89, 4u32, l87)?;
                            ops::i32_store8(vm, 0, l89, 8u32, l88)?;
                            s_i32_0 = l89;
                        }
                    }
                    l90 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 0u32)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l90, 8u32)?;
                            l91 = s_i32_0;
                            l92 = 1i32;
                            l93 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l94 = s_i32_0;
                            ops::i32_store(vm, 0, l94, 0u32, l92)?;
                            ops::i32_store(vm, 0, l94, 4u32, l93)?;
                            l95 = l94;
                            return Ok(l95);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l90, 4u32)?;
                            l96 = s_i32_0;
                            l97 = l96;
                            l98 = l78;
                            l99 = ops::i32_add(l97, l98);
                            'blk_21: {
                                if ops::i32_ge_u(l99, l97) != 0 {
                                    l100 = 1i32;
                                    l101 = l99;
                                    l102 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i32_store8(vm, 0, l103, 0u32, l100)?;
                                    ops::i32_store(vm, 0, l103, 4u32, l101)?;
                                    ops::i32_store8(vm, 0, l103, 8u32, l102)?;
                                    s_i32_0 = l103;
                                } else {
                                    l104 = 0i32;
                                    l105 = 0i32;
                                    l106 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l107 = s_i32_0;
                                    ops::i32_store8(vm, 0, l107, 0u32, l104)?;
                                    ops::i32_store(vm, 0, l107, 4u32, l105)?;
                                    ops::i32_store8(vm, 0, l107, 8u32, l106)?;
                                    s_i32_0 = l107;
                                }
                            }
                            l108 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l108, 0u32)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l108, 8u32)?;
                                    l109 = s_i32_0;
                                    l110 = 1i32;
                                    l111 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l112 = s_i32_0;
                                    ops::i32_store(vm, 0, l112, 0u32, l110)?;
                                    ops::i32_store(vm, 0, l112, 4u32, l111)?;
                                    l113 = l112;
                                    return Ok(l113);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
                                    l114 = s_i32_0;
                                    l46 = l114;
                                }
                            }
                        }
                    }
                }
            }
            l115 = l47;
            l116 = 1i64;
            l117 = ops::i64_add(l115, l116);
            'blk_23: {
                if ops::i64_ge_u(l117, l115) != 0 {
                    l118 = 1i32;
                    l119 = l117;
                    l120 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l121 = s_i32_0;
                    ops::i32_store8(vm, 0, l121, 0u32, l118)?;
                    ops::i64_store(vm, 0, l121, 8u32, l119)?;
                    ops::i32_store8(vm, 0, l121, 16u32, l120)?;
                    s_i32_0 = l121;
                } else {
                    l122 = 0i32;
                    l123 = 0i64;
                    l124 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l125 = s_i32_0;
                    ops::i32_store8(vm, 0, l125, 0u32, l122)?;
                    ops::i64_store(vm, 0, l125, 8u32, l123)?;
                    ops::i32_store8(vm, 0, l125, 16u32, l124)?;
                    s_i32_0 = l125;
                }
            }
            l126 = s_i32_0;
            l127 = l2;
            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l126, 8u32)?;
                } else {
                    s_i64_0 = l127;
                }
            }
            l47 = s_i64_0;
            continue 'blk_12;
            break 'blk_12;
        }
    }
    l128 = 2i32;
    l129 = l46;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l130 = s_i32_0;
    ops::i32_store(vm, 0, l130, 0u32, l128)?;
    ops::i32_store(vm, 0, l130, 4u32, l129)?;
    l131 = l130;
    return Ok(l131);
    }

    #[inline(never)]
    pub fn f_c767fa04848e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, 0i64)) != 0 {
                break 'blk_1;
            }
            l4 = l3;
            l5 = 1i64;
            'blk_3: {
                if ops::i64_ge_u(l4, l5) != 0 {
                    l6 = 1i32;
                    l7 = ops::i64_sub(l4, l5);
                    l8 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store8(vm, 0, l9, 0u32, l6)?;
                    ops::i64_store(vm, 0, l9, 8u32, l7)?;
                    ops::i32_store8(vm, 0, l9, 16u32, l8)?;
                    s_i32_0 = l9;
                } else {
                    l10 = 0i32;
                    l11 = 0i64;
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l10)?;
                    ops::i64_store(vm, 0, l13, 8u32, l11)?;
                    ops::i32_store8(vm, 0, l13, 16u32, l12)?;
                    s_i32_0 = l13;
                }
            }
            l14 = s_i32_0;
            l15 = 0i64;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
                } else {
                    s_i64_0 = l15;
                }
            }
            l3 = s_i64_0;
            l16 = l0;
            l17 = l3;
            s_i32_2 = ops::i32_load(vm, 0, l16, 4u32)?;
            s_i32_0 = l2;
            'blk_5: {
                if ops::i64_lt_u(l17, ops::i64_extend_i32_u(s_i32_2)) != 0 {
                    l18 = 1i32;
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l16, l17, host)?;
                    l19 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l20 = s_i32_1;
                    ops::i32_store8(vm, 0, l20, 0u32, l18)?;
                    ops::i32_store(vm, 0, l20, 4u32, l19)?;
                    s_i32_1 = l20;
                } else {
                    l21 = 0i32;
                    l22 = 0i64;
                    l23 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l24 = s_i32_1;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l26 = s_i32_1;
                    ops::i32_store8(vm, 0, l26, 0u32, l21)?;
                    ops::i32_store(vm, 0, l26, 4u32, l25)?;
                    s_i32_1 = l26;
                }
            }
            l27 = s_i32_1;
            l28 = 48i64;
            l29 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_1;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l30, host)?;
            l31 = s_i32_1;
            s_i32_1 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
            'blk_6: {
                if s_i32_1 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                } else {
                    s_i32_1 = l31;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l32 = s_i32_0;
    return Ok(l32);
    }

    #[inline(never)]
    pub fn f_3219266306c2_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 0i64;
    l2 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_1;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 48i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 16u32, l7)?;
            l9 = l8;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 40i64, host)?;
    l10 = s_i32_0;
    l11 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l12 = 0i64;
            l13 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_1;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l14, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l15 = 10i64;
            l16 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_1;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l17, host)?;
            l18 = s_i32_0;
            l19 = 0i64;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                } else {
                    s_i32_0 = l22;
                }
            }
            l23 = s_i32_0;
            l24 = 48i64;
            l25 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_1;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l26, l23, host)?;
            l27 = s_i32_1;
            l28 = 48i64;
            l29 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_1;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            s_i32_1 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
            s_i32_0 = l10;
            'blk_5: {
                if s_i32_1 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                } else {
                    s_i32_1 = l31;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            l32 = 10i64;
            l33 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_1;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l11, l34, host)?;
            l35 = s_i32_0;
            l36 = 0i64;
            l37 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                } else {
                    s_i32_0 = l39;
                }
            }
            l11 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l10, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 11usize, __t0);
    }

    #[inline(never)]
    pub fn f_3219266306c2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_3219266306c2_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0b3c6368c0de_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l0, 0i32) != 0 {
            l1 = 48i64;
            l2 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l3 = s_i32_0;
            ops::i64_store(vm, 0, l3, 0u32, l1)?;
            ops::i64_store(vm, 0, l3, 8u32, l2)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            l6 = l5;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l7 = s_i32_0;
    l8 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_gt_u(l8, 0i32)) != 0 {
                break 'blk_2;
            }
            l9 = ops::i32_and(l8, 15i32);
            'blk_4: {
                if ops::i32_lt_u(l9, 10i32) != 0 {
                    l10 = 48i32;
                    l11 = l9;
                    l12 = ops::i32_add(l10, l11);
                    'blk_5: {
                        if ops::i32_ge_u(l12, l10) != 0 {
                            l13 = 1i32;
                            l14 = l12;
                            l15 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l16 = s_i32_0;
                            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                            ops::i32_store(vm, 0, l16, 4u32, l14)?;
                            ops::i32_store8(vm, 0, l16, 8u32, l15)?;
                            s_i32_0 = l16;
                        } else {
                            l17 = 0i32;
                            l18 = 0i32;
                            l19 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l20 = s_i32_0;
                            ops::i32_store8(vm, 0, l20, 0u32, l17)?;
                            ops::i32_store(vm, 0, l20, 4u32, l18)?;
                            ops::i32_store8(vm, 0, l20, 8u32, l19)?;
                            s_i32_0 = l20;
                        }
                    }
                    l21 = s_i32_0;
                    l22 = 48i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                        } else {
                            s_i32_0 = l22;
                        }
                    }
                } else {
                    l23 = 87i32;
                    l24 = l9;
                    l25 = ops::i32_add(l23, l24);
                    'blk_7: {
                        if ops::i32_ge_u(l25, l23) != 0 {
                            l26 = 1i32;
                            l27 = l25;
                            l28 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l29 = s_i32_0;
                            ops::i32_store8(vm, 0, l29, 0u32, l26)?;
                            ops::i32_store(vm, 0, l29, 4u32, l27)?;
                            ops::i32_store8(vm, 0, l29, 8u32, l28)?;
                            s_i32_0 = l29;
                        } else {
                            l30 = 0i32;
                            l31 = 0i32;
                            l32 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l30)?;
                            ops::i32_store(vm, 0, l33, 4u32, l31)?;
                            ops::i32_store8(vm, 0, l33, 8u32, l32)?;
                            s_i32_0 = l33;
                        }
                    }
                    l34 = s_i32_0;
                    l35 = 97i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                        } else {
                            s_i32_0 = l35;
                        }
                    }
                }
            }
            l36 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l36, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
            l37 = l8;
            l38 = 16i32;
            'blk_9: {
                if ops::i32_eq(l38, 0i32) != 0 {
                    l39 = 0i32;
                    l40 = 0i32;
                    l41 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l39)?;
                    ops::i32_store(vm, 0, l42, 4u32, l40)?;
                    ops::i32_store8(vm, 0, l42, 8u32, l41)?;
                    s_i32_0 = l42;
                } else {
                    l43 = 1i32;
                    s_i32_0 = ops::i32_div_u(l37, l38)?;
                    l44 = s_i32_0;
                    l45 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store8(vm, 0, l46, 0u32, l43)?;
                    ops::i32_store(vm, 0, l46, 4u32, l44)?;
                    ops::i32_store8(vm, 0, l46, 8u32, l45)?;
                    s_i32_0 = l46;
                }
            }
            l47 = s_i32_0;
            l48 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                } else {
                    s_i32_0 = l48;
                }
            }
            l8 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
    }

    #[inline(never)]
    pub fn f_0b3c6368c0de(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0b3c6368c0de_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0883221743ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    l1 = s_i32_0;
    l2 = l1;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, l4)?;
            l6 = l5;
            l7 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l3)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = 102i64;
            l11 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_1;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l12, host)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l13 = 0i32;
                    l14 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, l14)?;
                    l16 = l15;
                    l17 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l13)?;
                    ops::i32_store(vm, 0, l18, 4u32, l16)?;
                    ops::i32_store8(vm, 0, l18, 8u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, 1i64, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            l20 = 0i32;
                            l21 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store(vm, 0, l22, 0u32, l21)?;
                            l23 = l22;
                            l24 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store8(vm, 0, l25, 0u32, l20)?;
                            ops::i32_store(vm, 0, l25, 4u32, l23)?;
                            ops::i32_store8(vm, 0, l25, 8u32, l24)?;
                            s_i32_0 = l25;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    l26 = 0i32;
                                    l27 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l28 = s_i32_0;
                                    ops::i32_store(vm, 0, l28, 0u32, l27)?;
                                    l29 = l28;
                                    l30 = 9i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l31 = s_i32_0;
                                    ops::i32_store8(vm, 0, l31, 0u32, l26)?;
                                    ops::i32_store(vm, 0, l31, 4u32, l29)?;
                                    ops::i32_store8(vm, 0, l31, 8u32, l30)?;
                                    s_i32_0 = l31;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                                    l32 = s_i32_0;
                                    l33 = 1114111i64;
                                    l34 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l35 = s_i32_1;
                                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l32, l35, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            l36 = 0i32;
                                            l37 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l38 = s_i32_0;
                                            ops::i32_store(vm, 0, l38, 0u32, l37)?;
                                            l39 = l38;
                                            l40 = 9i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l41 = s_i32_0;
                                            ops::i32_store8(vm, 0, l41, 0u32, l36)?;
                                            ops::i32_store(vm, 0, l41, 4u32, l39)?;
                                            ops::i32_store8(vm, 0, l41, 8u32, l40)?;
                                            s_i32_0 = l41;
                                        } else {
                                            l42 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l32, host)?;
                                            l43 = s_i32_0;
                                            l44 = 0i32;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                                            'blk_6: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                                                } else {
                                                    s_i32_0 = l44;
                                                }
                                            }
                                            l45 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l46 = s_i32_0;
                                            ops::i32_store(vm, 0, l46, 0u32, l45)?;
                                            l47 = l46;
                                            l48 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l49 = s_i32_0;
                                            ops::i32_store8(vm, 0, l49, 0u32, l42)?;
                                            ops::i32_store(vm, 0, l49, 4u32, l47)?;
                                            ops::i32_store8(vm, 0, l49, 8u32, l48)?;
                                            s_i32_0 = l49;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l50 = s_i32_0;
    return Ok(l50);
    }

    #[inline(never)]
    pub fn f_f421848d31f9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l1, 8u32)?;
            l2 = s_i32_0;
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, l4)?;
            l6 = l5;
            l7 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l3)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l9 = s_i32_0;
            let __t0 = l9;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l10 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
    }

    #[inline(never)]
    pub fn f_f421848d31f9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f421848d31f9_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_595e50ea54fe_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l1, 8u32)?;
            l2 = s_i32_0;
            l3 = 0i32;
            l4 = 0i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l3)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l10 = s_i32_0;
            let __t0 = l10;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l11 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
    }

    #[inline(never)]
    pub fn f_595e50ea54fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_595e50ea54fe_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0d3a3ebf223b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l0, 2211i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l0, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l0, 2679i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l0, 2202i32);
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l1 = 1i32;
            return Ok(l1);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l0, 2219i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_6: {
                if ops::i32_eq(l0, 2227i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l0, 2233i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l0, 2197i32);
                        }
                    }
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(l2);
        } else {
        }
    }
    'blk_9: {
        if ops::i32_eq(l0, 2199i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_10: {
                if ops::i32_eq(l0, 2200i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if ops::i32_eq(l0, 517i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l0, 518i32);
                        }
                    }
                }
            }
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            return Ok(l3);
        } else {
        }
    }
    'blk_13: {
        if ops::i32_eq(l0, 584i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_14: {
                if ops::i32_eq(l0, 586i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_15: {
                        if ops::i32_eq(l0, 610i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l0, 646i32);
                        }
                    }
                }
            }
        }
    }
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_7ac76c637f62(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_ge_u(l0, 2221i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2238i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(l2);
        } else {
        }
    }
    'blk_3: {
        if ops::i32_ge_u(l0, 2456i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2459i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            return Ok(l3);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_ge_u(l0, 2549i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2572i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            return Ok(l4);
        } else {
        }
    }
    'blk_7: {
        if ops::i32_ge_u(l0, 2609i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2615i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            return Ok(l5);
        } else {
        }
    }
    'blk_9: {
        if ops::i32_ge_u(l0, 2674i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2679i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            return Ok(l6);
        } else {
        }
    }
    'blk_11: {
        if ops::i32_eq(l0, 264i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l0, 640i32);
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            return Ok(l7);
        } else {
        }
    }
    'blk_13: {
        if l1 != 0 {
            s_i32_0 = ops::i32_eq(l0, 260i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_aec8a7332769(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l0, 211i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l0, 212i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l0, 345i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l0, 484i32);
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(l2);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eqz(l1) != 0 {
            s_i32_0 = ops::i32_eq(l0, 199i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_172ce3da87ed_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            let __t0 = l2;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l3 = s_i32_0;
            let __t1 = l3;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_172ce3da87ed(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_172ce3da87ed_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_745423f1f88b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 256i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, 256i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l1, host)?;
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, l4)?;
    ops::i32_store8(vm, 0, l7, 4u32, l5)?;
    ops::i32_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_7db34f0f0aaa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l2 = s_i32_0;
    l3 = 1114664i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l5, host)?;
    l6 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 4i32)), 0u32)?;
            l10 = s_i32_0;
            'blk_3: {
                l11 = 1114367i64;
                l12 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l13 = s_i32_1;
                ops::i64_store(vm, 0, l13, 0u32, l11)?;
                ops::i64_store(vm, 0, l13, 8u32, l12)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l13, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l14 = 1114665i64;
                        l15 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l16 = s_i32_1;
                        ops::i64_store(vm, 0, l16, 0u32, l14)?;
                        ops::i64_store(vm, 0, l16, 8u32, l15)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l16, host)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l17 = 1114367i64;
                        l18 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l19 = s_i32_1;
                        ops::i64_store(vm, 0, l19, 0u32, l17)?;
                        ops::i64_store(vm, 0, l19, 8u32, l18)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l19, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l10, host)?;
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l20 = 1114665i64;
    l21 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l22 = s_i32_1;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l22, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l23 = s_i32_0;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_52638b574c01(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            l1 = 0i32;
            return Ok(l1);
        } else {
        }
    }
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l4, host)?;
    l5 = 1114664i64;
    l6 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_1;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l7, host)?;
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_20ff12211aa5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l3, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l4 = s_i32_0;
            l5 = 0i32;
            'blk_3: {
                if ops::i32_eq(l4, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l4, 247i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l5 = 248i32;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l4, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l4, 250i32);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l5 = 251i32;
                        } else {
                            l6 = l3;
                            return Ok(l6);
                        }
                    }
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            l7 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                        break 'blk_7;
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l3, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    l8 = s_i32_0;
                    'blk_9: {
                        if ops::i32_eq(l8, 255i32) != 0 {
                            l3 = ops::i64_add(l3, 2i64);
                            'blk_10: {
                                if ops::i64_gt_u(l3, l2) != 0 {
                                    l3 = l2;
                                } else {
                                }
                            }
                        } else {
                            l3 = ops::i64_add(l3, 1i64);
                            'blk_11: {
                                if ops::i32_eq(l8, l5) != 0 {
                                    l7 = 1i32;
                                    break 'blk_7;
                                } else {
                                }
                            }
                        }
                    }
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            'blk_12: {
                if ops::i32_eqz(l7) != 0 {
                    l9 = l3;
                    return Ok(l9);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = l3;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_6cb2ec14e701(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 74i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 58i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 58i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l9, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l9, 48u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l9, 56u32, 7021786319683330141i64)?;
            ops::i64_store(vm, 0, l9, 64u32, 7308626857453232236i64)?;
            ops::i32_store8(vm, 0, l9, 72u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 73u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l3)?;
            ops::i32_store(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_2;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l1, l15, host)?;
    l16 = 1114372i64;
    l17 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_1;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l18, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l25, 24u32, 2319413397015446560i64)?;
            ops::i64_store(vm, 0, l25, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l25, 40u32, 6730469567299351387i64)?;
            ops::i64_store(vm, 0, l25, 48u32, 7809649008907480096i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l19)?;
            ops::i32_store(vm, 0, l27, 4u32, l24)?;
            ops::i32_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    l29 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_lt_u(ops::i64_add(l1, 4i64), l2) != 0 {
            l30 = 1114112i64;
            l31 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l32 = s_i32_2;
            ops::i64_store(vm, 0, l32, 0u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l29, l32, host)?;
            l33 = 1114374i64;
            l34 = 0i64;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_1;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l35, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                    l37 = 1114376i64;
                    l38 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l39 = s_i32_1;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l39, 0u32, l37)?;
                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l39, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l40 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l41 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    l43 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l46, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l46, 24u32, 2334102040633155684i64)?;
                    ops::i64_store(vm, 0, l46, 32u32, 6730469567299351387i64)?;
                    ops::i64_store(vm, 0, l46, 40u32, 7809649008907480096i64)?;
                    ops::i64_store(vm, 0, l46, 48u32, 7954884667833999648i64)?;
                    ops::i32_store8(vm, 0, l46, 56u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l46, host)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l40)?;
                    ops::i32_store(vm, 0, l48, 4u32, l45)?;
                    ops::i32_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    return Ok(l49);
                } else {
                }
            }
            l50 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
            l51 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l36, 16u32)?;
            l52 = s_i64_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            l54 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l50)?;
            ops::i32_store(vm, 0, l57, 4u32, l54)?;
            ops::i32_store(vm, 0, l57, 8u32, l56)?;
            l58 = l57;
            return Ok(l58);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 32i64, host)?;
    l59 = s_i32_0;
    l60 = l29;
    l61 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l60, l2)) != 0 {
                break 'blk_7;
            }
            l62 = 1114112i64;
            l63 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l64 = s_i32_2;
            ops::i64_store(vm, 0, l64, 0u32, l62)?;
            ops::i64_store(vm, 0, l64, 8u32, l63)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l60, l64, host)?;
            l65 = s_i32_0;
            l66 = 1114373i64;
            l67 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l68 = s_i32_1;
            ops::i64_store(vm, 0, l68, 0u32, l66)?;
            ops::i64_store(vm, 0, l68, 8u32, l67)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l65, l68, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l60 = ops::i64_add(l60, 1i64);
                    l61 = 1i32;
                    break 'blk_7;
                } else {
                }
            }
            l69 = 1114367i64;
            l70 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l71 = s_i32_1;
            ops::i64_store(vm, 0, l71, 0u32, l69)?;
            ops::i64_store(vm, 0, l71, 8u32, l70)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l65, l71, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l72 = ops::i64_add(l60, 1i64);
                    'blk_11: {
                        if ops::i64_ge_u(l72, l2) != 0 {
                            l73 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                            l75 = l74;
                            l76 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store(vm, 0, l77, 0u32, l75)?;
                            ops::i64_store(vm, 0, l77, 8u32, l76)?;
                            l78 = l77;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 58i32, host)?;
                            l79 = s_i32_0;
                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                            ops::i32_store(vm, 0, l79, 4u32, 42i32)?;
                            ops::i32_store(vm, 0, l79, 8u32, 42i32)?;
                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l79, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l79, 24u32, 2320819672387372064i64)?;
                            ops::i64_store(vm, 0, l79, 32u32, 7575166106581824357i64)?;
                            ops::i64_store(vm, 0, l79, 40u32, 7956016061203816558i64)?;
                            ops::i64_store(vm, 0, l79, 48u32, 8243122689106009447i64)?;
                            ops::i32_store8(vm, 0, l79, 56u32, 97i32)?;
                            ops::i32_store8(vm, 0, l79, 57u32, 108i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l79, host)?;
                            l80 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, l73)?;
                            ops::i32_store(vm, 0, l81, 4u32, l78)?;
                            ops::i32_store(vm, 0, l81, 8u32, l80)?;
                            l82 = l81;
                            return Ok(l82);
                        } else {
                        }
                    }
                    l83 = 1114112i64;
                    l84 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l85 = s_i32_3;
                    ops::i64_store(vm, 0, l85, 0u32, l83)?;
                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l72, l85, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l59, s_i32_1, host)?;
                    l60 = ops::i64_add(l72, 1i64);
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l59, l65, host)?;
                    l60 = ops::i64_add(l60, 1i64);
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    'blk_12: {
        if ops::i32_eqz(l61) != 0 {
            l86 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l87 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            l88 = l87;
            l89 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, l88)?;
            ops::i64_store(vm, 0, l90, 8u32, l89)?;
            l91 = l90;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l92, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l92, 24u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l92, 32u32, 7021786319683330141i64)?;
            ops::i64_store(vm, 0, l92, 40u32, 7308626857453232236i64)?;
            ops::i32_store8(vm, 0, l92, 48u32, 110i32)?;
            ops::i32_store8(vm, 0, l92, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l92, host)?;
            l93 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, l86)?;
            ops::i32_store(vm, 0, l94, 4u32, l91)?;
            ops::i32_store(vm, 0, l94, 8u32, l93)?;
            l95 = l94;
            return Ok(l95);
        } else {
        }
    }
    l96 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l59, host)?;
    l97 = s_i32_0;
    l98 = l60;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l99 = s_i32_0;
    ops::i32_store(vm, 0, l99, 0u32, l97)?;
    ops::i64_store(vm, 0, l99, 8u32, l98)?;
    l100 = l99;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l101 = s_i32_0;
    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
    l102 = l101;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l103 = s_i32_0;
    ops::i32_store(vm, 0, l103, 0u32, l96)?;
    ops::i32_store(vm, 0, l103, 4u32, l100)?;
    ops::i32_store(vm, 0, l103, 8u32, l102)?;
    l104 = l103;
    return Ok(l104);
    }

    #[inline(never)]
    pub fn f_e897de20b721(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 2i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 260i32) != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_3;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l4, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l5 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l5, 255i32) != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                    'blk_6: {
                        if ops::i64_gt_u(l4, l1) != 0 {
                            l6 = 0i32;
                            return Ok(l6);
                        } else {
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_eq(l5, 261i32) != 0 {
                            l7 = ops::i64_eq(ops::i64_add(l4, 1i64), l1);
                            return Ok(l7);
                        } else {
                            l4 = ops::i64_add(l4, 1i64);
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l8 = 0i32;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_4182f7698bfd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 5i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 260i32) != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 1i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 262i32) != 0 {
            l4 = 0i32;
            return Ok(l4);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 2i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, 280i32) != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = 3i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l1)) != 0 {
                break 'blk_5;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l6, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l7 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l7, 255i32) != 0 {
                    l6 = ops::i64_add(l6, 2i64);
                    'blk_8: {
                        if ops::i64_gt_u(l6, l1) != 0 {
                            l8 = 0i32;
                            return Ok(l8);
                        } else {
                        }
                    }
                    continue 'blk_6;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l7, 261i32) != 0 {
                    l9 = ops::i64_eq(ops::i64_add(l6, 1i64), l1);
                    return Ok(l9);
                } else {
                }
            }
            l6 = ops::i64_add(l6, 1i64);
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l10 = 0i32;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_5dd7b8014a2d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 1i32;
            l4 = 0i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l3)?;
            ops::i32_store(vm, 0, l13, 4u32, l10)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    l15 = 1114112i64;
    l16 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_2;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l17, host)?;
    l18 = 1114753i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l20, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l21 = 1i32;
            l22 = 0i64;
            l23 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            l26 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l21)?;
            ops::i32_store(vm, 0, l31, 4u32, l28)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            return Ok(l32);
        } else {
        }
    }
    l33 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l33, l2) != 0 {
            l34 = 2i32;
            l35 = 0i64;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            l39 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 65i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 49i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 49i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l42, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l42, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l42, 32u32, 7237124211727363948i64)?;
            ops::i64_store(vm, 0, l42, 40u32, 7309464379597594725i64)?;
            ops::i64_store(vm, 0, l42, 48u32, 8387498147775930738i64)?;
            ops::i64_store(vm, 0, l42, 56u32, 3762230149431456357i64)?;
            ops::i32_store8(vm, 0, l42, 64u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l42, host)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l44 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l44, 0u32, l34)?;
            ops::i32_store(vm, 0, l44, 4u32, l41)?;
            ops::i32_store(vm, 0, l44, 8u32, l43)?;
            l45 = l44;
            return Ok(l45);
        } else {
        }
    }
    l46 = 1114112i64;
    l47 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l48 = s_i32_2;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l33, l48, host)?;
    l49 = s_i32_0;
    l51 = 0i64;
    l52 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    l50 = l53;
    l54 = ops::i64_add(l33, 1i64);
    l55 = 1114367i64;
    l56 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l57 = s_i32_1;
    ops::i64_store(vm, 0, l57, 0u32, l55)?;
    ops::i64_store(vm, 0, l57, 8u32, l56)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l57, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l58 = ops::i64_add(l33, 1i64);
            'blk_5: {
                if ops::i64_ge_u(l58, l2) != 0 {
                    l59 = 2i32;
                    l60 = 0i64;
                    l61 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i64_store(vm, 0, l62, 0u32, l60)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    l63 = l62;
                    l64 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l67, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l67, 24u32, 2334395545444115744i64)?;
                    ops::i64_store(vm, 0, l67, 32u32, 3762230149431455337i64)?;
                    ops::i64_store(vm, 0, l67, 40u32, 7306069423321784369i64)?;
                    ops::i64_store(vm, 0, l67, 48u32, 8028075836918883187i64)?;
                    ops::i32_store8(vm, 0, l67, 56u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l67, host)?;
                    l68 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, l59)?;
                    ops::i32_store(vm, 0, l69, 4u32, l66)?;
                    ops::i32_store(vm, 0, l69, 8u32, l68)?;
                    l70 = l69;
                    return Ok(l70);
                } else {
                }
            }
            l71 = 1114112i64;
            l72 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l73 = s_i32_2;
            ops::i64_store(vm, 0, l73, 0u32, l71)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l73, 8u32, l72)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l58, l73, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l50 = s_i32_0;
            l54 = ops::i64_add(l58, 1i64);
        } else {
            l74 = 1114315i64;
            l75 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l76 = s_i32_1;
            ops::i64_store(vm, 0, l76, 0u32, l74)?;
            ops::i64_store(vm, 0, l76, 8u32, l75)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l76, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l77 = 1114728i64;
                    vm.deduct_1(host)?;
                    l78 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l79 = s_i32_1;
                    ops::i64_store(vm, 0, l79, 0u32, l77)?;
                    ops::i64_store(vm, 0, l79, 8u32, l78)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l79, host)?;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l80 = 2i32;
                    vm.deduct_1(host)?;
                    l81 = 0i64;
                    l82 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                    l84 = l83;
                    l85 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i32_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    l87 = l86;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 76i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 60i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 60i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l88, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l88, 24u32, 7309449274987998837i64)?;
                    ops::i64_store(vm, 0, l88, 32u32, 8386033933479714916i64)?;
                    ops::i64_store(vm, 0, l88, 40u32, 7741533966928801135i64)?;
                    ops::i64_store(vm, 0, l88, 48u32, 7152877766753414757i64)?;
                    ops::i64_store(vm, 0, l88, 56u32, 7956013500293461536i64)?;
                    ops::i64_store(vm, 0, l88, 64u32, 8100131176265901151i64)?;
                    ops::i32_store8(vm, 0, l88, 72u32, 116i32)?;
                    ops::i32_store8(vm, 0, l88, 73u32, 105i32)?;
                    ops::i32_store8(vm, 0, l88, 74u32, 111i32)?;
                    ops::i32_store8(vm, 0, l88, 75u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l88, host)?;
                    l89 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, l80)?;
                    ops::i32_store(vm, 0, l90, 4u32, l87)?;
                    ops::i32_store(vm, 0, l90, 8u32, l89)?;
                    l91 = l90;
                    return Ok(l91);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l49, host)?;
            vm.deduct_1(host)?;
            l50 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l50, host)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l92 = 2i32;
            l93 = 0i64;
            l94 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l95 = s_i32_0;
            ops::i64_store(vm, 0, l95, 0u32, l93)?;
            ops::i64_store(vm, 0, l95, 8u32, l94)?;
            l96 = l95;
            l97 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, l96)?;
            ops::i64_store(vm, 0, l98, 8u32, l97)?;
            l99 = l98;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 82i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 66i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 66i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l100, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l100, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l100, 32u32, 8317987022784655212i64)?;
            ops::i64_store(vm, 0, l100, 40u32, 8389754633415958644i64)?;
            ops::i64_store(vm, 0, l100, 48u32, 4920499687727787552i64)?;
            ops::i64_store(vm, 0, l100, 56u32, 3900226421555882272i64)?;
            ops::i64_store(vm, 0, l100, 64u32, 7232620925712085300i64)?;
            ops::i64_store(vm, 0, l100, 72u32, 7598822069473866597i64)?;
            ops::i32_store8(vm, 0, l100, 80u32, 111i32)?;
            ops::i32_store8(vm, 0, l100, 81u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l100, host)?;
            l101 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, l92)?;
            ops::i32_store(vm, 0, l102, 4u32, l99)?;
            ops::i32_store(vm, 0, l102, 8u32, l101)?;
            l103 = l102;
            return Ok(l103);
        } else {
        }
    }
    l104 = 0i32;
    l105 = l50;
    l106 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l107 = s_i32_0;
    ops::i32_store(vm, 0, l107, 0u32, l105)?;
    ops::i64_store(vm, 0, l107, 8u32, l106)?;
    l108 = l107;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l109 = s_i32_0;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    l110 = l109;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l111 = s_i32_0;
    ops::i32_store(vm, 0, l111, 0u32, l104)?;
    ops::i32_store(vm, 0, l111, 4u32, l108)?;
    ops::i32_store(vm, 0, l111, 8u32, l110)?;
    l112 = l111;
    return Ok(l112);
    }

    #[inline(never)]
    pub fn f_54ae92acd7b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 2i64), host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l0, host)?;
    l4 = 1114315i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l7 = 1114367i64;
            l8 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_1;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l9, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l10 = 1114728i64;
                    l11 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l12 = s_i32_1;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l12, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_4: {
                                if l2 != 0 {
                                    l13 = 1114712i64;
                                    l14 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l15 = s_i32_1;
                                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l15, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l16 = 1114367i64;
            l17 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l18, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    l19 = s_i32_0;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_db416c5557c5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l4, host)?;
    l5 = s_i32_0;
    l6 = 1114367i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l8, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l9 = ops::i64_add(l1, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_2: {
                if ops::i64_ge_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l10 = 1114112i64;
                    l11 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = l12;
                    l14 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                    l15 = ops::i64_extend_i32_u(s_i32_0);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, l13)?;
                    ops::i32_store8(vm, 0, l16, 4u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    return Ok(l17);
                } else {
                }
            }
            l18 = 1114112i64;
            l19 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_2;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l9, l20, host)?;
            l21 = s_i32_0;
            l22 = 1i32;
            l23 = ops::i64_add(l9, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l21)?;
            ops::i32_store8(vm, 0, l24, 4u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    l26 = l5;
    l27 = 0i32;
    l28 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, l26)?;
    ops::i32_store8(vm, 0, l29, 4u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    l30 = l29;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_e304a1f22f36(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = ops::i64_and(l1, 255i64);
    l4 = l0;
    l5 = l3;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            return Ok(l19);
        }
    }
    l20 = s_i32_0;
    l21 = l20;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_5: {
                s_i64_0 = ops::i64_load(vm, 0, l25, 0u32)?;
                'blk_6: {
                    if ops::i64_eq(s_i64_0, l1) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l2, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        l26 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l25, 12u32)?;
                        l27 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l28 = s_i32_0;
                        ops::i32_store8(vm, 0, l28, 0u32, l26)?;
                        ops::i32_store(vm, 0, l28, 4u32, l27)?;
                        l29 = l28;
                        return Ok(l29);
                    } else {
                    }
                }
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l30 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    l32 = l31;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l33 = s_i32_0;
    ops::i32_store8(vm, 0, l33, 0u32, l30)?;
    ops::i32_store(vm, 0, l33, 4u32, l32)?;
    l34 = l33;
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_956d6f3dcc81(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = ops::i64_and(l1, 255i64);
    l5 = l0;
    l6 = l4;
    s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            s_i32_0 = l9;
        } else {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = l15;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l18 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l18, l17, host)?;
    l19 = l1;
    l20 = l2;
    l21 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l22 = s_i32_1;
    ops::i64_store(vm, 0, l22, 0u32, l19)?;
    ops::i32_store(vm, 0, l22, 8u32, l20)?;
    ops::i32_store(vm, 0, l22, 12u32, l21)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l18, l22, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l18, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 256i64, host)?;
    l24 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l24, l0, host)?;
    l25 = l4;
    l26 = l23;
    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
    'blk_3: {
        if ops::i64_lt_u(l25, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 7usize, l24, l25, l26, host)?;
            l27 = 1i32;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l27)?;
            ops::i32_store8(vm, 0, l29, 1u32, l28)?;
            s_i32_0 = l29;
        } else {
            l30 = 0i32;
            l31 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l32 = s_i32_0;
            ops::i32_store8(vm, 0, l32, 0u32, l30)?;
            ops::i32_store8(vm, 0, l32, 1u32, l31)?;
            s_i32_0 = l32;
        }
    }
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 1u32)?;
            l34 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l24, host)?;
    l35 = s_i32_0;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_9a6b12bb05fb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l2, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            l5 = l0;
            l6 = 1i32;
            l7 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 4u32, l6)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 8u32)?;
                    l11 = s_i32_0;
                    l12 = l0;
                    l13 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 49i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l14, 16u32, 8097862596032687944i64)?;
                    ops::i64_store(vm, 0, l14, 24u32, 2340029477534917217i64)?;
                    ops::i64_store(vm, 0, l14, 32u32, 7598805550980558441i64)?;
                    ops::i64_store(vm, 0, l14, 40u32, 7308332162361618031i64)?;
                    ops::i32_store8(vm, 0, l14, 48u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, l12)?;
                    ops::i32_store8(vm, 0, l16, 4u32, l13)?;
                    ops::i32_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    return Ok(l17);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l18, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l19, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            l20 = l0;
                            l21 = 0i32;
                            l22 = l19;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l23 = s_i32_0;
                            ops::i32_store(vm, 0, l23, 0u32, l20)?;
                            ops::i32_store8(vm, 0, l23, 4u32, l21)?;
                            ops::i32_store(vm, 0, l23, 8u32, l22)?;
                            l24 = l23;
                            return Ok(l24);
                        } else {
                        }
                    }
                    l25 = l0;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l2, l1, l19, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l27 = s_i32_0;
                    vm.memory_copy(0, 0, l27, l25, 12i32, host)?;
                    ops::i32_store(vm, 0, l27, 0u32, l26)?;
                    l28 = l27;
                    l29 = l28;
                    l30 = 1i32;
                    l31 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l29)?;
                    ops::i32_store8(vm, 0, l32, 4u32, l30)?;
                    ops::i32_store(vm, 0, l32, 8u32, l31)?;
                    l33 = l32;
                    return Ok(l33);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_7e56b8999f70(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = l0;
            l2 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 16u32, l3)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l1)?;
            ops::i32_store8(vm, 0, l8, 4u32, l2)?;
            ops::i32_store(vm, 0, l8, 8u32, l5)?;
            ops::i32_store(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    l10 = 1116051i64;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    l14 = 1114753i64;
    l15 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    l18 = 1114712i64;
    l19 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l22, 16u32, l13)?;
    ops::i32_store(vm, 0, l22, 20u32, l17)?;
    ops::i32_store(vm, 0, l22, 24u32, l21)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l23, host)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            l25 = s_i32_0;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l25)?;
            ops::i32_store8(vm, 0, l30, 4u32, l26)?;
            ops::i32_store(vm, 0, l30, 8u32, l28)?;
            ops::i32_store(vm, 0, l30, 12u32, l29)?;
            l31 = l30;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l33 = 1114112i64;
            l34 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_2;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l32, 0i64, l35, host)?;
            l36 = 1114428i64;
            l37 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_1;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l38, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            l39 = s_i32_0;
            l40 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, l39)?;
            ops::i32_store8(vm, 0, l45, 4u32, l40)?;
            ops::i32_store(vm, 0, l45, 8u32, l42)?;
            ops::i32_store(vm, 0, l45, 12u32, l44)?;
            l46 = l45;
            return Ok(l46);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    'blk_5: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l47 = 1114112i64;
            l48 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l49 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l32, 0i64, l49, host)?;
            l50 = 1114753i64;
            l51 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_1;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l52, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            l53 = s_i32_0;
            l54 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l55 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l57, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l57, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l57, 32u32, 7886477448004968505i64)?;
            ops::i64_store(vm, 0, l57, 40u32, 8102931695414243937i64)?;
            ops::i32_store8(vm, 0, l57, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l57, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l57, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l57, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l57, host)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, l53)?;
            ops::i32_store8(vm, 0, l59, 4u32, l54)?;
            ops::i32_store(vm, 0, l59, 8u32, l56)?;
            ops::i32_store(vm, 0, l59, 12u32, l58)?;
            l60 = l59;
            return Ok(l60);
        } else {
        }
    }
    l61 = 1114112i64;
    l62 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l63 = s_i32_2;
    ops::i64_store(vm, 0, l63, 0u32, l61)?;
    ops::i64_store(vm, 0, l63, 8u32, l62)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l32, 1i64, l63, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
    l65 = s_i32_0;
    l66 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l67 = s_i32_0;
    vm.memory_copy(0, 0, l67, l65, 12i32, host)?;
    ops::i32_store8(vm, 0, l67, 4u32, l66)?;
    l68 = l67;
    l69 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l70 = s_i32_0;
    vm.memory_copy(0, 0, l70, l68, 12i32, host)?;
    ops::i32_store(vm, 0, l70, 8u32, l69)?;
    l71 = l70;
    l72 = l71;
    l73 = 1i32;
    l74 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
    ops::i32_store(vm, 0, l75, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l75, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l75, 16u32, l74)?;
    l76 = l75;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l77 = s_i32_0;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    l78 = l77;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l79 = s_i32_0;
    ops::i32_store(vm, 0, l79, 0u32, l72)?;
    ops::i32_store8(vm, 0, l79, 4u32, l73)?;
    ops::i32_store(vm, 0, l79, 8u32, l76)?;
    ops::i32_store(vm, 0, l79, 12u32, l78)?;
    l80 = l79;
    return Ok(l80);
    }

    #[inline(never)]
    pub fn f_2daa493a7686(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 5i64, host)?;
    l2 = s_i32_0;
    l3 = 1116051i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l5, host)?;
    l6 = 1114729i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l8, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l9 = s_i32_0;
    l10 = 1114315i64;
    l11 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l12 = s_i32_1;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l12, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l13 = 1114367i64;
            l14 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_1;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l15, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l16 = 1114728i64;
                    l17 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l18 = s_i32_1;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l18, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l19 = 1114367i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l21, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l9, host)?;
    l22 = 1114712i64;
    l23 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l24 = s_i32_1;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l24, host)?;
    l25 = 1114730i64;
    l26 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l27 = s_i32_1;
    ops::i64_store(vm, 0, l27, 0u32, l25)?;
    ops::i64_store(vm, 0, l27, 8u32, l26)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l27, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, s_i32_1, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            l29 = s_i32_0;
            l30 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l29)?;
            ops::i32_store8(vm, 0, l32, 4u32, l30)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
    l34 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
    'blk_5: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l35 = 1114112i64;
            l36 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_2;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l34, 0i64, l37, host)?;
            l38 = 1114428i64;
            l39 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_1;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l40, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            l41 = s_i32_0;
            l42 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, l41)?;
            ops::i32_store8(vm, 0, l45, 4u32, l42)?;
            ops::i32_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            return Ok(l46);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l34, 0i64, host)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
            l48 = 1114376i64;
            l49 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_1;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l50, host)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l47, 16u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l34, 4u32)?;
                    s_i32_0 = ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                }
            }
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            l51 = s_i32_0;
            l52 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l53, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l53, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l53, 32u32, 8223684401619148857i64)?;
            ops::i64_store(vm, 0, l53, 40u32, 8102931695413780837i64)?;
            ops::i32_store8(vm, 0, l53, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l53, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l53, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l53, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l53, host)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, l51)?;
            ops::i32_store8(vm, 0, l55, 4u32, l52)?;
            ops::i32_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            return Ok(l56);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l57 = s_i32_0;
    l58 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
    l59 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, l57)?;
    ops::i32_store8(vm, 0, l60, 4u32, l58)?;
    ops::i32_store(vm, 0, l60, 8u32, l59)?;
    l61 = l60;
    return Ok(l61);
    }

    #[inline(never)]
    pub fn f_16bd58876bd1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 4u32, l4)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_ge_u(l8, 4096i64) != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l9 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(l8, l9), host)?;
    l10 = s_i32_0;
    l11 = l0;
    l12 = 0i32;
    l13 = 0i32;
    l14 = 0i32;
    l15 = 0i32;
    l16 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l17 = s_i32_0;
    l18 = 0i32;
    l19 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, l8)) != 0 {
                break 'blk_3;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l19, s_i32_2, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l20, host)?;
            l21 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l21, 255i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                    l22 = ops::i64_add(l19, 1i64);
                    'blk_6: {
                        if ops::i64_lt_u(l22, l8) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l22, s_i32_2, host)?;
                            l23 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l23, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l23, host)?;
                            l17 = s_i32_0;
                            l18 = 1i32;
                            l19 = ops::i64_add(l22, 1i64);
                        } else {
                            l17 = 255i32;
                            l18 = 1i32;
                            l19 = l22;
                        }
                    }
                    continue 'blk_4;
                } else {
                }
            }
            'blk_7: {
                if l12 != 0 {
                    'blk_8: {
                        if ops::i32_eq(l21, l13) != 0 {
                            l12 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            'blk_9: {
                                if ops::i32_eq(l21, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l20, host)?;
                                    l24 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l24, host)?;
                                    'blk_11: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l11, l24, host)?;
                                            l25 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    l26 = l25;
                                                    return Ok(l26);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l25, 8u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, s_i32_1, host)?;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l17 = s_i32_0;
                                                    l18 = 1i32;
                                                    l19 = ops::i64_add(l19, 1i64);
                                                    continue 'blk_4;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        }
                    }
                    l17 = l21;
                    l18 = 1i32;
                    l19 = ops::i64_add(l19, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_15: {
                if l14 != 0 {
                    'blk_16: {
                        if ops::i32_eq(l21, 271i32) != 0 {
                            l14 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            'blk_17: {
                                if ops::i32_eq(l21, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l20, host)?;
                                    l27 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l27, host)?;
                                    'blk_19: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l11, l27, host)?;
                                            l28 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    l29 = l28;
                                                    return Ok(l29);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                            'blk_21: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l28, 8u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, s_i32_1, host)?;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l17 = s_i32_0;
                                                    l18 = 1i32;
                                                    l19 = ops::i64_add(l19, 1i64);
                                                    continue 'blk_4;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        }
                    }
                    l17 = l21;
                    l18 = 1i32;
                    l19 = ops::i64_add(l19, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_23: {
                if l15 != 0 {
                    'blk_24: {
                        if ops::i32_eq(l21, 261i32) != 0 {
                            l15 = 0i32;
                            l16 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        } else {
                            'blk_25: {
                                if ops::i32_eqz(l16) != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                    'blk_26: {
                                        if ops::i32_eq(l21, s_i32_1) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l20, host)?;
                                    l30 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l30, host)?;
                                    'blk_28: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            'blk_29: {
                                                if ops::i32_eqz(l18) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_30: {
                                                        if ops::i32_ne(l17, 616i32) != 0 {
                                                            s_i32_0 = ops::i32_ne(l17, 640i32);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l31 = s_i32_0;
                                    'blk_31: {
                                        if l31 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l11, l30, host)?;
                                            l32 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                            'blk_32: {
                                                if s_i32_0 != 0 {
                                                    l33 = l32;
                                                    return Ok(l33);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                            'blk_33: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_34: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l32, 8u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, s_i32_1, host)?;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l17 = s_i32_0;
                                                    vm.deduct_1(host)?;
                                                    l18 = 1i32;
                                                    l19 = ops::i64_add(l19, 1i64);
                                                    continue 'blk_4;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        }
                    }
                    l17 = l21;
                    vm.deduct_1(host)?;
                    l18 = 1i32;
                    l19 = ops::i64_add(l19, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_35: {
                if ops::i32_eq(l21, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l21, 247i32);
                }
            }
            'blk_36: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    l13 = 248i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                } else {
                    'blk_37: {
                        if ops::i32_eq(l21, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l21, 250i32);
                        }
                    }
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l12 = 1i32;
                            l13 = 251i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        } else {
                            'blk_39: {
                                if ops::i32_eq(l21, 270i32) != 0 {
                                    l14 = 1i32;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                                } else {
                                    'blk_40: {
                                        if ops::i32_eq(l21, 260i32) != 0 {
                                            l15 = 1i32;
                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l19, 1i64), s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                            l34 = s_i32_0;
                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l19, 2i64), s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                            l35 = s_i32_0;
                                            'blk_41: {
                                                if ops::i32_eq(l34, 640i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_42: {
                                                        if ops::i32_eq(l34, 262i32) != 0 {
                                                            s_i32_0 = ops::i32_eq(l35, 640i32);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                            l16 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                            'blk_43: {
                                                if ops::i32_eq(l21, s_i32_1) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_44: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l20, host)?;
                                                    l36 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l36, host)?;
                                                    'blk_45: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            'blk_46: {
                                                                if ops::i32_eqz(l18) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_47: {
                                                                        if ops::i32_ne(l17, 616i32) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l17, host)?;
                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    l37 = s_i32_0;
                                                    'blk_48: {
                                                        if l37 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l11, l36, host)?;
                                                            l38 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                                                            l11 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                                            'blk_49: {
                                                                if s_i32_0 != 0 {
                                                                    l39 = l38;
                                                                    vm.deduct_1(host)?;
                                                                    return Ok(l39);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                                                            vm.deduct_1(host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                                            'blk_50: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                                                                    l40 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l40, host)?;
                                                                    'blk_51: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l40, host)?;
                                                                        }
                                                                    }
                                                                    'blk_52: {
                                                                        if s_i32_0 != 0 {
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, l40, host)?;
                                                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                            l17 = s_i32_0;
                                                                            l18 = 1i32;
                                                                            l19 = ops::i64_add(l19, 1i64);
                                                                            continue 'blk_4;
                                                                        } else {
                                                                        }
                                                                    }
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l17 = l21;
            l18 = 1i32;
            l19 = ops::i64_add(l19, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l41 = l11;
    l42 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l10, host)?;
    l43 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, l41)?;
    ops::i32_store8(vm, 0, l44, 4u32, l42)?;
    ops::i32_store(vm, 0, l44, 8u32, l43)?;
    l45 = l44;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_989ecb741d5a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = l0;
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l2)?;
            ops::i32_store8(vm, 0, l8, 4u32, l3)?;
            ops::i32_store(vm, 0, l8, 8u32, l5)?;
            ops::i32_store(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l10 = s_i32_0;
    l11 = 1116051i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l13, host)?;
    l14 = 1114729i64;
    l15 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_1;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l16, host)?;
    l17 = 1114712i64;
    l18 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_1;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, l1, host)?;
    l20 = 1114730i64;
    l21 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l22 = s_i32_1;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l22, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            l24 = s_i32_0;
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l24)?;
            ops::i32_store8(vm, 0, l29, 4u32, l25)?;
            ops::i32_store(vm, 0, l29, 8u32, l27)?;
            ops::i32_store(vm, 0, l29, 12u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l32 = ops::i64_extend_i32_u(s_i32_0);
    'blk_3: {
        if ops::i64_lt_u(l32, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l33 = 1114112i64;
            l34 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_2;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l31, 0i64, l35, host)?;
            l36 = 1114422i64;
            l37 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_1;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l38, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l39 = 1114112i64;
                    l40 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l41 = s_i32_2;
                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l31, ops::i64_sub(l32, 1i64), l41, host)?;
                    l42 = 1114423i64;
                    l43 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l44 = s_i32_1;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l44, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            l45 = s_i32_0;
            l46 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l47 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 62i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l49, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l49, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l49, 32u32, 8318823020889251897i64)?;
            ops::i64_store(vm, 0, l49, 40u32, 7791338837391581285i64)?;
            ops::i64_store(vm, 0, l49, 48u32, 7309940812554137455i64)?;
            ops::i32_store8(vm, 0, l49, 56u32, 115i32)?;
            ops::i32_store8(vm, 0, l49, 57u32, 112i32)?;
            ops::i32_store8(vm, 0, l49, 58u32, 111i32)?;
            ops::i32_store8(vm, 0, l49, 59u32, 110i32)?;
            ops::i32_store8(vm, 0, l49, 60u32, 115i32)?;
            ops::i32_store8(vm, 0, l49, 61u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l49, host)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l45)?;
            ops::i32_store8(vm, 0, l51, 4u32, l46)?;
            ops::i32_store(vm, 0, l51, 8u32, l48)?;
            ops::i32_store(vm, 0, l51, 12u32, l50)?;
            l52 = l51;
            return Ok(l52);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_sub(l32, 2i64), host)?;
    l53 = s_i32_0;
    l54 = 1i64;
    l55 = ops::i64_sub(l32, 1i64);
    vm.deduct_1(host)?;
    l56 = 1i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l54, l55)) != 0 {
                break 'blk_6;
            }
            l57 = 1114112i64;
            l58 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l59 = s_i32_2;
            ops::i64_store(vm, 0, l59, 0u32, l57)?;
            ops::i64_store(vm, 0, l59, 8u32, l58)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l31, l54, l59, host)?;
            l60 = s_i32_0;
            'blk_8: {
                if l56 != 0 {
                    l61 = 1114424i64;
                    l62 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l63 = s_i32_1;
                    ops::i64_store(vm, 0, l63, 0u32, l61)?;
                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l60, l63, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            l64 = s_i32_0;
                            l65 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                            l67 = l66;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 61i32, host)?;
                            l68 = s_i32_0;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 45i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 45i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l68, 16u32, 8386658464824651349i64)?;
                            ops::i64_store(vm, 0, l68, 24u32, 3545212942387536997i64)?;
                            ops::i64_store(vm, 0, l68, 32u32, 8531350552740175922i64)?;
                            ops::i64_store(vm, 0, l68, 40u32, 7237124211627749989i64)?;
                            ops::i64_store(vm, 0, l68, 48u32, 8103501230877974629i64)?;
                            ops::i32_store8(vm, 0, l68, 56u32, 32i32)?;
                            ops::i32_store8(vm, 0, l68, 57u32, 108i32)?;
                            ops::i32_store8(vm, 0, l68, 58u32, 105i32)?;
                            ops::i32_store8(vm, 0, l68, 59u32, 115i32)?;
                            ops::i32_store8(vm, 0, l68, 60u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l68, host)?;
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, l64)?;
                            ops::i32_store8(vm, 0, l70, 4u32, l65)?;
                            ops::i32_store(vm, 0, l70, 8u32, l67)?;
                            ops::i32_store(vm, 0, l70, 12u32, l69)?;
                            l71 = l70;
                            return Ok(l71);
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l60, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l53, s_i32_1, host)?;
                    l56 = 0i32;
                } else {
                    l72 = 1114424i64;
                    l73 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l74 = s_i32_1;
                    ops::i64_store(vm, 0, l74, 0u32, l72)?;
                    ops::i64_store(vm, 0, l74, 8u32, l73)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l60, l74, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            l75 = s_i32_0;
                            l76 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                            l78 = l77;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 69i32, host)?;
                            l79 = s_i32_0;
                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                            ops::i32_store(vm, 0, l79, 4u32, 53i32)?;
                            ops::i32_store(vm, 0, l79, 8u32, 53i32)?;
                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l79, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l79, 24u32, 2319970853705696288i64)?;
                            ops::i64_store(vm, 0, l79, 32u32, 8031151179397358963i64)?;
                            ops::i64_store(vm, 0, l79, 40u32, 8531350552740175986i64)?;
                            ops::i64_store(vm, 0, l79, 48u32, 7237124211627749989i64)?;
                            ops::i64_store(vm, 0, l79, 56u32, 8103501230877974629i64)?;
                            ops::i32_store8(vm, 0, l79, 64u32, 32i32)?;
                            ops::i32_store8(vm, 0, l79, 65u32, 108i32)?;
                            ops::i32_store8(vm, 0, l79, 66u32, 105i32)?;
                            ops::i32_store8(vm, 0, l79, 67u32, 115i32)?;
                            ops::i32_store8(vm, 0, l79, 68u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l79, host)?;
                            l80 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, l75)?;
                            ops::i32_store8(vm, 0, l81, 4u32, l76)?;
                            ops::i32_store(vm, 0, l81, 8u32, l78)?;
                            ops::i32_store(vm, 0, l81, 12u32, l80)?;
                            l82 = l81;
                            return Ok(l82);
                        } else {
                        }
                    }
                    l56 = 1i32;
                }
            }
            l54 = ops::i64_add(l54, 1i64);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    l83 = s_i32_0;
    l84 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l53, host)?;
    l85 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l86 = s_i32_0;
    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
    l87 = l86;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l88 = s_i32_0;
    ops::i32_store(vm, 0, l88, 0u32, l83)?;
    ops::i32_store8(vm, 0, l88, 4u32, l84)?;
    ops::i32_store(vm, 0, l88, 8u32, l85)?;
    ops::i32_store(vm, 0, l88, 12u32, l87)?;
    l89 = l88;
    return Ok(l89);
    }

    #[inline(never)]
    pub fn f_73b22c86974f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l7 = s_i32_0;
    l8 = 1116051i64;
    l9 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_1;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, l10, host)?;
    s_i32_0 = l7;
    'blk_1: {
        if l1 != 0 {
            s_i32_1 = l2;
        } else {
            l11 = 1114712i64;
            l12 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_1;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_1 = l13;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if l3 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_1;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l14, l4, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
        } else {
            l15 = 1114712i64;
            l16 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_1;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, l17, host)?;
        }
    }
    'blk_3: {
        if l5 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l18, l6, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
        } else {
            l19 = 1114712i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, l21, host)?;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, s_i32_1, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
            l23 = s_i32_0;
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l23)?;
            ops::i32_store8(vm, 0, l28, 4u32, l24)?;
            ops::i32_store(vm, 0, l28, 8u32, l26)?;
            ops::i32_store(vm, 0, l28, 12u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    l31 = ops::i64_extend_i32_u(s_i32_0);
    'blk_5: {
        if ops::i64_lt_u(l31, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l32 = 1114112i64;
            l33 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_2;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l30, 0i64, l34, host)?;
            l35 = 1114422i64;
            l36 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_1;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l37, host)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l38 = 1114112i64;
                    l39 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_2;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l30, ops::i64_sub(l31, 1i64), l40, host)?;
                    l41 = 1114423i64;
                    l42 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l43 = s_i32_1;
                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l43, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
            l44 = s_i32_0;
            l45 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 55i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l48, 4u32, 39i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 39i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l48, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l48, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l48, 32u32, 7308339893509562425i64)?;
            ops::i64_store(vm, 0, l48, 40u32, 8223706451813953824i64)?;
            ops::i32_store8(vm, 0, l48, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l48, 49u32, 115i32)?;
            ops::i32_store8(vm, 0, l48, 50u32, 112i32)?;
            ops::i32_store8(vm, 0, l48, 51u32, 111i32)?;
            ops::i32_store8(vm, 0, l48, 52u32, 110i32)?;
            ops::i32_store8(vm, 0, l48, 53u32, 115i32)?;
            ops::i32_store8(vm, 0, l48, 54u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l48, host)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, l44)?;
            ops::i32_store8(vm, 0, l50, 4u32, l45)?;
            ops::i32_store(vm, 0, l50, 8u32, l47)?;
            ops::i32_store(vm, 0, l50, 12u32, l49)?;
            l51 = l50;
            return Ok(l51);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l52 = s_i32_0;
    l53 = 1i64;
    l54 = ops::i64_sub(l31, 1i64);
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l53, l54)) != 0 {
                break 'blk_8;
            }
            l55 = 1114112i64;
            l56 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_2;
            ops::i64_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l30, l53, l57, host)?;
            l58 = 1114729i64;
            l59 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l60 = s_i32_1;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l60, host)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    l61 = s_i32_0;
                    l62 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    l64 = l63;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 27i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 27i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l65, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l65, 24u32, 2321378241474151456i64)?;
                    ops::i64_store(vm, 0, l65, 32u32, 7575166089654006388i64)?;
                    ops::i32_store8(vm, 0, l65, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l65, 41u32, 101i32)?;
                    ops::i32_store8(vm, 0, l65, 42u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l65, host)?;
                    l66 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, l61)?;
                    ops::i32_store8(vm, 0, l67, 4u32, l62)?;
                    ops::i32_store(vm, 0, l67, 8u32, l64)?;
                    ops::i32_store(vm, 0, l67, 12u32, l66)?;
                    l68 = l67;
                    return Ok(l68);
                } else {
                }
            }
            l53 = ops::i64_add(l53, 1i64);
            'blk_11: {
                if ops::i64_ge_u(ops::i64_add(l53, 2i64), l54) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    l69 = s_i32_0;
                    l70 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 7310575174812004948i64)?;
                    ops::i64_store(vm, 0, l73, 24u32, 3977019458677121124i64)?;
                    ops::i64_store(vm, 0, l73, 32u32, 2334391211922715680i64)?;
                    ops::i32_store8(vm, 0, l73, 40u32, 105i32)?;
                    ops::i32_store8(vm, 0, l73, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l73, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l73, 43u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l73, host)?;
                    l74 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, l69)?;
                    ops::i32_store8(vm, 0, l75, 4u32, l70)?;
                    ops::i32_store(vm, 0, l75, 8u32, l72)?;
                    ops::i32_store(vm, 0, l75, 12u32, l74)?;
                    l76 = l75;
                    return Ok(l76);
                } else {
                }
            }
            l77 = 1114112i64;
            l78 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l79 = s_i32_2;
            ops::i64_store(vm, 0, l79, 0u32, l77)?;
            ops::i64_store(vm, 0, l79, 8u32, l78)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l30, l53, l79, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            l80 = s_i32_0;
            l81 = 1114112i64;
            l82 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l83 = s_i32_2;
            ops::i64_store(vm, 0, l83, 0u32, l81)?;
            ops::i64_store(vm, 0, l83, 8u32, l82)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l30, ops::i64_add(l53, 1i64), l83, host)?;
            l84 = s_i32_0;
            vm.deduct_1(host)?;
            l53 = ops::i64_add(l53, 2i64);
            'blk_12: {
                if ops::i64_ge_u(l53, l54) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    l85 = s_i32_0;
                    l86 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                    l88 = l87;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 58i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 42i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 42i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l89, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l89, 24u32, 8295742030033285748i64)?;
                    ops::i64_store(vm, 0, l89, 32u32, 7575182543489229429i64)?;
                    ops::i64_store(vm, 0, l89, 40u32, 3691035384780955758i64)?;
                    ops::i64_store(vm, 0, l89, 48u32, 7957702707512483897i64)?;
                    ops::i32_store8(vm, 0, l89, 56u32, 115i32)?;
                    ops::i32_store8(vm, 0, l89, 57u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l89, host)?;
                    l90 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store(vm, 0, l91, 0u32, l85)?;
                    ops::i32_store8(vm, 0, l91, 4u32, l86)?;
                    ops::i32_store(vm, 0, l91, 8u32, l88)?;
                    ops::i32_store(vm, 0, l91, 12u32, l90)?;
                    l92 = l91;
                    return Ok(l92);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l30, l53, host)?;
            l93 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l93, 8u32)?;
            l53 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l53, l54) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    l94 = s_i32_0;
                    l95 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                    ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                    l97 = l96;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 57i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                    ops::i32_store(vm, 0, l98, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l98, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l98, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l98, 24u32, 8007511653881574004i64)?;
                    ops::i64_store(vm, 0, l98, 32u32, 7955925900982577762i64)?;
                    ops::i64_store(vm, 0, l98, 40u32, 4121700967133692960i64)?;
                    ops::i64_store(vm, 0, l98, 48u32, 8317708090562933280i64)?;
                    ops::i32_store8(vm, 0, l98, 56u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l98, host)?;
                    l99 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, l94)?;
                    ops::i32_store8(vm, 0, l100, 4u32, l95)?;
                    ops::i32_store(vm, 0, l100, 8u32, l97)?;
                    ops::i32_store(vm, 0, l100, 12u32, l99)?;
                    l101 = l100;
                    return Ok(l101);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l30, l53, host)?;
            l102 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l102, 8u32)?;
            l53 = s_i64_0;
            'blk_14: {
                if ops::i64_ge_u(l53, l54) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l103 = 1114112i64;
                    l104 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l105 = s_i32_2;
                    ops::i64_store(vm, 0, l105, 0u32, l103)?;
                    ops::i64_store(vm, 0, l105, 8u32, l104)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l30, l53, l105, host)?;
                    l106 = 1114730i64;
                    l107 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l108 = s_i32_1;
                    ops::i64_store(vm, 0, l108, 0u32, l106)?;
                    ops::i64_store(vm, 0, l108, 8u32, l107)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l108, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    l109 = s_i32_0;
                    l110 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l111 = s_i32_0;
                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                    l112 = l111;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
                    l113 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                    ops::i32_store(vm, 0, l113, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l113, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l113, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l113, 24u32, 7142770793022251844i64)?;
                    ops::i64_store(vm, 0, l113, 32u32, 8367801831567617900i64)?;
                    ops::i64_store(vm, 0, l113, 40u32, 8388271400937351538i64)?;
                    ops::i32_store8(vm, 0, l113, 48u32, 101i32)?;
                    ops::i32_store8(vm, 0, l113, 49u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l113, host)?;
                    l114 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, l109)?;
                    ops::i32_store8(vm, 0, l115, 4u32, l110)?;
                    ops::i32_store(vm, 0, l115, 8u32, l112)?;
                    ops::i32_store(vm, 0, l115, 12u32, l114)?;
                    l116 = l115;
                    return Ok(l116);
                } else {
                }
            }
            l53 = ops::i64_add(l53, 1i64);
            l117 = l80;
            l118 = l84;
            s_i32_1 = ops::i32_load(vm, 0, l93, 0u32)?;
            l119 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l102, 0u32)?;
            l120 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l121 = s_i32_1;
            ops::i32_store(vm, 0, l121, 0u32, l117)?;
            ops::i32_store(vm, 0, l121, 4u32, l118)?;
            ops::i32_store(vm, 0, l121, 8u32, l119)?;
            ops::i32_store(vm, 0, l121, 12u32, l120)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l52, l121, host)?;
            'blk_16: {
                if ops::i64_lt_u(l53, l54) != 0 {
                    l122 = 1114112i64;
                    l123 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l124 = s_i32_2;
                    ops::i64_store(vm, 0, l124, 0u32, l122)?;
                    ops::i64_store(vm, 0, l124, 8u32, l123)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l30, l53, l124, host)?;
                    l125 = 1114424i64;
                    l126 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l127 = s_i32_1;
                    ops::i64_store(vm, 0, l127, 0u32, l125)?;
                    ops::i64_store(vm, 0, l127, 8u32, l126)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l127, host)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                            l128 = s_i32_0;
                            l129 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l130 = s_i32_0;
                            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                            l131 = l130;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
                            l132 = s_i32_0;
                            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
                            ops::i32_store(vm, 0, l132, 4u32, 36i32)?;
                            ops::i32_store(vm, 0, l132, 8u32, 36i32)?;
                            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l132, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l132, 24u32, 2319970853705696288i64)?;
                            ops::i64_store(vm, 0, l132, 32u32, 2336916743122085218i64)?;
                            ops::i64_store(vm, 0, l132, 40u32, 7575166089654006388i64)?;
                            ops::i32_store8(vm, 0, l132, 48u32, 116i32)?;
                            ops::i32_store8(vm, 0, l132, 49u32, 101i32)?;
                            ops::i32_store8(vm, 0, l132, 50u32, 109i32)?;
                            ops::i32_store8(vm, 0, l132, 51u32, 115i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l132, host)?;
                            l133 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l134 = s_i32_0;
                            ops::i32_store(vm, 0, l134, 0u32, l128)?;
                            ops::i32_store8(vm, 0, l134, 4u32, l129)?;
                            ops::i32_store(vm, 0, l134, 8u32, l131)?;
                            ops::i32_store(vm, 0, l134, 12u32, l133)?;
                            l135 = l134;
                            return Ok(l135);
                        } else {
                        }
                    }
                    l53 = ops::i64_add(l53, 1i64);
                } else {
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l136 = s_i32_0;
    l137 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l52, host)?;
    l138 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l139 = s_i32_0;
    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
    l140 = l139;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l141 = s_i32_0;
    ops::i32_store(vm, 0, l141, 0u32, l136)?;
    ops::i32_store8(vm, 0, l141, 4u32, l137)?;
    ops::i32_store(vm, 0, l141, 8u32, l138)?;
    ops::i32_store(vm, 0, l141, 12u32, l140)?;
    l142 = l141;
    return Ok(l142);
    }

    #[inline(never)]
    pub fn f_e4005556be57(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 1114758i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l5 = 1114112i64;
    l6 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_6;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, 1i32, l4, 1i32, s_i32_4, 0i32, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            l9 = s_i32_0;
            l10 = 0i32;
            l11 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l9)?;
            ops::i32_store8(vm, 0, l13, 4u32, l10)?;
            ops::i32_store8(vm, 0, l13, 5u32, l11)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l15 = s_i32_0;
    l16 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l17 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, l15)?;
    ops::i32_store8(vm, 0, l20, 4u32, l16)?;
    ops::i32_store8(vm, 0, l20, 5u32, l17)?;
    ops::i32_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_da7c25e54a34(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = 1114696i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 1i32, l5, 1i32, l1, 1i32, l2, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = l7;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l8)?;
            ops::i32_store8(vm, 0, l13, 4u32, l9)?;
            ops::i32_store(vm, 0, l13, 8u32, l11)?;
            ops::i32_store(vm, 0, l13, 12u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l19, l18) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
            l20 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                l21 = s_i32_0;
                l22 = 1114722i64;
                l23 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l24 = s_i32_2;
                ops::i64_store(vm, 0, l24, 0u32, l22)?;
                ops::i64_store(vm, 0, l24, 8u32, l23)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l21, host)?;
                l25 = 1114112i64;
                l26 = 0i64;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l27 = s_i32_6;
                ops::i64_store(vm, 0, l27, 0u32, l25)?;
                ops::i64_store(vm, 0, l27, 8u32, l26)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l7, 1i32, l24, 1i32, s_i32_4, 0i32, l27, host)?;
                l28 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                l7 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l29 = l7;
                        l30 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l31 = s_i32_0;
                        ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                        ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                        l32 = l31;
                        s_i32_0 = ops::i32_load(vm, 0, l28, 12u32)?;
                        l33 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l34 = s_i32_0;
                        ops::i32_store(vm, 0, l34, 0u32, l29)?;
                        ops::i32_store8(vm, 0, l34, 4u32, l30)?;
                        ops::i32_store(vm, 0, l34, 8u32, l32)?;
                        ops::i32_store(vm, 0, l34, 12u32, l33)?;
                        l35 = l34;
                        return Ok(l35);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                l38 = s_i32_0;
                l39 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l39, l38) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l37, ops::i32_mul(l39, 4i32)), 0u32)?;
                        l40 = s_i32_0;
                        'blk_8: {
                            l41 = l21;
                            s_i32_1 = ops::i32_load(vm, 0, l40, 12u32)?;
                            l42 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l43 = s_i32_1;
                            ops::i32_store(vm, 0, l43, 0u32, l41)?;
                            ops::i32_store(vm, 0, l43, 4u32, l42)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l15, l43, host)?;
                        }
                        l39 = ops::i32_add(l39, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l44 = l7;
    l45 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l15, host)?;
    l46 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
    l48 = l47;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i32_store(vm, 0, l49, 0u32, l44)?;
    ops::i32_store8(vm, 0, l49, 4u32, l45)?;
    ops::i32_store(vm, 0, l49, 8u32, l46)?;
    ops::i32_store(vm, 0, l49, 12u32, l48)?;
    l50 = l49;
    return Ok(l50);
    }

    #[inline(never)]
    pub fn f_59871c6cc259_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l6 = l5;
                    l7 = 0i32;
                    l8 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, l6)?;
                    ops::i32_store8(vm, 0, l10, 4u32, l7)?;
                    ops::i32_store8(vm, 0, l10, 5u32, l8)?;
                    ops::i32_store(vm, 0, l10, 8u32, l9)?;
                    l11 = l10;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_4: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                            l12 = 1114112i64;
                            l13 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l14 = s_i32_2;
                            ops::i64_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, l14, host)?;
                            l15 = 1114698i64;
                            l16 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l17 = s_i32_1;
                            ops::i64_store(vm, 0, l17, 0u32, l15)?;
                            ops::i64_store(vm, 0, l17, 8u32, l16)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l17, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                                    l18 = 1114112i64;
                                    l19 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l20 = s_i32_2;
                                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i64, l20, host)?;
                                    l21 = 1114727i64;
                                    l22 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l23 = s_i32_1;
                                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l23, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    'blk_7: {
                        if l3 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                            l24 = 1114112i64;
                            l25 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l26 = s_i32_2;
                            ops::i64_store(vm, 0, l26, 0u32, l24)?;
                            ops::i64_store(vm, 0, l26, 8u32, l25)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i64, l26, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l2, host)?;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l27 = s_i32_0;
                    'blk_8: {
                        if l27 != 0 {
                            l28 = l5;
                            l29 = 1i32;
                            l30 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l31 = s_i32_0;
                            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                            l32 = l31;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store(vm, 0, l33, 0u32, l28)?;
                            ops::i32_store8(vm, 0, l33, 4u32, l29)?;
                            ops::i32_store8(vm, 0, l33, 5u32, l30)?;
                            ops::i32_store(vm, 0, l33, 8u32, l32)?;
                            l34 = l33;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l34));
                        } else {
                        }
                    }
                } else {
                }
            }
            'blk_9: {
                if l3 != 0 {
                    l35 = 1114698i64;
                    l36 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l37 = s_i32_1;
                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
                    let __t0 = l5;
                    let __t1 = l37;
                    let __t2 = s_i32_2;
                    let __t3 = l2;
                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3);
                } else {
                }
            }
            l38 = 1114698i64;
            l39 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l40 = s_i32_2;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
            l41 = 1114112i64;
            l42 = 0i64;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l43 = s_i32_6;
            ops::i64_store(vm, 0, l43, 0u32, l41)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l5, 1i32, l40, 1i32, s_i32_4, 0i32, l43, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            vm.deduct_1(host)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l45 = l5;
                    l46 = 0i32;
                    l47 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 12u32)?;
                    l48 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, l45)?;
                    ops::i32_store8(vm, 0, l49, 4u32, l46)?;
                    ops::i32_store8(vm, 0, l49, 5u32, l47)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
                } else {
                }
            }
            l51 = l5;
            l52 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l53 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l51)?;
            ops::i32_store8(vm, 0, l56, 4u32, l52)?;
            ops::i32_store8(vm, 0, l56, 5u32, l53)?;
            ops::i32_store(vm, 0, l56, 8u32, l55)?;
            l57 = l56;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l57));
        } else {
        }
    }
    'blk_11: {
        if l3 != 0 {
            l58 = 1114698i64;
            l59 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l60 = s_i32_1;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
            let __t4 = l0;
            let __t5 = l60;
            let __t6 = s_i32_2;
            let __t7 = l2;
            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 8usize, __t4, __t5, __t6, __t7);
        } else {
        }
    }
    l61 = 1114698i64;
    l62 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l63 = s_i32_2;
    ops::i64_store(vm, 0, l63, 0u32, l61)?;
    ops::i64_store(vm, 0, l63, 8u32, l62)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l64 = 1114112i64;
    l65 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l66 = s_i32_6;
    ops::i64_store(vm, 0, l66, 0u32, l64)?;
    ops::i64_store(vm, 0, l66, 8u32, l65)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, 1i32, l63, 1i32, s_i32_4, 0i32, l66, host)?;
    l67 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 4u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l67, 0u32)?;
            l68 = s_i32_0;
            l69 = 0i32;
            l70 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l67, 12u32)?;
            l71 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, l68)?;
            ops::i32_store8(vm, 0, l72, 4u32, l69)?;
            ops::i32_store8(vm, 0, l72, 5u32, l70)?;
            ops::i32_store(vm, 0, l72, 8u32, l71)?;
            l73 = l72;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l73));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l67, 0u32)?;
    l74 = s_i32_0;
    l75 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l76 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l77 = s_i32_0;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    l78 = l77;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l79 = s_i32_0;
    ops::i32_store(vm, 0, l79, 0u32, l74)?;
    ops::i32_store8(vm, 0, l79, 4u32, l75)?;
    ops::i32_store8(vm, 0, l79, 5u32, l76)?;
    ops::i32_store(vm, 0, l79, 8u32, l78)?;
    l80 = l79;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l80));
    }

    #[inline(never)]
    pub fn f_59871c6cc259(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_59871c6cc259_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_98a73c65b3ec(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i64 = 0i64;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i32 = 0i32;
    let mut l211: i64 = 0i64;
    let mut l212: i64 = 0i64;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
    let mut l220: i64 = 0i64;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i64 = 0i64;
    let mut l232: i64 = 0i64;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i64 = 0i64;
    let mut l238: i64 = 0i64;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l3)?;
            ops::i32_store8(vm, 0, l8, 4u32, l4)?;
            ops::i32_store8(vm, 0, l8, 5u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l11 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l12 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, s_i32_1, host)?;
    l13 = 0i64;
    l14 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            l15 = l13;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l15, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l16 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l11, l15, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l16)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i32;
                    l20 = 0i64;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l19)?;
                    ops::i32_store(vm, 0, l24, 4u32, l23)?;
                    s_i32_0 = l24;
                }
            }
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                    l26 = s_i32_0;
                    s_i32_0 = l26;
                } else {
                    l27 = 0i64;
                    l28 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                    s_i32_0 = l29;
                }
            }
            l30 = s_i32_0;
            l13 = ops::i64_add(l13, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l30, host)?;
            l31 = s_i32_0;
            l32 = 1114697i64;
            l33 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_2;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = 1114112i64;
            l36 = 0i64;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_6;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, 1i32, l34, 1i32, l31, 0i32, l37, host)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l39 = l14;
                    l40 = 0i32;
                    l41 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 12u32)?;
                    l42 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, l39)?;
                    ops::i32_store8(vm, 0, l43, 4u32, l40)?;
                    ops::i32_store8(vm, 0, l43, 5u32, l41)?;
                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                    l44 = l43;
                    return Ok(l44);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l47 = s_i32_0;
            l48 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l48, l47) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l46, ops::i32_mul(l48, 4i32)), 0u32)?;
                    l49 = s_i32_0;
                    'blk_9: {
                        s_i32_0 = ops::i32_load(vm, 0, l49, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        l50 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l50, l10, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l51 = l14;
                                l52 = 1i32;
                                l53 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l54 = s_i32_0;
                                ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                l55 = l54;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l56 = s_i32_0;
                                ops::i32_store(vm, 0, l56, 0u32, l51)?;
                                ops::i32_store8(vm, 0, l56, 4u32, l52)?;
                                ops::i32_store8(vm, 0, l56, 5u32, l53)?;
                                ops::i32_store(vm, 0, l56, 8u32, l55)?;
                                l57 = l56;
                                return Ok(l57);
                            } else {
                            }
                        }
                        l58 = 0i32;
                        l59 = 0i64;
                        'blk_11: {
                            'blk_12: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l59, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_11;
                                }
                                l60 = l59;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                'blk_13: {
                                    if ops::i64_lt_u(l60, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l61 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l60, host)?;
                                        l62 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l63 = s_i32_0;
                                        ops::i32_store8(vm, 0, l63, 0u32, l61)?;
                                        ops::i32_store(vm, 0, l63, 4u32, l62)?;
                                        s_i32_0 = l63;
                                    } else {
                                        l64 = 0i32;
                                        l65 = 0i64;
                                        l66 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l67 = s_i32_0;
                                        ops::i64_store(vm, 0, l67, 0u32, l65)?;
                                        ops::i64_store(vm, 0, l67, 8u32, l66)?;
                                        l68 = l67;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l69 = s_i32_0;
                                        ops::i32_store8(vm, 0, l69, 0u32, l64)?;
                                        ops::i32_store(vm, 0, l69, 4u32, l68)?;
                                        s_i32_0 = l69;
                                    }
                                }
                                l70 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                                'blk_14: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
                                        l71 = s_i32_0;
                                        s_i32_0 = l71;
                                    } else {
                                        break 'blk_11;
                                    }
                                }
                                l72 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l72, l50, host)?;
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        l58 = 1i32;
                                        break 'blk_11;
                                    } else {
                                    }
                                }
                                l59 = ops::i64_add(l59, 1i64);
                                continue 'blk_12;
                                break 'blk_12;
                            }
                        }
                        'blk_16: {
                            if ops::i32_eqz(l58) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l50, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l50, host)?;
                            } else {
                            }
                        }
                    }
                    l48 = ops::i32_add(l48, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            l73 = 1114697i64;
            l74 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l75 = s_i32_2;
            ops::i64_store(vm, 0, l75, 0u32, l73)?;
            ops::i64_store(vm, 0, l75, 8u32, l74)?;
            l76 = 1114112i64;
            l77 = 0i64;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l78 = s_i32_4;
            ops::i64_store(vm, 0, l78, 0u32, l76)?;
            ops::i64_store(vm, 0, l78, 8u32, l77)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, 1i32, l75, 0i32, l78, 1i32, l31, host)?;
            l79 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l80 = l14;
                    l81 = 0i32;
                    l82 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
                    l83 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, l80)?;
                    ops::i32_store8(vm, 0, l84, 4u32, l81)?;
                    ops::i32_store8(vm, 0, l84, 5u32, l82)?;
                    ops::i32_store(vm, 0, l84, 8u32, l83)?;
                    l85 = l84;
                    return Ok(l85);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
            l88 = s_i32_0;
            l89 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l89, l88) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l87, ops::i32_mul(l89, 4i32)), 0u32)?;
                    l90 = s_i32_0;
                    'blk_20: {
                        s_i32_0 = ops::i32_load(vm, 0, l90, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        l91 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l91, l10, host)?;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                l92 = l14;
                                l93 = 1i32;
                                l94 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l95 = s_i32_0;
                                ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                                ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                                l96 = l95;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l97 = s_i32_0;
                                ops::i32_store(vm, 0, l97, 0u32, l92)?;
                                ops::i32_store8(vm, 0, l97, 4u32, l93)?;
                                ops::i32_store8(vm, 0, l97, 5u32, l94)?;
                                ops::i32_store(vm, 0, l97, 8u32, l96)?;
                                l98 = l97;
                                return Ok(l98);
                            } else {
                            }
                        }
                        l99 = 0i32;
                        l100 = 0i64;
                        'blk_22: {
                            'blk_23: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l100, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_22;
                                }
                                l101 = l100;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                'blk_24: {
                                    if ops::i64_lt_u(l101, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l102 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l101, host)?;
                                        l103 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l104 = s_i32_0;
                                        ops::i32_store8(vm, 0, l104, 0u32, l102)?;
                                        ops::i32_store(vm, 0, l104, 4u32, l103)?;
                                        s_i32_0 = l104;
                                    } else {
                                        l105 = 0i32;
                                        l106 = 0i64;
                                        l107 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l108 = s_i32_0;
                                        ops::i64_store(vm, 0, l108, 0u32, l106)?;
                                        ops::i64_store(vm, 0, l108, 8u32, l107)?;
                                        l109 = l108;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l110 = s_i32_0;
                                        ops::i32_store8(vm, 0, l110, 0u32, l105)?;
                                        ops::i32_store(vm, 0, l110, 4u32, l109)?;
                                        s_i32_0 = l110;
                                    }
                                }
                                l111 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
                                'blk_25: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                                        l112 = s_i32_0;
                                        s_i32_0 = l112;
                                    } else {
                                        break 'blk_22;
                                    }
                                }
                                l113 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l113, l91, host)?;
                                'blk_26: {
                                    if s_i32_0 != 0 {
                                        l99 = 1i32;
                                        break 'blk_22;
                                    } else {
                                    }
                                }
                                l100 = ops::i64_add(l100, 1i64);
                                continue 'blk_23;
                                break 'blk_23;
                            }
                        }
                        'blk_27: {
                            if ops::i32_eqz(l99) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l91, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l91, host)?;
                            } else {
                            }
                        }
                    }
                    l89 = ops::i32_add(l89, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            l114 = 1114723i64;
            l115 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l116 = s_i32_2;
            ops::i64_store(vm, 0, l116, 0u32, l114)?;
            ops::i64_store(vm, 0, l116, 8u32, l115)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l14, l31, l116, host)?;
            l117 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l117, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l117, 4u32)?;
            vm.deduct_1(host)?;
            'blk_28: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l118 = l14;
                    l119 = 0i32;
                    l120 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l117, 12u32)?;
                    l121 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store(vm, 0, l122, 0u32, l118)?;
                    ops::i32_store8(vm, 0, l122, 4u32, l119)?;
                    ops::i32_store8(vm, 0, l122, 5u32, l120)?;
                    ops::i32_store(vm, 0, l122, 8u32, l121)?;
                    l123 = l122;
                    return Ok(l123);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l117, 8u32)?;
            l124 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
            l125 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
            l126 = s_i32_0;
            l127 = 0i32;
            'blk_29: {
                'blk_30: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l127, l126) != 0 {
                        break 'blk_29;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l125, ops::i32_mul(l127, 4i32)), 0u32)?;
                    l128 = s_i32_0;
                    'blk_31: {
                        s_i32_1 = ops::i32_load(vm, 0, l128, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l14, s_i32_1, host)?;
                        l129 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l129, 0u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l129, 4u32)?;
                        'blk_32: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l130 = l129;
                                return Ok(l130);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l129, 5u32)?;
                        'blk_33: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l128, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                l131 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l131, host)?;
                                'blk_34: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l131, host)?;
                                        l132 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
                                        l14 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l132, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
                                        'blk_35: {
                                            if s_i32_0 != 0 {
                                                l133 = l14;
                                                l134 = 0i32;
                                                l135 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l132, 8u32)?;
                                                l136 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l137 = s_i32_0;
                                                ops::i32_store(vm, 0, l137, 0u32, l133)?;
                                                ops::i32_store8(vm, 0, l137, 4u32, l134)?;
                                                ops::i32_store8(vm, 0, l137, 5u32, l135)?;
                                                ops::i32_store(vm, 0, l137, 8u32, l136)?;
                                                l138 = l137;
                                                return Ok(l138);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l132, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
                                        'blk_36: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l132, 8u32)?;
                                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_37: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l132, 8u32)?;
                                                l139 = 1114112i64;
                                                l140 = 0i64;
                                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l141 = s_i32_2;
                                                ops::i64_store(vm, 0, l141, 0u32, l139)?;
                                                ops::i64_store(vm, 0, l141, 8u32, l140)?;
                                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 0i64, l141, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                l142 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l142, l10, host)?;
                                                'blk_38: {
                                                    if s_i32_0 != 0 {
                                                        l143 = l14;
                                                        l144 = 1i32;
                                                        l145 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l146 = s_i32_0;
                                                        ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                                                        ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                                                        l147 = l146;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                        l148 = s_i32_0;
                                                        ops::i32_store(vm, 0, l148, 0u32, l143)?;
                                                        ops::i32_store8(vm, 0, l148, 4u32, l144)?;
                                                        ops::i32_store8(vm, 0, l148, 5u32, l145)?;
                                                        ops::i32_store(vm, 0, l148, 8u32, l147)?;
                                                        l149 = l148;
                                                        return Ok(l149);
                                                    } else {
                                                    }
                                                }
                                                l150 = 0i32;
                                                l151 = 0i64;
                                                'blk_39: {
                                                    'blk_40: loop {
                                                        vm.deduct_1(host)?;
                                                        s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l151, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                            break 'blk_39;
                                                        }
                                                        l152 = l151;
                                                        s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                        'blk_41: {
                                                            if ops::i64_lt_u(l152, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                l153 = 1i32;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l152, host)?;
                                                                l154 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                l155 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l155, 0u32, l153)?;
                                                                ops::i32_store(vm, 0, l155, 4u32, l154)?;
                                                                s_i32_0 = l155;
                                                            } else {
                                                                l156 = 0i32;
                                                                l157 = 0i64;
                                                                l158 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                l159 = s_i32_0;
                                                                ops::i64_store(vm, 0, l159, 0u32, l157)?;
                                                                ops::i64_store(vm, 0, l159, 8u32, l158)?;
                                                                l160 = l159;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                l161 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l161, 0u32, l156)?;
                                                                ops::i32_store(vm, 0, l161, 4u32, l160)?;
                                                                s_i32_0 = l161;
                                                            }
                                                        }
                                                        l162 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l162, 0u32)?;
                                                        'blk_42: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l162, 4u32)?;
                                                                l163 = s_i32_0;
                                                                s_i32_0 = l163;
                                                            } else {
                                                                break 'blk_39;
                                                            }
                                                        }
                                                        l164 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l164, l142, host)?;
                                                        'blk_43: {
                                                            if s_i32_0 != 0 {
                                                                l150 = 1i32;
                                                                break 'blk_39;
                                                            } else {
                                                            }
                                                        }
                                                        l151 = ops::i64_add(l151, 1i64);
                                                        continue 'blk_40;
                                                        break 'blk_40;
                                                    }
                                                }
                                                'blk_44: {
                                                    if ops::i32_eqz(l150) != 0 {
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l142, host)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l142, host)?;
                                                    } else {
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                    } else {
                                    }
                                }
                            } else {
                            }
                        }
                    }
                    l127 = ops::i32_add(l127, 1i32);
                    continue 'blk_30;
                    break 'blk_30;
                }
            }
            l165 = l31;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l166 = s_i32_1;
            ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
            ops::i32_store(vm, 0, l166, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l166, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l166, 16u32, l165)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l14, l166, host)?;
            l167 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l167, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l167, 4u32)?;
            'blk_45: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l168 = l14;
                    l169 = 0i32;
                    l170 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l167, 12u32)?;
                    l171 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l172 = s_i32_0;
                    ops::i32_store(vm, 0, l172, 0u32, l168)?;
                    ops::i32_store8(vm, 0, l172, 4u32, l169)?;
                    ops::i32_store8(vm, 0, l172, 5u32, l170)?;
                    ops::i32_store(vm, 0, l172, 8u32, l171)?;
                    l173 = l172;
                    return Ok(l173);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l167, 8u32)?;
            l174 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l174, 0u32)?;
            l175 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l174, 4u32)?;
            l176 = s_i32_0;
            l177 = 0i32;
            'blk_46: {
                'blk_47: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l177, l176) != 0 {
                        break 'blk_46;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l175, ops::i32_mul(l177, 4i32)), 0u32)?;
                    l178 = s_i32_0;
                    'blk_48: {
                        l179 = 1114722i64;
                        l180 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l181 = s_i32_2;
                        ops::i64_store(vm, 0, l181, 0u32, l179)?;
                        ops::i64_store(vm, 0, l181, 8u32, l180)?;
                        l182 = 1114112i64;
                        l183 = 0i64;
                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l184 = s_i32_4;
                        ops::i64_store(vm, 0, l184, 0u32, l182)?;
                        ops::i64_store(vm, 0, l184, 8u32, l183)?;
                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l178, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, 1i32, l181, 0i32, l184, 1i32, s_i32_6, host)?;
                        l185 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l185, 0u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l185, 4u32)?;
                        'blk_49: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l186 = l14;
                                l187 = 0i32;
                                l188 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l185, 12u32)?;
                                l189 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l190 = s_i32_0;
                                ops::i32_store(vm, 0, l190, 0u32, l186)?;
                                ops::i32_store8(vm, 0, l190, 4u32, l187)?;
                                ops::i32_store8(vm, 0, l190, 5u32, l188)?;
                                ops::i32_store(vm, 0, l190, 8u32, l189)?;
                                l191 = l190;
                                return Ok(l191);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l185, 8u32)?;
                        l192 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l192, 0u32)?;
                        l193 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l192, 4u32)?;
                        l194 = s_i32_0;
                        l195 = 0i32;
                        'blk_50: {
                            'blk_51: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l195, l194) != 0 {
                                    break 'blk_50;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l193, ops::i32_mul(l195, 4i32)), 0u32)?;
                                l196 = s_i32_0;
                                'blk_52: {
                                    s_i32_0 = ops::i32_load(vm, 0, l196, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l197 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l197, host)?;
                                    'blk_53: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l197, host)?;
                                            l198 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l198, 0u32)?;
                                            l14 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l198, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
                                            'blk_54: {
                                                if s_i32_0 != 0 {
                                                    l199 = l14;
                                                    l200 = 0i32;
                                                    l201 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                                                    l202 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l203 = s_i32_0;
                                                    ops::i32_store(vm, 0, l203, 0u32, l199)?;
                                                    ops::i32_store8(vm, 0, l203, 4u32, l200)?;
                                                    ops::i32_store8(vm, 0, l203, 5u32, l201)?;
                                                    ops::i32_store(vm, 0, l203, 8u32, l202)?;
                                                    l204 = l203;
                                                    return Ok(l204);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l198, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
                                            'blk_55: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                    'blk_56: {
                                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                                                            l205 = 1114112i64;
                                                            l206 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l207 = s_i32_2;
                                                            ops::i64_store(vm, 0, l207, 0u32, l205)?;
                                                            ops::i64_store(vm, 0, l207, 8u32, l206)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 0i64, l207, host)?;
                                                            l208 = 1114696i64;
                                                            l209 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l210 = s_i32_1;
                                                            ops::i64_store(vm, 0, l210, 0u32, l208)?;
                                                            ops::i64_store(vm, 0, l210, 8u32, l209)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l210, host)?;
                                                            'blk_57: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                                                                    l211 = 1114112i64;
                                                                    l212 = 0i64;
                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l213 = s_i32_2;
                                                                    ops::i64_store(vm, 0, l213, 0u32, l211)?;
                                                                    ops::i64_store(vm, 0, l213, 8u32, l212)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 2i64, l213, host)?;
                                                                    l214 = 1114723i64;
                                                                    l215 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l216 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l216, 0u32, l214)?;
                                                                    ops::i64_store(vm, 0, l216, 8u32, l215)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l216, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_58: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l14, l197, host)?;
                                                    l217 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l217, 0u32)?;
                                                    l14 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l217, 4u32)?;
                                                    'blk_59: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l218 = l217;
                                                            return Ok(l218);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l217, 5u32)?;
                                                    'blk_60: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                                                            l219 = 1114112i64;
                                                            l220 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l221 = s_i32_2;
                                                            ops::i64_store(vm, 0, l221, 0u32, l219)?;
                                                            ops::i64_store(vm, 0, l221, 8u32, l220)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 1i64, l221, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                            l222 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l222, l10, host)?;
                                                            'blk_61: {
                                                                if s_i32_0 != 0 {
                                                                    l223 = l14;
                                                                    l224 = 1i32;
                                                                    l225 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l226 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
                                                                    ops::i32_store(vm, 0, l226, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l226, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
                                                                    l227 = l226;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l228 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l228, 0u32, l223)?;
                                                                    ops::i32_store8(vm, 0, l228, 4u32, l224)?;
                                                                    ops::i32_store8(vm, 0, l228, 5u32, l225)?;
                                                                    ops::i32_store(vm, 0, l228, 8u32, l227)?;
                                                                    l229 = l228;
                                                                    return Ok(l229);
                                                                } else {
                                                                }
                                                            }
                                                            l230 = 0i32;
                                                            l231 = 0i64;
                                                            'blk_62: {
                                                                'blk_63: loop {
                                                                    vm.deduct_1(host)?;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l231, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                        break 'blk_62;
                                                                    }
                                                                    l232 = l231;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                                    'blk_64: {
                                                                        if ops::i64_lt_u(l232, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                            l233 = 1i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l232, host)?;
                                                                            l234 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                            l235 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l235, 0u32, l233)?;
                                                                            ops::i32_store(vm, 0, l235, 4u32, l234)?;
                                                                            s_i32_0 = l235;
                                                                        } else {
                                                                            l236 = 0i32;
                                                                            l237 = 0i64;
                                                                            l238 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                            l239 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l239, 0u32, l237)?;
                                                                            ops::i64_store(vm, 0, l239, 8u32, l238)?;
                                                                            l240 = l239;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                            l241 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l241, 0u32, l236)?;
                                                                            ops::i32_store(vm, 0, l241, 4u32, l240)?;
                                                                            s_i32_0 = l241;
                                                                        }
                                                                    }
                                                                    l242 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l242, 0u32)?;
                                                                    'blk_65: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l242, 4u32)?;
                                                                            l243 = s_i32_0;
                                                                            s_i32_0 = l243;
                                                                        } else {
                                                                            break 'blk_62;
                                                                        }
                                                                    }
                                                                    l244 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l244, l222, host)?;
                                                                    'blk_66: {
                                                                        if s_i32_0 != 0 {
                                                                            l230 = 1i32;
                                                                            break 'blk_62;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l231 = ops::i64_add(l231, 1i64);
                                                                    continue 'blk_63;
                                                                    break 'blk_63;
                                                                }
                                                            }
                                                            'blk_67: {
                                                                if ops::i32_eqz(l230) != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l222, host)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l222, host)?;
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l195 = ops::i32_add(l195, 1i32);
                                continue 'blk_51;
                                break 'blk_51;
                            }
                        }
                    }
                    l177 = ops::i32_add(l177, 1i32);
                    continue 'blk_47;
                    break 'blk_47;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l245 = l14;
    l246 = 1i32;
    l247 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l248 = s_i32_0;
    ops::i32_store(vm, 0, l248, 0u32, ops::i32_add(l248, 16i32))?;
    ops::i32_store(vm, 0, l248, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l248, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l248, 12u32, 1i32)?;
    l249 = l248;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l250 = s_i32_0;
    ops::i32_store(vm, 0, l250, 0u32, l245)?;
    ops::i32_store8(vm, 0, l250, 4u32, l246)?;
    ops::i32_store8(vm, 0, l250, 5u32, l247)?;
    ops::i32_store(vm, 0, l250, 8u32, l249)?;
    l251 = l250;
    return Ok(l251);
    }

    #[inline(never)]
    pub fn f_ef0210c05b15(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
    let mut l191: i32 = 0i32;
    let mut l192: i64 = 0i64;
    let mut l193: i64 = 0i64;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i64 = 0i64;
    let mut l221: i64 = 0i64;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l3, host)?;
    l5 = 0i64;
    l6 = l0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            l7 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    l12 = 0i64;
                    l13 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l11)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    s_i32_0 = l16;
                }
            }
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                    l18 = s_i32_0;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i64;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    s_i32_0 = l21;
                }
            }
            l22 = s_i32_0;
            l5 = ops::i64_add(l5, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l22, host)?;
            l23 = s_i32_0;
            l24 = 1114697i64;
            l25 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l26 = s_i32_2;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = 1114112i64;
            l28 = 0i64;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l29 = s_i32_6;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, l26, 1i32, l23, 0i32, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l31 = l6;
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 12u32)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l36, 4u32, l32)?;
                    ops::i32_store(vm, 0, l36, 8u32, l34)?;
                    ops::i32_store(vm, 0, l36, 12u32, l35)?;
                    l37 = l36;
                    return Ok(l37);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
            l40 = s_i32_0;
            l41 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l41, l40) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l39, ops::i32_mul(l41, 4i32)), 0u32)?;
                    l42 = s_i32_0;
                    'blk_8: {
                        s_i32_0 = ops::i32_load(vm, 0, l42, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        l43 = s_i32_0;
                        l44 = 0i32;
                        l45 = 0i64;
                        'blk_9: {
                            'blk_10: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l45, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_9;
                                }
                                l46 = l45;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                'blk_11: {
                                    if ops::i64_lt_u(l46, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l47 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l46, host)?;
                                        l48 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l49 = s_i32_0;
                                        ops::i32_store8(vm, 0, l49, 0u32, l47)?;
                                        ops::i32_store(vm, 0, l49, 4u32, l48)?;
                                        s_i32_0 = l49;
                                    } else {
                                        l50 = 0i32;
                                        l51 = 0i64;
                                        l52 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l53 = s_i32_0;
                                        ops::i64_store(vm, 0, l53, 0u32, l51)?;
                                        ops::i64_store(vm, 0, l53, 8u32, l52)?;
                                        l54 = l53;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l55 = s_i32_0;
                                        ops::i32_store8(vm, 0, l55, 0u32, l50)?;
                                        ops::i32_store(vm, 0, l55, 4u32, l54)?;
                                        s_i32_0 = l55;
                                    }
                                }
                                l56 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
                                        l57 = s_i32_0;
                                        s_i32_0 = l57;
                                    } else {
                                        break 'blk_9;
                                    }
                                }
                                l58 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l58, l43, host)?;
                                'blk_13: {
                                    if s_i32_0 != 0 {
                                        l44 = 1i32;
                                        break 'blk_9;
                                    } else {
                                    }
                                }
                                l45 = ops::i64_add(l45, 1i64);
                                continue 'blk_10;
                                break 'blk_10;
                            }
                        }
                        'blk_14: {
                            if ops::i32_eqz(l44) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l43, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l43, host)?;
                            } else {
                            }
                        }
                    }
                    l41 = ops::i32_add(l41, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l59 = 1114697i64;
            l60 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l61 = s_i32_2;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            l62 = 1114112i64;
            l63 = 0i64;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l64 = s_i32_4;
            ops::i64_store(vm, 0, l64, 0u32, l62)?;
            ops::i64_store(vm, 0, l64, 8u32, l63)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, l61, 0i32, l64, 1i32, l23, host)?;
            l65 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l65, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l66 = l6;
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = ops::i32_load(vm, 0, l65, 12u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, l66)?;
                    ops::i32_store8(vm, 0, l71, 4u32, l67)?;
                    ops::i32_store(vm, 0, l71, 8u32, l69)?;
                    ops::i32_store(vm, 0, l71, 12u32, l70)?;
                    l72 = l71;
                    return Ok(l72);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
            vm.deduct_1(host)?;
            l73 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
            l74 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
            l75 = s_i32_0;
            l76 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l76, l75) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l74, ops::i32_mul(l76, 4i32)), 0u32)?;
                    l77 = s_i32_0;
                    'blk_18: {
                        s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        l78 = s_i32_0;
                        l79 = 0i32;
                        l80 = 0i64;
                        'blk_19: {
                            'blk_20: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l80, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_19;
                                }
                                l81 = l80;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                'blk_21: {
                                    if ops::i64_lt_u(l81, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l82 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l81, host)?;
                                        l83 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l84 = s_i32_0;
                                        ops::i32_store8(vm, 0, l84, 0u32, l82)?;
                                        ops::i32_store(vm, 0, l84, 4u32, l83)?;
                                        s_i32_0 = l84;
                                    } else {
                                        l85 = 0i32;
                                        l86 = 0i64;
                                        l87 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l88 = s_i32_0;
                                        ops::i64_store(vm, 0, l88, 0u32, l86)?;
                                        ops::i64_store(vm, 0, l88, 8u32, l87)?;
                                        l89 = l88;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l90 = s_i32_0;
                                        ops::i32_store8(vm, 0, l90, 0u32, l85)?;
                                        ops::i32_store(vm, 0, l90, 4u32, l89)?;
                                        s_i32_0 = l90;
                                    }
                                }
                                l91 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
                                'blk_22: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                                        l92 = s_i32_0;
                                        s_i32_0 = l92;
                                    } else {
                                        break 'blk_19;
                                    }
                                }
                                l93 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l93, l78, host)?;
                                'blk_23: {
                                    if s_i32_0 != 0 {
                                        l79 = 1i32;
                                        break 'blk_19;
                                    } else {
                                    }
                                }
                                l80 = ops::i64_add(l80, 1i64);
                                continue 'blk_20;
                                break 'blk_20;
                            }
                        }
                        'blk_24: {
                            if ops::i32_eqz(l79) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l78, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l78, host)?;
                            } else {
                            }
                        }
                    }
                    l76 = ops::i32_add(l76, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            l94 = 1114723i64;
            l95 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l96 = s_i32_2;
            ops::i64_store(vm, 0, l96, 0u32, l94)?;
            ops::i64_store(vm, 0, l96, 8u32, l95)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l6, l23, l96, host)?;
            l97 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
            'blk_25: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l98 = l6;
                    l99 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    l101 = l100;
                    s_i32_0 = ops::i32_load(vm, 0, l97, 12u32)?;
                    l102 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, l98)?;
                    ops::i32_store8(vm, 0, l103, 4u32, l99)?;
                    ops::i32_store(vm, 0, l103, 8u32, l101)?;
                    ops::i32_store(vm, 0, l103, 12u32, l102)?;
                    l104 = l103;
                    return Ok(l104);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
            l105 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
            l106 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l105, 4u32)?;
            l107 = s_i32_0;
            l108 = 0i32;
            'blk_26: {
                'blk_27: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l108, l107) != 0 {
                        break 'blk_26;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l106, ops::i32_mul(l108, 4i32)), 0u32)?;
                    l109 = s_i32_0;
                    'blk_28: {
                        s_i32_1 = ops::i32_load(vm, 0, l109, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l6, s_i32_1, host)?;
                        l110 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l110, 0u32)?;
                        l6 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l110, 4u32)?;
                        'blk_29: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l111 = l6;
                                l112 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l113 = s_i32_0;
                                ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                l114 = l113;
                                s_i32_0 = ops::i32_load(vm, 0, l110, 8u32)?;
                                l115 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l116 = s_i32_0;
                                ops::i32_store(vm, 0, l116, 0u32, l111)?;
                                ops::i32_store8(vm, 0, l116, 4u32, l112)?;
                                ops::i32_store(vm, 0, l116, 8u32, l114)?;
                                ops::i32_store(vm, 0, l116, 12u32, l115)?;
                                l117 = l116;
                                return Ok(l117);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l110, 5u32)?;
                        'blk_30: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l109, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                l118 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l118, host)?;
                                'blk_31: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l6, l118, host)?;
                                        l119 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l119, 0u32)?;
                                        l6 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l119, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                                        'blk_32: {
                                            if s_i32_0 != 0 {
                                                l120 = l6;
                                                l121 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l122 = s_i32_0;
                                                ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                                                ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                                                l123 = l122;
                                                s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
                                                l124 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l125 = s_i32_0;
                                                ops::i32_store(vm, 0, l125, 0u32, l120)?;
                                                ops::i32_store8(vm, 0, l125, 4u32, l121)?;
                                                ops::i32_store(vm, 0, l125, 8u32, l123)?;
                                                ops::i32_store(vm, 0, l125, 12u32, l124)?;
                                                l126 = l125;
                                                return Ok(l126);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l119, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                                        'blk_33: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
                                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_34: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
                                                l127 = 1114112i64;
                                                l128 = 0i64;
                                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l129 = s_i32_2;
                                                ops::i64_store(vm, 0, l129, 0u32, l127)?;
                                                ops::i64_store(vm, 0, l129, 8u32, l128)?;
                                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 0i64, l129, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                l130 = s_i32_0;
                                                l131 = 0i32;
                                                l132 = 0i64;
                                                'blk_35: {
                                                    'blk_36: loop {
                                                        vm.deduct_1(host)?;
                                                        s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l132, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                            break 'blk_35;
                                                        }
                                                        l133 = l132;
                                                        s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                        'blk_37: {
                                                            if ops::i64_lt_u(l133, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                l134 = 1i32;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l133, host)?;
                                                                l135 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                l136 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l136, 0u32, l134)?;
                                                                ops::i32_store(vm, 0, l136, 4u32, l135)?;
                                                                s_i32_0 = l136;
                                                            } else {
                                                                l137 = 0i32;
                                                                l138 = 0i64;
                                                                l139 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l140 = s_i32_0;
                                                                ops::i64_store(vm, 0, l140, 0u32, l138)?;
                                                                ops::i64_store(vm, 0, l140, 8u32, l139)?;
                                                                l141 = l140;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                l142 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l142, 0u32, l137)?;
                                                                ops::i32_store(vm, 0, l142, 4u32, l141)?;
                                                                s_i32_0 = l142;
                                                            }
                                                        }
                                                        l143 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l143, 0u32)?;
                                                        'blk_38: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l143, 4u32)?;
                                                                l144 = s_i32_0;
                                                                s_i32_0 = l144;
                                                            } else {
                                                                break 'blk_35;
                                                            }
                                                        }
                                                        l145 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l145, l130, host)?;
                                                        'blk_39: {
                                                            if s_i32_0 != 0 {
                                                                l131 = 1i32;
                                                                break 'blk_35;
                                                            } else {
                                                            }
                                                        }
                                                        l132 = ops::i64_add(l132, 1i64);
                                                        continue 'blk_36;
                                                        break 'blk_36;
                                                    }
                                                }
                                                'blk_40: {
                                                    if ops::i32_eqz(l131) != 0 {
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l130, host)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l130, host)?;
                                                    } else {
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                    } else {
                                    }
                                }
                            } else {
                            }
                        }
                    }
                    l108 = ops::i32_add(l108, 1i32);
                    continue 'blk_27;
                    break 'blk_27;
                }
            }
            l146 = l23;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l147 = s_i32_1;
            ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
            ops::i32_store(vm, 0, l147, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l147, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l147, 16u32, l146)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l6, l147, host)?;
            l148 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l148, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l148, 4u32)?;
            'blk_41: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l149 = l6;
                    l150 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l151 = s_i32_0;
                    ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
                    ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
                    l152 = l151;
                    s_i32_0 = ops::i32_load(vm, 0, l148, 12u32)?;
                    l153 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l154 = s_i32_0;
                    ops::i32_store(vm, 0, l154, 0u32, l149)?;
                    ops::i32_store8(vm, 0, l154, 4u32, l150)?;
                    ops::i32_store(vm, 0, l154, 8u32, l152)?;
                    ops::i32_store(vm, 0, l154, 12u32, l153)?;
                    l155 = l154;
                    return Ok(l155);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l148, 8u32)?;
            l156 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l156, 0u32)?;
            l157 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l156, 4u32)?;
            l158 = s_i32_0;
            l159 = 0i32;
            'blk_42: {
                'blk_43: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l159, l158) != 0 {
                        break 'blk_42;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l157, ops::i32_mul(l159, 4i32)), 0u32)?;
                    l160 = s_i32_0;
                    'blk_44: {
                        l161 = 1114722i64;
                        l162 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l163 = s_i32_2;
                        ops::i64_store(vm, 0, l163, 0u32, l161)?;
                        ops::i64_store(vm, 0, l163, 8u32, l162)?;
                        l164 = 1114112i64;
                        l165 = 0i64;
                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l166 = s_i32_4;
                        ops::i64_store(vm, 0, l166, 0u32, l164)?;
                        ops::i64_store(vm, 0, l166, 8u32, l165)?;
                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l160, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, l163, 0i32, l166, 1i32, s_i32_6, host)?;
                        l167 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l167, 0u32)?;
                        l6 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l167, 4u32)?;
                        'blk_45: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l168 = l6;
                                l169 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l170 = s_i32_0;
                                ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                                ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                                l171 = l170;
                                s_i32_0 = ops::i32_load(vm, 0, l167, 12u32)?;
                                l172 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l173 = s_i32_0;
                                ops::i32_store(vm, 0, l173, 0u32, l168)?;
                                ops::i32_store8(vm, 0, l173, 4u32, l169)?;
                                ops::i32_store(vm, 0, l173, 8u32, l171)?;
                                ops::i32_store(vm, 0, l173, 12u32, l172)?;
                                l174 = l173;
                                return Ok(l174);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l167, 8u32)?;
                        l175 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l175, 0u32)?;
                        l176 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l175, 4u32)?;
                        l177 = s_i32_0;
                        l178 = 0i32;
                        'blk_46: {
                            'blk_47: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l178, l177) != 0 {
                                    break 'blk_46;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l176, ops::i32_mul(l178, 4i32)), 0u32)?;
                                l179 = s_i32_0;
                                'blk_48: {
                                    s_i32_0 = ops::i32_load(vm, 0, l179, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                    l180 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l180, host)?;
                                    'blk_49: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l6, l180, host)?;
                                            l181 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l181, 0u32)?;
                                            l6 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                                            'blk_50: {
                                                if s_i32_0 != 0 {
                                                    l182 = l6;
                                                    l183 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l184 = s_i32_0;
                                                    ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                                                    ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                                                    l185 = l184;
                                                    s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                    l186 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l187 = s_i32_0;
                                                    ops::i32_store(vm, 0, l187, 0u32, l182)?;
                                                    ops::i32_store8(vm, 0, l187, 4u32, l183)?;
                                                    ops::i32_store(vm, 0, l187, 8u32, l185)?;
                                                    ops::i32_store(vm, 0, l187, 12u32, l186)?;
                                                    l188 = l187;
                                                    return Ok(l188);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                                            'blk_51: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                    'blk_52: {
                                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                            l189 = 1114112i64;
                                                            l190 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l191 = s_i32_2;
                                                            ops::i64_store(vm, 0, l191, 0u32, l189)?;
                                                            ops::i64_store(vm, 0, l191, 8u32, l190)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 0i64, l191, host)?;
                                                            l192 = 1114696i64;
                                                            l193 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l194 = s_i32_1;
                                                            ops::i64_store(vm, 0, l194, 0u32, l192)?;
                                                            ops::i64_store(vm, 0, l194, 8u32, l193)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l194, host)?;
                                                            'blk_53: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                                    l195 = 1114112i64;
                                                                    l196 = 0i64;
                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l197 = s_i32_2;
                                                                    ops::i64_store(vm, 0, l197, 0u32, l195)?;
                                                                    ops::i64_store(vm, 0, l197, 8u32, l196)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i64, l197, host)?;
                                                                    l198 = 1114723i64;
                                                                    l199 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l200 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l200, 0u32, l198)?;
                                                                    ops::i64_store(vm, 0, l200, 8u32, l199)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l200, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_54: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l6, l180, host)?;
                                                    l201 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l201, 0u32)?;
                                                    l6 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l201, 4u32)?;
                                                    'blk_55: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l202 = l6;
                                                            l203 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l204 = s_i32_0;
                                                            ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
                                                            ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
                                                            l205 = l204;
                                                            s_i32_0 = ops::i32_load(vm, 0, l201, 8u32)?;
                                                            l206 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l207 = s_i32_0;
                                                            ops::i32_store(vm, 0, l207, 0u32, l202)?;
                                                            ops::i32_store8(vm, 0, l207, 4u32, l203)?;
                                                            ops::i32_store(vm, 0, l207, 8u32, l205)?;
                                                            ops::i32_store(vm, 0, l207, 12u32, l206)?;
                                                            l208 = l207;
                                                            return Ok(l208);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l201, 5u32)?;
                                                    'blk_56: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                            l209 = 1114112i64;
                                                            l210 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l211 = s_i32_2;
                                                            ops::i64_store(vm, 0, l211, 0u32, l209)?;
                                                            ops::i64_store(vm, 0, l211, 8u32, l210)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i64, l211, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                            l212 = s_i32_0;
                                                            l213 = 0i32;
                                                            l214 = 0i64;
                                                            'blk_57: {
                                                                'blk_58: loop {
                                                                    vm.deduct_1(host)?;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l214, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                        break 'blk_57;
                                                                    }
                                                                    l215 = l214;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                                    'blk_59: {
                                                                        if ops::i64_lt_u(l215, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                            l216 = 1i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l215, host)?;
                                                                            l217 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                            l218 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l218, 0u32, l216)?;
                                                                            ops::i32_store(vm, 0, l218, 4u32, l217)?;
                                                                            s_i32_0 = l218;
                                                                        } else {
                                                                            l219 = 0i32;
                                                                            l220 = 0i64;
                                                                            l221 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                            l222 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l222, 0u32, l220)?;
                                                                            ops::i64_store(vm, 0, l222, 8u32, l221)?;
                                                                            l223 = l222;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                            l224 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l224, 0u32, l219)?;
                                                                            ops::i32_store(vm, 0, l224, 4u32, l223)?;
                                                                            s_i32_0 = l224;
                                                                        }
                                                                    }
                                                                    l225 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l225, 0u32)?;
                                                                    'blk_60: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l225, 4u32)?;
                                                                            l226 = s_i32_0;
                                                                            s_i32_0 = l226;
                                                                        } else {
                                                                            break 'blk_57;
                                                                        }
                                                                    }
                                                                    l227 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l227, l212, host)?;
                                                                    'blk_61: {
                                                                        if s_i32_0 != 0 {
                                                                            l213 = 1i32;
                                                                            break 'blk_57;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l214 = ops::i64_add(l214, 1i64);
                                                                    continue 'blk_58;
                                                                    break 'blk_58;
                                                                }
                                                            }
                                                            'blk_62: {
                                                                if ops::i32_eqz(l213) != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l212, host)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l212, host)?;
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l178 = ops::i32_add(l178, 1i32);
                                continue 'blk_47;
                                break 'blk_47;
                            }
                        }
                    }
                    l159 = ops::i32_add(l159, 1i32);
                    continue 'blk_43;
                    break 'blk_43;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l228 = l6;
    l229 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l4, host)?;
    l230 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l231 = s_i32_0;
    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
    l232 = l231;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l233 = s_i32_0;
    ops::i32_store(vm, 0, l233, 0u32, l228)?;
    ops::i32_store8(vm, 0, l233, 4u32, l229)?;
    ops::i32_store(vm, 0, l233, 8u32, l230)?;
    ops::i32_store(vm, 0, l233, 12u32, l232)?;
    l234 = l233;
    return Ok(l234);
    }

    #[inline(never)]
    pub fn f_4a9140831400_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l1));
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l2 = 1i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l2));
        } else {
        }
    }
    let __t0 = l0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_4a9140831400(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4a9140831400_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0e29d9c9aef6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l3, 2192i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_3: {
                if ops::i32_eq(l3, 2221i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l3, 2203i32);
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            return Ok(l4);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l3, 2217i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_6: {
                if ops::i32_eq(l3, 2223i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l3, 2224i32);
                }
            }
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            return Ok(l5);
        } else {
        }
    }
    'blk_8: {
        if ops::i32_eq(l3, 2230i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_9: {
                if ops::i32_eq(l3, 2199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l3, 2200i32);
                }
            }
        }
    }
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_bbddbcb13af0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l2, ops::i32_mul(l4, 4i32)), 0u32)?;
            l5 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l5, host)?;
                l6 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                'blk_4: {
                    if ops::i32_ne(l6, s_i32_1) != 0 {
                        'blk_5: {
                            if ops::i32_ge_u(l6, 647i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l6, 1928i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l7 = 1i32;
                        return Ok(l7);
                    } else {
                    }
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = 0i32;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_8d15cf5738bb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = 1114723i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    l8 = 1114683i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    l12 = 1114726i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 16u32, l7)?;
    ops::i32_store(vm, 0, l16, 20u32, l11)?;
    ops::i32_store(vm, 0, l16, 24u32, l15)?;
    l17 = l16;
    l18 = l17;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, l22, host)?;
                l23 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l24 = l3;
                        l25 = 2i32;
                        s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                        l26 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l27 = s_i32_0;
                        ops::i32_store(vm, 0, l27, 0u32, l24)?;
                        ops::i32_store8(vm, 0, l27, 4u32, l25)?;
                        ops::i32_store(vm, 0, l27, 8u32, l26)?;
                        l28 = l27;
                        return Ok(l28);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
                l29 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                l31 = s_i32_0;
                l32 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l32, l31) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
                        l33 = s_i32_0;
                        'blk_7: {
                            s_i32_1 = ops::i32_load(vm, 0, l33, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, s_i32_1, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l35 = l3;
                                    l36 = 2i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                    l37 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store(vm, 0, l38, 0u32, l35)?;
                                    ops::i32_store8(vm, 0, l38, 4u32, l36)?;
                                    ops::i32_store(vm, 0, l38, 8u32, l37)?;
                                    l39 = l38;
                                    return Ok(l39);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 5u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l40 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l40, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l40, host)?;
                                            l41 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                                            l3 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    l42 = l41;
                                                    return Ok(l42);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    'blk_13: {
                                                        if ops::i32_eqz(l2) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_7;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_1 = ops::i32_load(vm, 0, l41, 8u32)?;
                                                    l43 = l40;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                                    l44 = s_i32_2;
                                                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                                    ops::i32_store(vm, 0, l44, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l44, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l44, 16u32, l43)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, s_i32_1, l44, host)?;
                                                    l45 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                                                    l3 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            l46 = l45;
                                                            return Ok(l46);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            l47 = l3;
                                                            l48 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                                                            l49 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l50 = s_i32_0;
                                                            ops::i32_store(vm, 0, l50, 0u32, l47)?;
                                                            ops::i32_store8(vm, 0, l50, 4u32, l48)?;
                                                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                                                            l51 = l50;
                                                            return Ok(l51);
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l32 = ops::i32_add(l32, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l52 = l3;
    l53 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l54 = s_i32_0;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    l55 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, l52)?;
    ops::i32_store8(vm, 0, l56, 4u32, l53)?;
    ops::i32_store(vm, 0, l56, 8u32, l55)?;
    l57 = l56;
    return Ok(l57);
    }

}
