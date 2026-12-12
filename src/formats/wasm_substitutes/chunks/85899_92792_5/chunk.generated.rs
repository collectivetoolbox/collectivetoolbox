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

//! Generated native Rust WebAssembly substitute chunk `85899_92792_5`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_17ddec6de034_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l301: i64 = 0i64;
    let mut l302: i64 = 0i64;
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
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i64 = 0i64;
    let mut l329: i64 = 0i64;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i64 = 0i64;
    let mut l344: i64 = 0i64;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i64 = 0i64;
    let mut l355: i64 = 0i64;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i64 = 0i64;
    let mut l369: i64 = 0i64;
    let mut l370: i64 = 0i64;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i64 = 0i64;
    let mut l376: i64 = 0i64;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut l379: i32 = 0i32;
    let mut l380: i32 = 0i32;
    let mut l381: i64 = 0i64;
    let mut l382: i64 = 0i64;
    let mut l383: i32 = 0i32;
    let mut l384: i32 = 0i32;
    let mut l385: i32 = 0i32;
    let mut l386: i32 = 0i32;
    let mut l387: i64 = 0i64;
    let mut l388: i64 = 0i64;
    let mut l389: i32 = 0i32;
    let mut l390: i32 = 0i32;
    let mut l391: i32 = 0i32;
    let mut l392: i32 = 0i32;
    let mut l393: i64 = 0i64;
    let mut l394: i64 = 0i64;
    let mut l395: i32 = 0i32;
    let mut l396: i32 = 0i32;
    let mut l397: i32 = 0i32;
    let mut l398: i64 = 0i64;
    let mut l399: i64 = 0i64;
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
    let mut l456: i64 = 0i64;
    let mut l457: i64 = 0i64;
    let mut l458: i32 = 0i32;
    let mut l459: i32 = 0i32;
    let mut l460: i32 = 0i32;
    let mut l461: i64 = 0i64;
    let mut l462: i64 = 0i64;
    let mut l463: i32 = 0i32;
    let mut l464: i32 = 0i32;
    let mut l465: i32 = 0i32;
    let mut l466: i32 = 0i32;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i32 = 0i32;
    let mut l471: i64 = 0i64;
    let mut l472: i64 = 0i64;
    let mut l473: i32 = 0i32;
    let mut l474: i32 = 0i32;
    let mut l475: i32 = 0i32;
    let mut l476: i64 = 0i64;
    let mut l477: i64 = 0i64;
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
    let mut l536: i64 = 0i64;
    let mut l537: i64 = 0i64;
    let mut l538: i64 = 0i64;
    let mut l539: i32 = 0i32;
    let mut l540: i64 = 0i64;
    let mut l541: i64 = 0i64;
    let mut l542: i64 = 0i64;
    let mut l543: i32 = 0i32;
    let mut l544: i32 = 0i32;
    let mut l545: i32 = 0i32;
    let mut l546: i64 = 0i64;
    let mut l547: i64 = 0i64;
    let mut l548: i32 = 0i32;
    let mut l549: i32 = 0i32;
    let mut l550: i32 = 0i32;
    let mut l551: i64 = 0i64;
    let mut l552: i64 = 0i64;
    let mut l553: i64 = 0i64;
    let mut l554: i64 = 0i64;
    let mut l555: i64 = 0i64;
    let mut l556: i32 = 0i32;
    let mut l557: i32 = 0i32;
    let mut l558: i32 = 0i32;
    let mut l559: i64 = 0i64;
    let mut l560: i64 = 0i64;
    let mut l561: i32 = 0i32;
    let mut l562: i32 = 0i32;
    let mut l563: i32 = 0i32;
    let mut l564: i32 = 0i32;
    let mut l565: i32 = 0i32;
    let mut l566: i32 = 0i32;
    let mut l567: i32 = 0i32;
    let mut l568: i32 = 0i32;
    let mut l569: i32 = 0i32;
    let mut l570: i32 = 0i32;
    let mut l571: i32 = 0i32;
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
            s_i32_0 = ops::i32_load(vm, 0, l264, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l264, 4u32)?;
            l265 = s_i32_0;
            l266 = 2i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l265, l266, host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    l267 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l268 = s_i32_0;
                    ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
                    ops::i32_store(vm, 0, l268, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l268, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
                    l269 = l268;
                    s_i32_0 = ops::i32_load(vm, 0, l264, 8u32)?;
                    l270 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l271 = s_i32_0;
                    ops::i32_store(vm, 0, l271, 0u32, l267)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l271, 4u32, l269)?;
                    ops::i32_store(vm, 0, l271, 8u32, l270)?;
                    l272 = l271;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l272));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l264, 4u32)?;
            l273 = s_i32_0;
            l274 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l273, l274, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    l275 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l264, 8u32)?;
                    l276 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l275, l276, host)?;
                    l277 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l277, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            l278 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l279 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l279, 0u32, ops::i32_add(l279, 16i32))?;
                            ops::i32_store(vm, 0, l279, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l279, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l279, 12u32, 1i32)?;
                            l280 = l279;
                            s_i32_0 = ops::i32_load(vm, 0, l277, 8u32)?;
                            l281 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l282 = s_i32_0;
                            ops::i32_store(vm, 0, l282, 0u32, l278)?;
                            ops::i32_store(vm, 0, l282, 4u32, l280)?;
                            ops::i32_store(vm, 0, l282, 8u32, l281)?;
                            l283 = l282;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l283));
                        } else {
                        }
                    }
                    l284 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l277, 8u32)?;
                    l285 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l286 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l286, 0u32, ops::i32_add(l286, 16i32))?;
                    ops::i32_store(vm, 0, l286, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l286, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l286, 12u32, 1i32)?;
                    l287 = l286;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l288 = s_i32_0;
                    ops::i32_store(vm, 0, l288, 0u32, l284)?;
                    ops::i32_store(vm, 0, l288, 4u32, l285)?;
                    ops::i32_store(vm, 0, l288, 8u32, l287)?;
                    l289 = l288;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l289));
                } else {
                }
            }
        } else {
        }
    }
    l290 = l1;
    l291 = l238;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, l290, l291, host)?;
    l292 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l292, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l292, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_36: {
        if s_i32_0 != 0 {
            l293 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l294 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l294, 0u32, ops::i32_add(l294, 16i32))?;
            ops::i32_store(vm, 0, l294, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l294, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l294, 12u32, 1i32)?;
            l295 = l294;
            s_i32_0 = ops::i32_load(vm, 0, l292, 12u32)?;
            l296 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l297 = s_i32_0;
            ops::i32_store(vm, 0, l297, 0u32, l293)?;
            ops::i32_store(vm, 0, l297, 4u32, l295)?;
            ops::i32_store(vm, 0, l297, 8u32, l296)?;
            l298 = l297;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l298));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l292, 8u32)?;
    l299 = s_i32_0;
    l300 = l299;
    l301 = 1116039i64;
    vm.deduct_1(host)?;
    l302 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l303 = s_i32_0;
    ops::i64_store(vm, 0, l303, 0u32, l301)?;
    ops::i64_store(vm, 0, l303, 8u32, l302)?;
    l304 = l303;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l300, l304, host)?;
    'blk_37: {
        if s_i32_0 != 0 {
            l305 = l1;
            l306 = l95;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l305, l306, host)?;
            l307 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l307, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    l308 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l309 = s_i32_0;
                    ops::i32_store(vm, 0, l309, 0u32, ops::i32_add(l309, 16i32))?;
                    ops::i32_store(vm, 0, l309, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l309, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l309, 12u32, 1i32)?;
                    l310 = l309;
                    s_i32_0 = ops::i32_load(vm, 0, l307, 8u32)?;
                    l311 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l312 = s_i32_0;
                    ops::i32_store(vm, 0, l312, 0u32, l308)?;
                    ops::i32_store(vm, 0, l312, 4u32, l310)?;
                    ops::i32_store(vm, 0, l312, 8u32, l311)?;
                    l313 = l312;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l313));
                } else {
                }
            }
            l314 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l307, 8u32)?;
            l315 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l316 = s_i32_0;
            ops::i32_store(vm, 0, l316, 0u32, ops::i32_add(l316, 16i32))?;
            ops::i32_store(vm, 0, l316, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l316, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l316, 12u32, 1i32)?;
            l317 = l316;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l318 = s_i32_0;
            ops::i32_store(vm, 0, l318, 0u32, l314)?;
            ops::i32_store(vm, 0, l318, 4u32, l315)?;
            ops::i32_store(vm, 0, l318, 8u32, l317)?;
            l319 = l318;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l319));
        } else {
        }
    }
    l320 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l320, host)?;
    l321 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l321, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l321, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_39: {
        if s_i32_0 != 0 {
            l322 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l323 = s_i32_0;
            ops::i32_store(vm, 0, l323, 0u32, ops::i32_add(l323, 16i32))?;
            ops::i32_store(vm, 0, l323, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l323, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l323, 12u32, 1i32)?;
            l324 = l323;
            s_i32_0 = ops::i32_load(vm, 0, l321, 12u32)?;
            l325 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l326 = s_i32_0;
            ops::i32_store(vm, 0, l326, 0u32, l322)?;
            ops::i32_store(vm, 0, l326, 4u32, l324)?;
            ops::i32_store(vm, 0, l326, 8u32, l325)?;
            l327 = l326;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l327));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l321, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
    l328 = s_i64_0;
    l329 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l328, l329, host)?;
    'blk_40: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 80i32, host)?;
            l330 = s_i32_0;
            ops::i32_store(vm, 0, l330, 0u32, ops::i32_add(l330, 16i32))?;
            ops::i32_store(vm, 0, l330, 4u32, 64i32)?;
            ops::i32_store(vm, 0, l330, 8u32, 64i32)?;
            ops::i32_store(vm, 0, l330, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l330, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l330, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l330, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l330, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l330, 48u32, 8101242550510120480i64)?;
            ops::i64_store(vm, 0, l330, 56u32, 7310595060052031860i64)?;
            ops::i64_store(vm, 0, l330, 64u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l330, 72u32, 8390039475830484595i64)?;
            l331 = l330;
            let __t9 = l331;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t9);
        } else {
        }
    }
    l332 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 36usize, l332, host)?;
    l333 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l333, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l333, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_41: {
        if s_i32_0 != 0 {
            l334 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l335 = s_i32_0;
            ops::i32_store(vm, 0, l335, 0u32, ops::i32_add(l335, 16i32))?;
            ops::i32_store(vm, 0, l335, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l335, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l335, 12u32, 1i32)?;
            l336 = l335;
            s_i32_0 = ops::i32_load(vm, 0, l333, 12u32)?;
            l337 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l338 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l338, 0u32, l334)?;
            ops::i32_store(vm, 0, l338, 4u32, l336)?;
            ops::i32_store(vm, 0, l338, 8u32, l337)?;
            l339 = l338;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l339));
        } else {
        }
    }
    l340 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l333, 8u32)?;
    l341 = s_i32_0;
    l342 = l299;
    l343 = 1116039i64;
    l344 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l345 = s_i32_0;
    ops::i64_store(vm, 0, l345, 0u32, l343)?;
    ops::i64_store(vm, 0, l345, 8u32, l344)?;
    l346 = l345;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 37usize, l340, l341, l342, l346, host)?;
    l347 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l347, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l347, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_42: {
        if s_i32_0 != 0 {
            l348 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l349 = s_i32_0;
            ops::i32_store(vm, 0, l349, 0u32, ops::i32_add(l349, 16i32))?;
            ops::i32_store(vm, 0, l349, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l349, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l349, 12u32, 1i32)?;
            l350 = l349;
            s_i32_0 = ops::i32_load(vm, 0, l347, 12u32)?;
            l351 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l352 = s_i32_0;
            ops::i32_store(vm, 0, l352, 0u32, l348)?;
            ops::i32_store(vm, 0, l352, 4u32, l350)?;
            ops::i32_store(vm, 0, l352, 8u32, l351)?;
            l353 = l352;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l353));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l347, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
    l354 = s_i64_0;
    l355 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l354, l355, host)?;
    'blk_43: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 83i32, host)?;
            l356 = s_i32_0;
            ops::i32_store(vm, 0, l356, 0u32, ops::i32_add(l356, 16i32))?;
            ops::i32_store(vm, 0, l356, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l356, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l356, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l356, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l356, 24u32, 8243124909658808421i64)?;
            ops::i64_store(vm, 0, l356, 32u32, 8391736016636110196i64)?;
            ops::i64_store(vm, 0, l356, 40u32, 7142834830620061289i64)?;
            ops::i64_store(vm, 0, l356, 48u32, 8462094514329837928i64)?;
            ops::i64_store(vm, 0, l356, 56u32, 8742366960238486638i64)?;
            ops::i64_store(vm, 0, l356, 64u32, 7021788157996004467i64)?;
            ops::i64_store(vm, 0, l356, 72u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l356, 80u32, 104i32)?;
            ops::i32_store8(vm, 0, l356, 81u32, 111i32)?;
            ops::i32_store8(vm, 0, l356, 82u32, 116i32)?;
            l357 = l356;
            let __t10 = l357;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t10);
        } else {
        }
    }
    l358 = l95;
    s_i32_0 = ops::i32_load(vm, 0, l347, 8u32)?;
    l359 = s_i32_0;
    l360 = l359;
    s_i32_0 = ops::i32_load(vm, 0, l360, 0u32)?;
    l361 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l360, 4u32)?;
    l362 = s_i32_0;
    l363 = 0i32;
    'blk_44: {
        'blk_45: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l363, l362) != 0 {
                break 'blk_44;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l361, ops::i32_mul(l363, 4i32)), 0u32)?;
            l364 = s_i32_0;
            'blk_46: {
                l365 = l358;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l365, host)?;
                l366 = s_i32_0;
                l367 = l366;
                l368 = 0i64;
                l369 = 1114112i64;
                l370 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l371 = s_i32_0;
                ops::i64_store(vm, 0, l371, 0u32, l369)?;
                ops::i64_store(vm, 0, l371, 8u32, l370)?;
                l372 = l371;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l367, l368, l372, host)?;
                l373 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l364, 12u32)?;
                l374 = s_i32_0;
                l375 = 1116039i64;
                l376 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l377 = s_i32_0;
                ops::i64_store(vm, 0, l377, 0u32, l375)?;
                ops::i64_store(vm, 0, l377, 8u32, l376)?;
                l378 = l377;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l374, l378, host)?;
                l379 = s_i32_0;
                l380 = l373;
                l381 = 1116304i64;
                l382 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l383 = s_i32_0;
                ops::i64_store(vm, 0, l383, 0u32, l381)?;
                ops::i64_store(vm, 0, l383, 8u32, l382)?;
                l384 = l383;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l380, l384, host)?;
                l385 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l364, 8u32)?;
                l386 = s_i32_0;
                l387 = 1116333i64;
                l388 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l389 = s_i32_0;
                ops::i64_store(vm, 0, l389, 0u32, l387)?;
                ops::i64_store(vm, 0, l389, 8u32, l388)?;
                l390 = l389;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l386, l390, host)?;
                l391 = s_i32_0;
                l392 = l373;
                l393 = 1116333i64;
                l394 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l395 = s_i32_0;
                ops::i64_store(vm, 0, l395, 0u32, l393)?;
                ops::i64_store(vm, 0, l395, 8u32, l394)?;
                l396 = l395;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l392, l396, host)?;
                'blk_47: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l397 = l373;
                        l398 = 1116304i64;
                        l399 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l400 = s_i32_0;
                        ops::i64_store(vm, 0, l400, 0u32, l398)?;
                        ops::i64_store(vm, 0, l400, 8u32, l399)?;
                        l401 = l400;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l397, l401, host)?;
                    }
                }
                l402 = s_i32_0;
                l403 = l358;
                'blk_48: {
                    if l379 != 0 {
                        s_i32_0 = l385;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_49: {
                    if s_i32_0 != 0 {
                        l404 = l1;
                        l405 = l358;
                        l406 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 38usize, l404, l405, l406, host)?;
                        l407 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l407, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l407, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_50: {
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
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 39usize, l414, l415, host)?;
                        l416 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l416, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l416, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_51: {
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
                                vm.deduct_1(host)?;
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
                        'blk_52: {
                            if l391 != 0 {
                                s_i32_0 = l402;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_53: {
                            if s_i32_0 != 0 {
                                l423 = l1;
                                l424 = l358;
                                l425 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 38usize, l423, l424, l425, host)?;
                                l426 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l426, 0u32)?;
                                l1 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l426, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                'blk_54: {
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l364, 18u32)?;
                l433 = s_i32_0;
                l434 = 0i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l433, l434, host)?;
                'blk_55: {
                    if s_i32_0 != 0 {
                        l435 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l364, 20u32)?;
                        l436 = s_i32_0;
                        l437 = l403;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 40usize, l435, l436, l437, host)?;
                        l438 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l438, 0u32)?;
                        l1 = s_i32_0;
                        vm.deduct_1(host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l438, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_56: {
                            if s_i32_0 != 0 {
                                l439 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l440 = s_i32_0;
                                ops::i32_store(vm, 0, l440, 0u32, ops::i32_add(l440, 16i32))?;
                                ops::i32_store(vm, 0, l440, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l440, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l440, 12u32, 1i32)?;
                                l441 = l440;
                                s_i32_0 = ops::i32_load(vm, 0, l438, 8u32)?;
                                l442 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l443 = s_i32_0;
                                ops::i32_store(vm, 0, l443, 0u32, l439)?;
                                ops::i32_store(vm, 0, l443, 4u32, l441)?;
                                ops::i32_store(vm, 0, l443, 8u32, l442)?;
                                l444 = l443;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l444));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l438, 8u32)?;
                        l358 = s_i32_0;
                    } else {
                        l445 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l447 = s_i32_0;
                        ops::i32_store(vm, 0, l447, 0u32, ops::i32_add(l447, 16i32))?;
                        ops::i32_store(vm, 0, l447, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l447, 8u32, 0i32)?;
                        vm.deduct_1(host)?;
                        ops::i32_store(vm, 0, l447, 12u32, 1i32)?;
                        l446 = l447;
                        l448 = l359;
                        s_i32_0 = ops::i32_load(vm, 0, l448, 0u32)?;
                        l449 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l448, 4u32)?;
                        l450 = s_i32_0;
                        l451 = 0i32;
                        'blk_57: {
                            'blk_58: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l451, l450) != 0 {
                                    break 'blk_57;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l449, ops::i32_mul(l451, 4i32)), 0u32)?;
                                l452 = s_i32_0;
                                'blk_59: {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l452, 18u32)?;
                                    l453 = s_i32_0;
                                    l454 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l453, l454, host)?;
                                    'blk_60: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l452, 17u32)?;
                                            'blk_61: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l452, 8u32)?;
                                                    l455 = s_i32_0;
                                                    l456 = 1116304i64;
                                                    l457 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l458 = s_i32_0;
                                                    ops::i64_store(vm, 0, l458, 0u32, l456)?;
                                                    ops::i64_store(vm, 0, l458, 8u32, l457)?;
                                                    l459 = l458;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l455, l459, host)?;
                                                    'blk_62: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l452, 12u32)?;
                                                            l460 = s_i32_0;
                                                            l461 = 1116039i64;
                                                            l462 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l463 = s_i32_0;
                                                            ops::i64_store(vm, 0, l463, 0u32, l461)?;
                                                            ops::i64_store(vm, 0, l463, 8u32, l462)?;
                                                            l464 = l463;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l460, l464, host)?;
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
                                    'blk_63: {
                                        if s_i32_0 != 0 {
                                            l445 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l452, 20u32)?;
                                            l446 = s_i32_0;
                                            break 'blk_57;
                                        } else {
                                        }
                                    }
                                }
                                l451 = ops::i32_add(l451, 1i32);
                                continue 'blk_58;
                                break 'blk_58;
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l445, host)?;
                        'blk_64: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l333, 8u32)?;
                                l465 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l465, 0u32)?;
                                l466 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l465, 4u32)?;
                                l467 = s_i32_0;
                                l468 = 0i32;
                                'blk_65: {
                                    'blk_66: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l468, l467) != 0 {
                                            break 'blk_65;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l466, ops::i32_mul(l468, 4i32)), 0u32)?;
                                        l469 = s_i32_0;
                                        'blk_67: {
                                            s_i32_0 = ops::i32_load(vm, 0, l469, 8u32)?;
                                            l470 = s_i32_0;
                                            l471 = 1116304i64;
                                            l472 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l473 = s_i32_0;
                                            ops::i64_store(vm, 0, l473, 0u32, l471)?;
                                            ops::i64_store(vm, 0, l473, 8u32, l472)?;
                                            l474 = l473;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l470, l474, host)?;
                                            'blk_68: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l469, 12u32)?;
                                                    l475 = s_i32_0;
                                                    l476 = 1116039i64;
                                                    l477 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l478 = s_i32_0;
                                                    ops::i64_store(vm, 0, l478, 0u32, l476)?;
                                                    ops::i64_store(vm, 0, l478, 8u32, l477)?;
                                                    l479 = l478;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l475, l479, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_69: {
                                                if s_i32_0 != 0 {
                                                    l480 = l1;
                                                    s_i32_0 = ops::i32_load(vm, 0, l469, 0u32)?;
                                                    l481 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l480, l481, host)?;
                                                    l482 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l482, 0u32)?;
                                                    l1 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l482, 4u32)?;
                                                    l483 = s_i32_0;
                                                    l484 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l483, l484, host)?;
                                                    'blk_70: {
                                                        if s_i32_0 != 0 {
                                                            l485 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l486 = s_i32_0;
                                                            ops::i32_store(vm, 0, l486, 0u32, ops::i32_add(l486, 16i32))?;
                                                            ops::i32_store(vm, 0, l486, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l486, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l486, 12u32, 1i32)?;
                                                            l487 = l486;
                                                            s_i32_0 = ops::i32_load(vm, 0, l482, 8u32)?;
                                                            l488 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                                            l489 = s_i32_0;
                                                            ops::i32_store(vm, 0, l489, 0u32, l485)?;
                                                            ops::i32_store(vm, 0, l489, 4u32, l487)?;
                                                            ops::i32_store(vm, 0, l489, 8u32, l488)?;
                                                            l490 = l489;
                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l490));
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l482, 4u32)?;
                                                    l491 = s_i32_0;
                                                    l492 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l491, l492, host)?;
                                                    'blk_71: {
                                                        if s_i32_0 != 0 {
                                                            l445 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l482, 8u32)?;
                                                            l446 = s_i32_0;
                                                            break 'blk_65;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l468 = ops::i32_add(l468, 1i32);
                                        continue 'blk_66;
                                        break 'blk_66;
                                    }
                                }
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l445, host)?;
                        'blk_72: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 81i32, host)?;
                                l493 = s_i32_0;
                                ops::i32_store(vm, 0, l493, 0u32, ops::i32_add(l493, 16i32))?;
                                ops::i32_store(vm, 0, l493, 4u32, 65i32)?;
                                ops::i32_store(vm, 0, l493, 8u32, 65i32)?;
                                ops::i32_store(vm, 0, l493, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l493, 16u32, 8532478939210215246i64)?;
                                ops::i64_store(vm, 0, l493, 24u32, 5504919787791392869i64)?;
                                ops::i64_store(vm, 0, l493, 32u32, 5571869006667674669i64)?;
                                ops::i64_store(vm, 0, l493, 40u32, 8390880615077995296i64)?;
                                ops::i64_store(vm, 0, l493, 48u32, 7236850772546187877i64)?;
                                ops::i64_store(vm, 0, l493, 56u32, 8391183928654719264i64)?;
                                ops::i64_store(vm, 0, l493, 64u32, 7525622121320443237i64)?;
                                ops::i64_store(vm, 0, l493, 72u32, 8027793262296068896i64)?;
                                ops::i32_store8(vm, 0, l493, 80u32, 116i32)?;
                                l494 = l493;
                                let __t11 = l494;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t11);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l364, 0u32)?;
                        l495 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l495, host)?;
                        l496 = s_i32_0;
                        l497 = l1;
                        l498 = l496;
                        l499 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 38usize, l497, l498, l499, host)?;
                        l500 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l500, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l500, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_73: {
                            if s_i32_0 != 0 {
                                l501 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l502 = s_i32_0;
                                ops::i32_store(vm, 0, l502, 0u32, ops::i32_add(l502, 16i32))?;
                                ops::i32_store(vm, 0, l502, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l502, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l502, 12u32, 1i32)?;
                                l503 = l502;
                                s_i32_0 = ops::i32_load(vm, 0, l500, 8u32)?;
                                l504 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l505 = s_i32_0;
                                ops::i32_store(vm, 0, l505, 0u32, l501)?;
                                ops::i32_store(vm, 0, l505, 4u32, l503)?;
                                ops::i32_store(vm, 0, l505, 8u32, l504)?;
                                l506 = l505;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l506));
                            } else {
                            }
                        }
                        l507 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l500, 8u32)?;
                        l508 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 39usize, l507, l508, host)?;
                        l509 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l509, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l509, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_74: {
                            if s_i32_0 != 0 {
                                l510 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l511 = s_i32_0;
                                ops::i32_store(vm, 0, l511, 0u32, ops::i32_add(l511, 16i32))?;
                                ops::i32_store(vm, 0, l511, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l511, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l511, 12u32, 1i32)?;
                                l512 = l511;
                                s_i32_0 = ops::i32_load(vm, 0, l509, 8u32)?;
                                l513 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l514 = s_i32_0;
                                ops::i32_store(vm, 0, l514, 0u32, l510)?;
                                ops::i32_store(vm, 0, l514, 4u32, l512)?;
                                ops::i32_store(vm, 0, l514, 8u32, l513)?;
                                l515 = l514;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l515));
                            } else {
                            }
                        }
                        l516 = l1;
                        l517 = l446;
                        s_i32_0 = ops::i32_load(vm, 0, l509, 8u32)?;
                        l518 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 40usize, l516, l517, l518, host)?;
                        l519 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l519, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l519, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_75: {
                            if s_i32_0 != 0 {
                                l520 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l521 = s_i32_0;
                                ops::i32_store(vm, 0, l521, 0u32, ops::i32_add(l521, 16i32))?;
                                ops::i32_store(vm, 0, l521, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l521, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l521, 12u32, 1i32)?;
                                l522 = l521;
                                s_i32_0 = ops::i32_load(vm, 0, l519, 8u32)?;
                                l523 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l524 = s_i32_0;
                                ops::i32_store(vm, 0, l524, 0u32, l520)?;
                                ops::i32_store(vm, 0, l524, 4u32, l522)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l524, 8u32, l523)?;
                                l525 = l524;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l525));
                            } else {
                            }
                        }
                        l526 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l519, 8u32)?;
                        l527 = s_i32_0;
                        l528 = l403;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 40usize, l526, l527, l528, host)?;
                        l529 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l529, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l529, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_76: {
                            if s_i32_0 != 0 {
                                l530 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l531 = s_i32_0;
                                ops::i32_store(vm, 0, l531, 0u32, ops::i32_add(l531, 16i32))?;
                                ops::i32_store(vm, 0, l531, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l531, 8u32, 0i32)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l531, 12u32, 1i32)?;
                                l532 = l531;
                                s_i32_0 = ops::i32_load(vm, 0, l529, 8u32)?;
                                l533 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l534 = s_i32_0;
                                ops::i32_store(vm, 0, l534, 0u32, l530)?;
                                ops::i32_store(vm, 0, l534, 4u32, l532)?;
                                ops::i32_store(vm, 0, l534, 8u32, l533)?;
                                l535 = l534;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l535));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l529, 8u32)?;
                        l358 = s_i32_0;
                    }
                }
            }
            l363 = ops::i32_add(l363, 1i32);
            continue 'blk_45;
            break 'blk_45;
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l358, host)?;
    l536 = s_i64_0;
    l537 = l536;
    l538 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l537, l538, host)?;
    'blk_77: {
        if s_i32_0 != 0 {
            l539 = l358;
            l540 = 0i64;
            l541 = 1114112i64;
            l542 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l543 = s_i32_0;
            ops::i64_store(vm, 0, l543, 0u32, l541)?;
            ops::i64_store(vm, 0, l543, 8u32, l542)?;
            l544 = l543;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l539, l540, l544, host)?;
            l545 = s_i32_0;
            l546 = 1116039i64;
            l547 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l548 = s_i32_0;
            ops::i64_store(vm, 0, l548, 0u32, l546)?;
            ops::i64_store(vm, 0, l548, 8u32, l547)?;
            l549 = l548;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l545, l549, host)?;
            'blk_78: {
                if s_i32_0 != 0 {
                    l550 = l358;
                    l551 = l536;
                    l552 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 42usize, l551, l552, host)?;
                    l553 = s_i64_0;
                    l554 = 1114112i64;
                    l555 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l556 = s_i32_0;
                    ops::i64_store(vm, 0, l556, 0u32, l554)?;
                    ops::i64_store(vm, 0, l556, 8u32, l555)?;
                    l557 = l556;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l550, l553, l557, host)?;
                    l558 = s_i32_0;
                    l559 = 1116040i64;
                    l560 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l561 = s_i32_0;
                    ops::i64_store(vm, 0, l561, 0u32, l559)?;
                    ops::i64_store(vm, 0, l561, 8u32, l560)?;
                    l562 = l561;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l558, l562, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_79: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l563 = l358;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l563, host)?;
        }
    }
    l564 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l564, host)?;
    'blk_80: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 87i32, host)?;
            l565 = s_i32_0;
            ops::i32_store(vm, 0, l565, 0u32, ops::i32_add(l565, 16i32))?;
            ops::i32_store(vm, 0, l565, 4u32, 71i32)?;
            ops::i32_store(vm, 0, l565, 8u32, 71i32)?;
            ops::i32_store(vm, 0, l565, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l565, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l565, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l565, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l565, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l565, 48u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l565, 56u32, 8030604369593581911i64)?;
            ops::i64_store(vm, 0, l565, 64u32, 7152886227910357607i64)?;
            ops::i64_store(vm, 0, l565, 72u32, 4912915058108477728i64)?;
            ops::i32_store8(vm, 0, l565, 80u32, 99i32)?;
            ops::i32_store8(vm, 0, l565, 81u32, 32i32)?;
            ops::i32_store8(vm, 0, l565, 82u32, 49i32)?;
            ops::i32_store8(vm, 0, l565, 83u32, 57i32)?;
            ops::i32_store8(vm, 0, l565, 84u32, 50i32)?;
            ops::i32_store8(vm, 0, l565, 85u32, 56i32)?;
            ops::i32_store8(vm, 0, l565, 86u32, 41i32)?;
            l566 = l565;
            let __t12 = l566;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t12);
        } else {
        }
    }
    l567 = l1;
    l568 = l358;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l567, l568, host)?;
    l569 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l569, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_81: {
        if s_i32_0 != 0 {
            l570 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l571 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l571, 0u32, ops::i32_add(l571, 16i32))?;
            ops::i32_store(vm, 0, l571, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l571, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l571, 12u32, 1i32)?;
            l572 = l571;
            s_i32_0 = ops::i32_load(vm, 0, l569, 8u32)?;
            l573 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l574 = s_i32_0;
            ops::i32_store(vm, 0, l574, 0u32, l570)?;
            ops::i32_store(vm, 0, l574, 4u32, l572)?;
            ops::i32_store(vm, 0, l574, 8u32, l573)?;
            l575 = l574;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l575));
        } else {
        }
    }
    l576 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l569, 8u32)?;
    l577 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l578 = s_i32_0;
    ops::i32_store(vm, 0, l578, 0u32, ops::i32_add(l578, 16i32))?;
    ops::i32_store(vm, 0, l578, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l578, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l578, 12u32, 1i32)?;
    l579 = l578;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l580 = s_i32_0;
    ops::i32_store(vm, 0, l580, 0u32, l576)?;
    ops::i32_store(vm, 0, l580, 4u32, l577)?;
    ops::i32_store(vm, 0, l580, 8u32, l579)?;
    l581 = l580;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l581));
    }

    #[inline(never)]
    pub fn f_17ddec6de034(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_17ddec6de034_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_061df348dbfd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l25 = s_i32_0;
            vm.memory_copy(0, 0, l25, l23, 24i32, host)?;
            ops::i32_store8(vm, 0, l25, 17u32, l24)?;
            l26 = l25;
            l27 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l28 = s_i32_0;
            vm.memory_copy(0, 0, l28, l26, 24i32, host)?;
            ops::i32_store8(vm, 0, l28, 18u32, l27)?;
            l29 = l28;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l31 = s_i32_0;
            vm.memory_copy(0, 0, l31, l29, 24i32, host)?;
            ops::i32_store(vm, 0, l31, 20u32, l30)?;
            l32 = l31;
            l33 = l12;
            l34 = 1i32;
            l35 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            l37 = l36;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l33)?;
            ops::i32_store8(vm, 0, l38, 4u32, l34)?;
            ops::i32_store(vm, 0, l38, 8u32, l35)?;
            ops::i32_store(vm, 0, l38, 12u32, l37)?;
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    l40 = l12;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l41 = s_i32_0;
    l42 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l40, l41, l42, host)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
    l44 = s_i32_0;
    l45 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l44, l45, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l46 = l12;
            l47 = 2i32;
            l48 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, l46)?;
            ops::i32_store8(vm, 0, l50, 4u32, l47)?;
            ops::i32_store(vm, 0, l50, 8u32, l48)?;
            ops::i32_store(vm, 0, l50, 12u32, l49)?;
            l51 = l50;
            return Ok(l51);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
    l52 = s_i32_0;
    l53 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l52, l53, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l54 = l1;
            l55 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l56 = s_i32_0;
            vm.memory_copy(0, 0, l56, l54, 24i32, host)?;
            ops::i32_store8(vm, 0, l56, 17u32, l55)?;
            l57 = l56;
            l58 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l59 = s_i32_0;
            vm.memory_copy(0, 0, l59, l57, 24i32, host)?;
            ops::i32_store8(vm, 0, l59, 18u32, l58)?;
            l60 = l59;
            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
            l61 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l62 = s_i32_0;
            vm.memory_copy(0, 0, l62, l60, 24i32, host)?;
            ops::i32_store(vm, 0, l62, 20u32, l61)?;
            l63 = l62;
            l64 = l12;
            l65 = 1i32;
            l66 = l63;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l64)?;
            ops::i32_store8(vm, 0, l69, 4u32, l65)?;
            ops::i32_store(vm, 0, l69, 8u32, l66)?;
            ops::i32_store(vm, 0, l69, 12u32, l68)?;
            l70 = l69;
            return Ok(l70);
        } else {
        }
    }
    l71 = l12;
    l72 = 0i32;
    l73 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
    l75 = l74;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, l71)?;
    ops::i32_store8(vm, 0, l76, 4u32, l72)?;
    ops::i32_store(vm, 0, l76, 8u32, l73)?;
    ops::i32_store(vm, 0, l76, 12u32, l75)?;
    l77 = l76;
    return Ok(l77);
    }

    #[inline(never)]
    pub fn f_e60f07e409f4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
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
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = -3750763034362895579i64;
    l2 = l1;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l3 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = 1099511628211i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, l5, host)?;
    l1 = s_i64_0;
    l6 = l0;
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
                l11 = l10;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
                l12 = s_i32_0;
                l13 = 0i64;
                l14 = 0i64;
                l15 = l12;
                l16 = -1i64;
                l17 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l18 = s_i32_0;
                ops::i64_store(vm, 0, l18, 0u32, l16)?;
                ops::i64_store(vm, 0, l18, 8u32, l17)?;
                l19 = l18;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l15, l19, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l20 = l12;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                        l21 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
                                l22 = s_i64_0;
                                s_i64_0 = l22;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l21, 16u32)?;
                                l23 = s_i32_0;
                                s_i64_0 = 0i64;
                            }
                        }
                        l13 = s_i64_0;
                    } else {
                        l24 = l12;
                        l25 = -1i64;
                        l26 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l27 = s_i32_0;
                        ops::i64_store(vm, 0, l27, 0u32, l25)?;
                        ops::i64_store(vm, 0, l27, 8u32, l26)?;
                        l28 = l27;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l24, l28, host)?;
                        l29 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l29, host)?;
                        l30 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                s_i64_0 = ops::i64_load(vm, 0, l30, 8u32)?;
                                l31 = s_i64_0;
                                s_i64_0 = l31;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l30, 16u32)?;
                                l32 = s_i32_0;
                                s_i64_0 = 0i64;
                            }
                        }
                        l13 = s_i64_0;
                        l33 = l12;
                        l34 = 64i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l33, l34, host)?;
                        l35 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                                l36 = s_i32_0;
                                s_i32_0 = l36;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l35, 8u32)?;
                                l37 = s_i32_0;
                                l38 = 0i64;
                                l39 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l40 = s_i32_0;
                                ops::i64_store(vm, 0, l40, 0u32, l38)?;
                                ops::i64_store(vm, 0, l40, 8u32, l39)?;
                                s_i32_0 = l40;
                            }
                        }
                        l41 = s_i32_0;
                        l42 = l41;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l42, host)?;
                        l43 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                                l44 = s_i64_0;
                                s_i64_0 = l44;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l43, 16u32)?;
                                l45 = s_i32_0;
                                s_i64_0 = 0i64;
                            }
                        }
                        l14 = s_i64_0;
                    }
                }
                l46 = l1;
                l47 = l13;
                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l46, l47, host)?;
                l48 = s_i64_0;
                l49 = 1099511628211i64;
                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l48, l49, host)?;
                l1 = s_i64_0;
                l50 = l14;
                l51 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l50, l51, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        l52 = l1;
                        l53 = l14;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l52, l53, host)?;
                        l54 = s_i64_0;
                        l55 = 1099511628211i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l54, l55, host)?;
                        l1 = s_i64_0;
                    } else {
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l56 = l1;
    return Ok(l56);
    }

    #[inline(never)]
    pub fn f_06000aab5bb4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 63i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
            l8 = s_i64_0;
            s_i64_0 = l8;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 16u32)?;
            l9 = s_i32_0;
            s_i64_0 = 0i64;
        }
    }
    l10 = s_i64_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_1c32407458aa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 64i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = 64i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l2;
            l7 = l1;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l7, host)?;
            l8 = l3;
            l9 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l8, l9, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_5f50824c497e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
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
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l3, host)?;
    l4 = s_i64_0;
    l5 = l4;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l2, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            l8 = l2;
            l9 = l4;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l7)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        } else {
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l12)?;
            ops::i32_store(vm, 0, l15, 4u32, l14)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l17 = s_i32_0;
            s_i32_0 = l17;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            s_i32_0 = l18;
        }
    }
    l19 = s_i32_0;
    l20 = l19;
    l21 = l1;
    let __t0 = l20;
    let __t1 = l21;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 6usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_5f50824c497e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5f50824c497e_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bd8d46fa653f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l2, host)?;
    l3 = s_i64_0;
    l4 = l0;
    l5 = l3;
    l6 = l5;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l4, host)?;
    l7 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            l9 = l4;
            l10 = l5;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l8)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        } else {
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l18 = s_i32_0;
            s_i32_0 = l18;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            s_i32_0 = l19;
        }
    }
    l20 = s_i32_0;
    l21 = l20;
    l22 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l22, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l23 = l0;
            return Ok(l23);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l20, host)?;
    l25 = s_i64_0;
    l26 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l25, l26, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
    l24 = s_i32_0;
    l27 = l24;
    l28 = l20;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l27, l28, host)?;
    l29 = l24;
    l30 = l1;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l29, l30, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 64i64, host)?;
    l31 = s_i32_0;
    l32 = l31;
    l33 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l32, l33, host)?;
    l34 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l24, host)?;
    l35 = s_i32_0;
    l36 = l34;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 12usize, l31, host)?;
    l37 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l36, l37, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l38 = l31;
            l39 = l34;
            l40 = l35;
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 13usize, l38, l39, l40, host)?;
            l41 = 1i32;
            l42 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
            l43 = s_i32_0;
            ops::i32_store8(vm, 0, l43, 0u32, l41)?;
            ops::i32_store8(vm, 0, l43, 1u32, l42)?;
            s_i32_0 = l43;
        } else {
            l44 = 0i32;
            l45 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l44)?;
            ops::i32_store8(vm, 0, l46, 1u32, l45)?;
            s_i32_0 = l46;
        }
    }
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 1u32)?;
            l48 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l31, host)?;
    l49 = s_i32_0;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_d67413b9bb9e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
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
    l3 = 4i64;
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
    l7 = 1114112i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l10 = l9;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l5, l6, l10, host)?;
    l11 = s_i32_0;
    l12 = 1116039i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l15, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l16 = l0;
            l17 = 1i64;
            l18 = 1114112i64;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l16, l17, l21, host)?;
            l22 = s_i32_0;
            l23 = 1114671i64;
            l24 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l22, l26, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l27 = l0;
                    l28 = l1;
                    l29 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l28, l29, host)?;
                    l30 = s_i64_0;
                    l31 = 1114112i64;
                    l32 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i64_store(vm, 0, l33, 0u32, l31)?;
                    ops::i64_store(vm, 0, l33, 8u32, l32)?;
                    l34 = l33;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l27, l30, l34, host)?;
                    l35 = s_i32_0;
                    l36 = 1114672i64;
                    l37 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i64_store(vm, 0, l38, 0u32, l36)?;
                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l35, l39, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l40 = l0;
                            l41 = l1;
                            l42 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l41, l42, host)?;
                            l43 = s_i64_0;
                            l44 = 1114112i64;
                            l45 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l46 = s_i32_0;
                            ops::i64_store(vm, 0, l46, 0u32, l44)?;
                            ops::i64_store(vm, 0, l46, 8u32, l45)?;
                            l47 = l46;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l40, l43, l47, host)?;
                            l48 = s_i32_0;
                            l49 = 1116040i64;
                            l50 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l51 = s_i32_0;
                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                            l52 = l51;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l48, l52, host)?;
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
    l53 = s_i32_0;
    return Ok(l53);
    }

    #[inline(never)]
    pub fn f_f8ec27e06e64(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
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
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 1116323i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l6 = l0;
            l7 = 1116785i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l10, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l11 = l0;
                    l12 = 1116791i64;
                    l13 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l15, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l16 = l0;
                            l17 = 1116314i64;
                            l18 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            l20 = l19;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l16, l20, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l21 = l0;
                                    l22 = 1116331i64;
                                    l23 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l24 = s_i32_0;
                                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                                    l25 = l24;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l21, l25, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l26 = l0;
                                            l27 = 1116339i64;
                                            l28 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l29 = s_i32_0;
                                            ops::i64_store(vm, 0, l29, 0u32, l27)?;
                                            ops::i64_store(vm, 0, l29, 8u32, l28)?;
                                            l30 = l29;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l26, l30, host)?;
                                            'blk_6: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l31 = l0;
                                                    l32 = 1116345i64;
                                                    l33 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l34 = s_i32_0;
                                                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                                                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                                                    l35 = l34;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l31, l35, host)?;
                                                    'blk_7: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l36 = l0;
                                                            l37 = 1116309i64;
                                                            l38 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l39 = s_i32_0;
                                                            ops::i64_store(vm, 0, l39, 0u32, l37)?;
                                                            ops::i64_store(vm, 0, l39, 8u32, l38)?;
                                                            l40 = l39;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l36, l40, host)?;
                                                            'blk_8: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l41 = l0;
                                                                    l42 = 1116311i64;
                                                                    l43 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l44 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                                                                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                                                    l45 = l44;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l41, l45, host)?;
                                                                    'blk_9: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l46 = l0;
                                                                            l47 = 1116312i64;
                                                                            l48 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l49 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l49, 0u32, l47)?;
                                                                            ops::i64_store(vm, 0, l49, 8u32, l48)?;
                                                                            l50 = l49;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l46, l50, host)?;
                                                                            'blk_10: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    l51 = l0;
                                                                                    l52 = 1114629i64;
                                                                                    l53 = 0i64;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                    l54 = s_i32_0;
                                                                                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                                                                                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                                                                                    l55 = l54;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l51, l55, host)?;
                                                                                    'blk_11: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            l56 = l0;
                                                                                            l57 = 1114630i64;
                                                                                            l58 = 0i64;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                            l59 = s_i32_0;
                                                                                            ops::i64_store(vm, 0, l59, 0u32, l57)?;
                                                                                            ops::i64_store(vm, 0, l59, 8u32, l58)?;
                                                                                            l60 = l59;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l56, l60, host)?;
                                                                                            'blk_12: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i32_0 = 1i32;
                                                                                                } else {
                                                                                                    l61 = l0;
                                                                                                    vm.deduct_1(host)?;
                                                                                                    l62 = 1114696i64;
                                                                                                    l63 = 0i64;
                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                    l64 = s_i32_0;
                                                                                                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                                                                                                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                                                                                    l65 = l64;
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l61, l65, host)?;
                                                                                                    'blk_13: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            s_i32_0 = 1i32;
                                                                                                        } else {
                                                                                                            l66 = l0;
                                                                                                            l67 = 1114698i64;
                                                                                                            l68 = 0i64;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                            l69 = s_i32_0;
                                                                                                            ops::i64_store(vm, 0, l69, 0u32, l67)?;
                                                                                                            ops::i64_store(vm, 0, l69, 8u32, l68)?;
                                                                                                            l70 = l69;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l66, l70, host)?;
                                                                                                            'blk_14: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i32_0 = 1i32;
                                                                                                                } else {
                                                                                                                    l71 = l0;
                                                                                                                    l72 = 1114722i64;
                                                                                                                    l73 = 0i64;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                    l74 = s_i32_0;
                                                                                                                    ops::i64_store(vm, 0, l74, 0u32, l72)?;
                                                                                                                    ops::i64_store(vm, 0, l74, 8u32, l73)?;
                                                                                                                    l75 = l74;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l71, l75, host)?;
                                                                                                                    'blk_15: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = 1i32;
                                                                                                                        } else {
                                                                                                                            l76 = l0;
                                                                                                                            l77 = 1114758i64;
                                                                                                                            l78 = 0i64;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                            l79 = s_i32_0;
                                                                                                                            ops::i64_store(vm, 0, l79, 0u32, l77)?;
                                                                                                                            ops::i64_store(vm, 0, l79, 8u32, l78)?;
                                                                                                                            l80 = l79;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l76, l80, host)?;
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
    l81 = s_i32_0;
    return Ok(l81);
    }

    #[inline(never)]
    pub fn f_4913c8afd386(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
                        l7 = s_i32_0;
                        l8 = l1;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l8, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l9 = 1i32;
                        return Ok(l9);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = 0i32;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_77779f7667bb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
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
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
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
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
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
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l3;
            l8 = l7;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l6, host)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l10 = 1i32;
                    l11 = l6;
                    l12 = l7;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l10)?;
                    ops::i32_store(vm, 0, l14, 4u32, l13)?;
                    s_i32_0 = l14;
                } else {
                    l15 = 0i32;
                    l16 = 0i32;
                    l17 = 0i32;
                    l18 = 0i32;
                    l19 = 0i32;
                    l20 = 0i32;
                    l21 = 0i32;
                    l22 = 0i64;
                    l23 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    l29 = l28;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l16)?;
                    ops::i32_store8(vm, 0, l42, 1u32, l17)?;
                    ops::i32_store8(vm, 0, l42, 2u32, l18)?;
                    ops::i32_store8(vm, 0, l42, 3u32, l19)?;
                    ops::i32_store8(vm, 0, l42, 4u32, l20)?;
                    ops::i32_store8(vm, 0, l42, 5u32, l21)?;
                    ops::i32_store(vm, 0, l42, 8u32, l25)?;
                    ops::i32_store(vm, 0, l42, 12u32, l27)?;
                    ops::i32_store(vm, 0, l42, 16u32, l29)?;
                    ops::i32_store(vm, 0, l42, 20u32, l31)?;
                    ops::i32_store(vm, 0, l42, 24u32, l33)?;
                    ops::i32_store(vm, 0, l42, 28u32, l35)?;
                    ops::i32_store(vm, 0, l42, 32u32, l37)?;
                    ops::i32_store(vm, 0, l42, 36u32, l39)?;
                    ops::i32_store(vm, 0, l42, 40u32, l41)?;
                    l43 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l44 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l44, 0u32, l15)?;
                    ops::i32_store(vm, 0, l44, 4u32, l43)?;
                    s_i32_0 = l44;
                }
            }
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                    l46 = s_i32_0;
                    s_i32_0 = l46;
                } else {
                    break 'blk_1;
                }
            }
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
            l48 = s_i32_0;
            l49 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    l50 = l49;
                    l51 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l50, l51, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    l52 = l3;
                    l53 = l49;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l52, l53, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l54 = l0;
                            l55 = l49;
                            l56 = l55;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l54, host)?;
                            l57 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l56, l57, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l58 = 1i32;
                                    l59 = l54;
                                    l60 = l55;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l59, l60, host)?;
                                    l61 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l62 = s_i32_0;
                                    ops::i32_store8(vm, 0, l62, 0u32, l58)?;
                                    ops::i32_store(vm, 0, l62, 4u32, l61)?;
                                    s_i32_0 = l62;
                                } else {
                                    l63 = 0i32;
                                    l64 = 0i32;
                                    l65 = 0i32;
                                    l66 = 0i32;
                                    l67 = 0i32;
                                    l68 = 0i32;
                                    l69 = 0i32;
                                    l70 = 0i64;
                                    l71 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l72 = s_i32_0;
                                    ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                    l73 = l72;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l74 = s_i32_0;
                                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                                    l75 = l74;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                    l77 = l76;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l78 = s_i32_0;
                                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                    l79 = l78;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l80 = s_i32_0;
                                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                                    l81 = l80;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                    l83 = l82;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l84 = s_i32_0;
                                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                                    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                                    l85 = l84;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l86 = s_i32_0;
                                    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                                    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                                    l87 = l86;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l88 = s_i32_0;
                                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                                    l89 = l88;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store8(vm, 0, l90, 0u32, l64)?;
                                    ops::i32_store8(vm, 0, l90, 1u32, l65)?;
                                    ops::i32_store8(vm, 0, l90, 2u32, l66)?;
                                    ops::i32_store8(vm, 0, l90, 3u32, l67)?;
                                    ops::i32_store8(vm, 0, l90, 4u32, l68)?;
                                    ops::i32_store8(vm, 0, l90, 5u32, l69)?;
                                    ops::i32_store(vm, 0, l90, 8u32, l73)?;
                                    ops::i32_store(vm, 0, l90, 12u32, l75)?;
                                    ops::i32_store(vm, 0, l90, 16u32, l77)?;
                                    ops::i32_store(vm, 0, l90, 20u32, l79)?;
                                    ops::i32_store(vm, 0, l90, 24u32, l81)?;
                                    ops::i32_store(vm, 0, l90, 28u32, l83)?;
                                    ops::i32_store(vm, 0, l90, 32u32, l85)?;
                                    ops::i32_store(vm, 0, l90, 36u32, l87)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l90, 40u32, l89)?;
                                    l91 = l90;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store8(vm, 0, l92, 0u32, l63)?;
                                    ops::i32_store(vm, 0, l92, 4u32, l91)?;
                                    s_i32_0 = l92;
                                }
                            }
                            l93 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l93, 0u32)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
                                    l94 = s_i32_0;
                                    s_i32_0 = l94;
                                } else {
                                    break 'blk_5;
                                }
                            }
                            l95 = s_i32_0;
                            l96 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l47, 12u32)?;
                                            l97 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l95, 12u32)?;
                                            l98 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l97, l98, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l96 = 1i32;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l96, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l47, 20u32)?;
                                    l99 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l95, 12u32)?;
                                    l100 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l99, l100, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l101 = l0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l95, 12u32)?;
                                                    l102 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l101, l102, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                }
                                            }
                                        }
                                    }
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l96 = 1i32;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l96, host)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l47, 32u32)?;
                                    l103 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l103, 0u32)?;
                                    l104 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l103, 4u32)?;
                                    l105 = s_i32_0;
                                    l106 = 0i32;
                                    'blk_19: {
                                        'blk_20: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l106, l105) != 0 {
                                                break 'blk_19;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l104, ops::i32_mul(l106, 4i32)), 0u32)?;
                                            l107 = s_i32_0;
                                            'blk_21: {
                                                l108 = l47;
                                                l109 = l107;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l108, l109, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                'blk_22: {
                                                    if s_i32_0 != 0 {
                                                        l110 = l95;
                                                        l111 = l107;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l110, l111, host)?;
                                                    } else {
                                                        s_i32_0 = 0i32;
                                                    }
                                                }
                                                'blk_23: {
                                                    if s_i32_0 != 0 {
                                                        l96 = 1i32;
                                                        break 'blk_19;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l106 = ops::i32_add(l106, 1i32);
                                            continue 'blk_20;
                                            break 'blk_20;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_24: {
                                if l96 != 0 {
                                    l112 = l48;
                                    l113 = l49;
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 13usize, l112, l113, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l114 = l49;
                    l115 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l114, l115, host)?;
                    l49 = s_i64_0;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l116 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l48, host)?;
            l117 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l116, l117, host)?;
            l118 = l3;
            l119 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l118, l119, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l2, host)?;
    l120 = s_i32_0;
    return Ok(l120);
    }

    #[inline(never)]
    pub fn f_b160aa8a98ad(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l2 = s_i32_0;
    l3 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l4, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l6 = s_i32_0;
    l7 = l6;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    l8 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, l8, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l9 = s_i32_0;
    l10 = l9;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l11 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l11, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    l15 = s_i32_0;
    l16 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l16, l15) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l14, ops::i32_mul(l16, 4i32)), 0u32)?;
            l17 = s_i32_0;
            'blk_3: {
                l18 = l12;
                l19 = l17;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, l19, host)?;
                l12 = s_i32_0;
            }
            l16 = ops::i32_add(l16, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l20 = s_i32_0;
    l21 = l20;
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l22 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l21, l22, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
    l26 = s_i32_0;
    l27 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l27, l26) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l25, ops::i32_mul(l27, 4i32)), 0u32)?;
            l28 = s_i32_0;
            'blk_6: {
                l29 = l23;
                l30 = l28;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l29, l30, host)?;
                l23 = s_i32_0;
            }
            l27 = ops::i32_add(l27, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 3u32)?;
    l31 = s_i32_0;
    l32 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    l34 = s_i32_0;
    l35 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l35, l34) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l33, ops::i32_mul(l35, 4i32)), 0u32)?;
            l36 = s_i32_0;
            'blk_9: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l36, 3u32)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        l31 = 1i32;
                    } else {
                    }
                }
                l37 = l2;
                s_i32_0 = ops::i32_load(vm, 0, l36, 36u32)?;
                l38 = s_i32_0;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l37, l38, host)?;
                s_i32_0 = ops::i32_load(vm, 0, l36, 20u32)?;
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                l40 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                l41 = s_i32_0;
                l42 = 0i32;
                'blk_11: {
                    'blk_12: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l42, l41) != 0 {
                            break 'blk_11;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l40, ops::i32_mul(l42, 4i32)), 0u32)?;
                        l43 = s_i32_0;
                        'blk_13: {
                            l44 = l5;
                            l45 = l43;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l44, l45, host)?;
                            l5 = s_i32_0;
                        }
                        l42 = ops::i32_add(l42, 1i32);
                        continue 'blk_12;
                        break 'blk_12;
                    }
                }
                l46 = l6;
                s_i32_0 = ops::i32_load(vm, 0, l36, 24u32)?;
                l47 = s_i32_0;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l46, l47, host)?;
                s_i32_0 = ops::i32_load(vm, 0, l36, 28u32)?;
                l48 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                l49 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
                l50 = s_i32_0;
                l51 = 0i32;
                'blk_14: {
                    'blk_15: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l51, l50) != 0 {
                            break 'blk_14;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l49, ops::i32_mul(l51, 4i32)), 0u32)?;
                        l52 = s_i32_0;
                        'blk_16: {
                            l53 = l12;
                            l54 = l52;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l53, l54, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    l55 = l12;
                                    l56 = l52;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l55, l56, host)?;
                                    l12 = s_i32_0;
                                    l57 = l9;
                                    l58 = l52;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l57, l58, host)?;
                                } else {
                                }
                            }
                        }
                        l51 = ops::i32_add(l51, 1i32);
                        continue 'blk_15;
                        break 'blk_15;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l36, 32u32)?;
                l59 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                l60 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                l61 = s_i32_0;
                l62 = 0i32;
                'blk_18: {
                    'blk_19: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l62, l61) != 0 {
                            break 'blk_18;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l60, ops::i32_mul(l62, 4i32)), 0u32)?;
                        l63 = s_i32_0;
                        'blk_20: {
                            l64 = l23;
                            l65 = l63;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l64, l65, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    l66 = l23;
                                    l67 = l63;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l66, l67, host)?;
                                    l23 = s_i32_0;
                                    l68 = l20;
                                    l69 = l63;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l68, l69, host)?;
                                } else {
                                }
                            }
                        }
                        l62 = ops::i32_add(l62, 1i32);
                        continue 'blk_19;
                        break 'blk_19;
                    }
                }
            }
            l35 = ops::i32_add(l35, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l70 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
    l71 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 2u32)?;
    l72 = s_i32_0;
    l73 = l31;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    l74 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 5u32)?;
    l75 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l76 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    l77 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l78 = s_i32_0;
    l79 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l6, host)?;
    l80 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l9, host)?;
    l81 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l20, host)?;
    l82 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l2, host)?;
    l83 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l84 = s_i32_0;
    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
    l85 = l84;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 44i32, host)?;
    l86 = s_i32_0;
    ops::i32_store8(vm, 0, l86, 0u32, l70)?;
    ops::i32_store8(vm, 0, l86, 1u32, l71)?;
    ops::i32_store8(vm, 0, l86, 2u32, l72)?;
    ops::i32_store8(vm, 0, l86, 3u32, l73)?;
    ops::i32_store8(vm, 0, l86, 4u32, l74)?;
    ops::i32_store8(vm, 0, l86, 5u32, l75)?;
    ops::i32_store(vm, 0, l86, 8u32, l76)?;
    ops::i32_store(vm, 0, l86, 12u32, l77)?;
    ops::i32_store(vm, 0, l86, 16u32, l78)?;
    ops::i32_store(vm, 0, l86, 20u32, l79)?;
    ops::i32_store(vm, 0, l86, 24u32, l80)?;
    ops::i32_store(vm, 0, l86, 28u32, l81)?;
    ops::i32_store(vm, 0, l86, 32u32, l82)?;
    ops::i32_store(vm, 0, l86, 36u32, l83)?;
    ops::i32_store(vm, 0, l86, 40u32, l85)?;
    l87 = l86;
    return Ok(l87);
    }

    #[inline(never)]
    pub fn f_40382894501b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 128i64, host)?;
    l4 = s_i32_0;
    l5 = l3;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l7 = s_i32_0;
    l8 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l8, l7) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l6, ops::i32_mul(l8, 4i32)), 0u32)?;
            l9 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l9, 9u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l9, 10u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                l10 = l1;
                                s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                                l11 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                l12 = s_i32_0;
                'blk_6: {
                    if l12 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l9, 28u32)?;
                        l13 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l13, host)?;
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l9, 28u32)?;
                    }
                }
                l14 = s_i32_0;
                l15 = l4;
                l16 = l14;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l15, l16, host)?;
            }
            l8 = ops::i32_add(l8, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_e3f66f426d79(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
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
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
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
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 647i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 1937i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l10, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = 1i32;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    l13 = 256i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l16, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l17 = l0;
            l18 = 260i64;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l17, l21, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l22 = l0;
                    l23 = 263i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l22, l26, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l27 = l0;
                    l28 = 268i64;
                    l29 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l27, l31, host)?;
                }
            }
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l32 = 1i32;
            return Ok(l32);
        } else {
        }
    }
    l33 = l0;
    l34 = 275i64;
    l35 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l36 = s_i32_0;
    ops::i64_store(vm, 0, l36, 0u32, l34)?;
    ops::i64_store(vm, 0, l36, 8u32, l35)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l33, l37, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l38 = l0;
            l39 = 276i64;
            l40 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i64_store(vm, 0, l41, 0u32, l39)?;
            ops::i64_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l38, l42, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l43 = l0;
                    l44 = 279i64;
                    l45 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    l47 = l46;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l43, l47, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l48 = l0;
                            l49 = 280i64;
                            l50 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l51 = s_i32_0;
                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                            l52 = l51;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l48, l52, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l53 = 1i32;
            return Ok(l53);
        } else {
        }
    }
    l54 = l0;
    l55 = 307i64;
    l56 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i64_store(vm, 0, l57, 0u32, l55)?;
    ops::i64_store(vm, 0, l57, 8u32, l56)?;
    l58 = l57;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l54, l58, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l59 = l0;
            l60 = 310i64;
            l61 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i64_store(vm, 0, l62, 0u32, l60)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l59, l63, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l64 = l0;
                    l65 = 312i64;
                    l66 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l64, l68, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l69 = l0;
                    l70 = 316i64;
                    l71 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l72 = s_i32_0;
                    ops::i64_store(vm, 0, l72, 0u32, l70)?;
                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                    l73 = l72;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l69, l73, host)?;
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l74 = 1i32;
            return Ok(l74);
        } else {
        }
    }
    l75 = l0;
    l76 = 514i64;
    l77 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i64_store(vm, 0, l78, 0u32, l76)?;
    ops::i64_store(vm, 0, l78, 8u32, l77)?;
    l79 = l78;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l75, l79, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l80 = l0;
            l81 = 515i64;
            l82 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l83 = s_i32_0;
            ops::i64_store(vm, 0, l83, 0u32, l81)?;
            ops::i64_store(vm, 0, l83, 8u32, l82)?;
            l84 = l83;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l80, l84, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l85 = l0;
            l86 = 540i64;
            l87 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l88 = s_i32_0;
            ops::i64_store(vm, 0, l88, 0u32, l86)?;
            ops::i64_store(vm, 0, l88, 8u32, l87)?;
            l89 = l88;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l85, l89, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l90 = l0;
                    l91 = 541i64;
                    l92 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i64_store(vm, 0, l93, 0u32, l91)?;
                    ops::i64_store(vm, 0, l93, 8u32, l92)?;
                    l94 = l93;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l90, l94, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l95 = l0;
                    l96 = 559i64;
                    l97 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l98 = s_i32_0;
                    ops::i64_store(vm, 0, l98, 0u32, l96)?;
                    ops::i64_store(vm, 0, l98, 8u32, l97)?;
                    l99 = l98;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l95, l99, host)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            l100 = l0;
                            l101 = 560i64;
                            l102 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l103 = s_i32_0;
                            ops::i64_store(vm, 0, l103, 0u32, l101)?;
                            ops::i64_store(vm, 0, l103, 8u32, l102)?;
                            l104 = l103;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l100, l104, host)?;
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
            l105 = 1i32;
            return Ok(l105);
        } else {
        }
    }
    l106 = l0;
    l107 = 565i64;
    l108 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l109 = s_i32_0;
    ops::i64_store(vm, 0, l109, 0u32, l107)?;
    ops::i64_store(vm, 0, l109, 8u32, l108)?;
    l110 = l109;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l106, l110, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l111 = l0;
            l112 = 584i64;
            l113 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i64_store(vm, 0, l114, 0u32, l112)?;
            ops::i64_store(vm, 0, l114, 8u32, l113)?;
            l115 = l114;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l111, l115, host)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    l116 = l0;
                    l117 = 585i64;
                    l118 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l119 = s_i32_0;
                    ops::i64_store(vm, 0, l119, 0u32, l117)?;
                    ops::i64_store(vm, 0, l119, 8u32, l118)?;
                    l120 = l119;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l116, l120, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l121 = l0;
                    l122 = 610i64;
                    l123 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l124 = s_i32_0;
                    ops::i64_store(vm, 0, l124, 0u32, l122)?;
                    ops::i64_store(vm, 0, l124, 8u32, l123)?;
                    l125 = l124;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l121, l125, host)?;
                }
            }
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            l126 = 1i32;
            return Ok(l126);
        } else {
        }
    }
    l127 = l0;
    l128 = 616i64;
    l129 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i64_store(vm, 0, l130, 0u32, l128)?;
    ops::i64_store(vm, 0, l130, 8u32, l129)?;
    l131 = l130;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l127, l131, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l132 = l0;
            l133 = 638i64;
            l134 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l135 = s_i32_0;
            ops::i64_store(vm, 0, l135, 0u32, l133)?;
            ops::i64_store(vm, 0, l135, 8u32, l134)?;
            l136 = l135;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l132, l136, host)?;
        }
    }
    l137 = s_i32_0;
    return Ok(l137);
    }

    #[inline(never)]
    pub fn f_fdb8efa87f19(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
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
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 1116323i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l6 = l0;
            l7 = 1116785i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l10, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l11 = l0;
                    l12 = 1116791i64;
                    l13 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l15, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l16 = l0;
                            l17 = 1116314i64;
                            l18 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            l20 = l19;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l16, l20, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l21 = 1i32;
            return Ok(l21);
        } else {
        }
    }
    l22 = l0;
    l23 = 1116331i64;
    l24 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l22, l26, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l27 = l0;
            l28 = 1116339i64;
            l29 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l27, l31, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l32 = l0;
                    l33 = 1116345i64;
                    l34 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l32, l36, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l37 = l0;
                            l38 = 1116309i64;
                            l39 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l40 = s_i32_0;
                            ops::i64_store(vm, 0, l40, 0u32, l38)?;
                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                            l41 = l40;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l37, l41, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l42 = 1i32;
            return Ok(l42);
        } else {
        }
    }
    l43 = l0;
    l44 = 1116311i64;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    l47 = l46;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l43, l47, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l48 = l0;
            l49 = 1116312i64;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l48, l52, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l53 = l0;
                    l54 = 1114629i64;
                    l55 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l53, l57, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l58 = l0;
                            l59 = 1114630i64;
                            l60 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i64_store(vm, 0, l61, 0u32, l59)?;
                            ops::i64_store(vm, 0, l61, 8u32, l60)?;
                            vm.deduct_1(host)?;
                            l62 = l61;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l58, l62, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l63 = 1i32;
            return Ok(l63);
        } else {
        }
    }
    l64 = l0;
    l65 = 1114696i64;
    l66 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l67 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l67, 0u32, l65)?;
    ops::i64_store(vm, 0, l67, 8u32, l66)?;
    l68 = l67;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l64, l68, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l69 = l0;
            l70 = 1114698i64;
            l71 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i64_store(vm, 0, l72, 0u32, l70)?;
            ops::i64_store(vm, 0, l72, 8u32, l71)?;
            l73 = l72;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l69, l73, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l74 = l0;
                    l75 = 1114722i64;
                    l76 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i64_store(vm, 0, l77, 0u32, l75)?;
                    ops::i64_store(vm, 0, l77, 8u32, l76)?;
                    l78 = l77;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l74, l78, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l79 = l0;
                            l80 = 1114758i64;
                            l81 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l82 = s_i32_0;
                            ops::i64_store(vm, 0, l82, 0u32, l80)?;
                            ops::i64_store(vm, 0, l82, 8u32, l81)?;
                            l83 = l82;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l79, l83, host)?;
                        }
                    }
                }
            }
        }
    }
    l84 = s_i32_0;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_86556901c677(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i64 = 0i64;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        }
    }
    vm.set_mapped_i32(g_map, 0usize, 1i32)?;
    vm.set_mapped_i32(g_map, 1usize, 0i32)?;
    vm.set_mapped_i32(g_map, 2usize, 1i32)?;
    vm.set_mapped_i32(g_map, 3usize, 2i32)?;
    vm.set_mapped_i32(g_map, 4usize, 3i32)?;
    vm.set_mapped_i32(g_map, 5usize, 4i32)?;
    vm.set_mapped_i32(g_map, 6usize, 6i32)?;
    vm.set_mapped_i32(g_map, 7usize, 7i32)?;
    l0 = 0i64;
    l1 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i64_store(vm, 0, l2, 0u32, l0)?;
    ops::i64_store(vm, 0, l2, 8u32, l1)?;
    vm.set_mapped_i32(g_map, 8usize, l2)?;
    l3 = 1i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    vm.set_mapped_i32(g_map, 9usize, l5)?;
    l6 = -1i64;
    l7 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    vm.set_mapped_i32(g_map, 10usize, l8)?;
    vm.set_mapped_i32(g_map, 11usize, 5i32)?;
    vm.set_mapped_i32(g_map, 12usize, 8i32)?;
    vm.set_mapped_i32(g_map, 13usize, 9i32)?;
    vm.set_mapped_i32(g_map, 14usize, 10i32)?;
    l9 = 0i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    vm.set_mapped_i32(g_map, 15usize, l11)?;
    l12 = 1i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    vm.set_mapped_i32(g_map, 16usize, l14)?;
    l15 = -1i64;
    l16 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    vm.set_mapped_i32(g_map, 17usize, l17)?;
    l18 = 0i64;
    l19 = i64::MIN;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    vm.set_mapped_i32(g_map, 18usize, l20)?;
    l21 = -1i64;
    l22 = 9223372036854775807i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    vm.set_mapped_i32(g_map, 19usize, l23)?;
    l24 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l27 = s_i32_0;
    ops::i32_store8(vm, 0, l27, 0u32, l24)?;
    ops::i32_store(vm, 0, l27, 4u32, l26)?;
    vm.set_mapped_i32(g_map, 20usize, l27)?;
    l28 = 0i32;
    l29 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 16u32, l29)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l28)?;
    ops::i32_store(vm, 0, l32, 4u32, l31)?;
    vm.set_mapped_i32(g_map, 21usize, l32)?;
    l33 = 1i32;
    l34 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 16u32, l34)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l37 = s_i32_0;
    ops::i32_store8(vm, 0, l37, 0u32, l33)?;
    ops::i32_store(vm, 0, l37, 4u32, l36)?;
    vm.set_mapped_i32(g_map, 22usize, l37)?;
    vm.set_mapped_i32(g_map, 23usize, -1i32)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 24usize, -1i32)?;
    l38 = 1114112i64;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    vm.set_mapped_i32(g_map, 25usize, l40)?;
    l41 = 0i64;
    l42 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    vm.set_mapped_i32(g_map, 26usize, l43)?;
    l44 = 8589934592i64;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    vm.set_mapped_i32(g_map, 27usize, l46)?;
    l47 = 12884901887i64;
    l48 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    vm.set_mapped_i32(g_map, 28usize, l49)?;
    l50 = -1i64;
    l51 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    vm.set_mapped_i32(g_map, 29usize, l52)?;
    l53 = 1114112i64;
    l54 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    vm.set_mapped_i32(g_map, 30usize, l55)?;
    l56 = 3342336i64;
    l57 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l58 = s_i32_0;
    ops::i64_store(vm, 0, l58, 0u32, l56)?;
    ops::i64_store(vm, 0, l58, 8u32, l57)?;
    vm.set_mapped_i32(g_map, 31usize, l58)?;
    l59 = 1116039i64;
    l60 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i64_store(vm, 0, l61, 0u32, l59)?;
    ops::i64_store(vm, 0, l61, 8u32, l60)?;
    vm.set_mapped_i32(g_map, 32usize, l61)?;
    l62 = 15i64;
    l63 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    vm.set_mapped_i32(g_map, 33usize, l64)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_701eadfc44a2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 2512i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 2546i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l5 = l0;
            l6 = 2580i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l7 = l0;
                    l8 = 2585i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l8, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l9 = l0;
                    l10 = 2616i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l10, host)?;
                }
            }
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_fbfbd62092b2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 647i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1937i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = l0;
    l7 = 256i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l8 = l0;
            l9 = 260i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l8, l9, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l10 = l0;
                    l11 = 263i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l10, l11, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l12 = l0;
                    l13 = 268i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l13, host)?;
                }
            }
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            return Ok(l14);
        } else {
        }
    }
    l15 = l0;
    l16 = 275i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l15, l16, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l17 = l0;
            l18 = 276i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l18, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l19 = l0;
                    l20 = 279i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l19, l20, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l21 = l0;
                            l22 = 280i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l21, l22, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l23 = 1i32;
            return Ok(l23);
        } else {
        }
    }
    l24 = l0;
    l25 = 307i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l24, l25, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l26 = l0;
            l27 = 310i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l26, l27, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l28 = l0;
                    l29 = 312i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l28, l29, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l30 = l0;
                    l31 = 316i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l30, l31, host)?;
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l32 = 1i32;
            return Ok(l32);
        } else {
        }
    }
    l33 = l0;
    l34 = 514i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l33, l34, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l35 = l0;
            l36 = 515i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l35, l36, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l37 = l0;
            l38 = 540i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l37, l38, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l39 = l0;
                    l40 = 541i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l39, l40, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l41 = l0;
                    l42 = 559i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l41, l42, host)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            l43 = l0;
                            l44 = 560i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l43, l44, host)?;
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
            l45 = 1i32;
            return Ok(l45);
        } else {
        }
    }
    l46 = l0;
    l47 = 565i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l46, l47, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l48 = l0;
            l49 = 584i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l48, l49, host)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    l50 = l0;
                    l51 = 585i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l50, l51, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l52 = l0;
                    l53 = 610i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l52, l53, host)?;
                }
            }
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            l54 = 1i32;
            return Ok(l54);
        } else {
        }
    }
    l55 = l0;
    l56 = 616i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l55, l56, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l57 = l0;
            l58 = 638i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l57, l58, host)?;
        }
    }
    l59 = s_i32_0;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_1076fdfe8126(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 199i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l3 = l0;
            l4 = 203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l5 = l0;
                    l6 = 207i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            l7 = l0;
                            l8 = 212i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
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
            l9 = 1i32;
            return Ok(l9);
        } else {
        }
    }
    l10 = l0;
    l11 = 214i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l11, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l12 = l0;
            l13 = 215i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l12, l13, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l14 = l0;
                    l15 = 1424i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l14, l15, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l16 = l0;
                            l17 = 1425i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l16, l17, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l18 = l0;
                                    l19 = 1426i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l18, l19, host)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l20 = s_i32_0;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_3b654f6587b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 2211i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l3 = l0;
            l4 = 2673i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l5 = l0;
                    l6 = 2679i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l7 = l0;
                            l8 = 2202i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l8, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            return Ok(l9);
        } else {
        }
    }
    l10 = l0;
    l11 = 2219i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l11, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l12 = l0;
            l13 = 2227i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l12, l13, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l14 = l0;
                    l15 = 2233i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l14, l15, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l16 = l0;
                            l17 = 2197i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l16, l17, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l18 = 1i32;
            return Ok(l18);
        } else {
        }
    }
    l19 = l0;
    l20 = 2199i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l19, l20, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l21 = l0;
            l22 = 2200i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l21, l22, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l23 = l0;
                    l24 = 517i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l23, l24, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l25 = l0;
                            l26 = 518i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l25, l26, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l27 = 1i32;
            return Ok(l27);
        } else {
        }
    }
    l28 = l0;
    l29 = 584i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l28, l29, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l30 = l0;
            l31 = 586i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l31, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l32 = l0;
                    l33 = 610i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l32, l33, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l34 = l0;
                            l35 = 646i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l34, l35, host)?;
                        }
                    }
                }
            }
        }
    }
    l36 = s_i32_0;
    return Ok(l36);
    }

    #[inline(never)]
    pub fn f_3052073549fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 2221i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            l5 = 2238i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            return Ok(l6);
        } else {
        }
    }
    l7 = l0;
    l8 = 2456i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l8, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l9 = l0;
            l10 = 2459i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l10, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l11 = 1i32;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    l13 = 2549i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l12, l13, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l14 = l0;
            l15 = 2572i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, l15, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l16 = 1i32;
            return Ok(l16);
        } else {
        }
    }
    l17 = l0;
    l18 = 2609i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l17, l18, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l19 = l0;
            l20 = 2615i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l19, l20, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l21 = 1i32;
            return Ok(l21);
        } else {
        }
    }
    l22 = l0;
    l23 = 2674i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l22, l23, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l24 = l0;
            l25 = 2679i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l24, l25, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l26 = 1i32;
            return Ok(l26);
        } else {
        }
    }
    l27 = l0;
    l28 = 264i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l27, l28, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l29 = l0;
            l30 = 640i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l29, l30, host)?;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l31 = 1i32;
            return Ok(l31);
        } else {
        }
    }
    'blk_13: {
        if l1 != 0 {
            l32 = l0;
            l33 = 260i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l32, l33, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l34 = s_i32_0;
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_9942c61e080d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 211i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l4 = l0;
            l5 = 212i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l6 = l0;
                    l7 = 345i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, l7, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l8 = l0;
                            l9 = 484i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l8, l9, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l10 = 1i32;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l11 = l0;
            l12 = 199i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, l12, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_9791247ca108(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = 16i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l2;
            l7 = l1;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l7, host)?;
            l8 = l3;
            l9 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l8, l9, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l10 = s_i32_0;
    l11 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, l10)?;
    ops::i32_store8(vm, 0, l13, 4u32, l11)?;
    ops::i32_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_ce4b526f4aaf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_9a4b7f8a2fbe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l7, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            l11 = 0i32;
            l12 = l10;
            l13 = 246i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l14 = l10;
                    l15 = 247i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l15, host)?;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l11 = 248i32;
                } else {
                    l16 = l10;
                    l17 = 249i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l17, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l18 = l10;
                            l19 = 250i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, l19, host)?;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l11 = 251i32;
                        } else {
                            l20 = l3;
                            return Ok(l20);
                        }
                    }
                }
            }
            l21 = l3;
            l22 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l21, l22, host)?;
            l3 = s_i64_0;
            l23 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    l24 = l3;
                    l25 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l24, l25, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_7;
                    }
                    l26 = l0;
                    l27 = l3;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l26, l27, l28, host)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l29, host)?;
                    l30 = s_i32_0;
                    l31 = l30;
                    l32 = 255i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l31, l32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l33 = l3;
                            l34 = 2i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l33, l34, host)?;
                            l3 = s_i64_0;
                            l35 = l3;
                            l36 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l35, l36, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l3 = l2;
                                } else {
                                }
                            }
                        } else {
                            l37 = l3;
                            l38 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l37, l38, host)?;
                            l3 = s_i64_0;
                            l39 = l30;
                            l40 = l11;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, l40, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l23 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l23, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l41 = l3;
                    return Ok(l41);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l42 = l3;
    return Ok(l42);
    }

    #[inline(never)]
    pub fn f_8c4cf2bc60ef(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 2i64;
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, l6, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
    l9 = s_i32_0;
    l10 = 260i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = 0i32;
            return Ok(l11);
        } else {
        }
    }
    l12 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            l13 = l12;
            l14 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l13, l14, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_3;
            }
            l15 = l0;
            l16 = l12;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l15, l16, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l18, host)?;
            l19 = s_i32_0;
            l20 = l19;
            l21 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l20, l21, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l22 = l12;
                    l23 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l22, l23, host)?;
                    l12 = s_i64_0;
                    l24 = l12;
                    l25 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l24, l25, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l26 = 0i32;
                            return Ok(l26);
                        } else {
                        }
                    }
                } else {
                    l27 = l19;
                    l28 = 261i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l27, l28, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l29 = l12;
                            l30 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l29, l30, host)?;
                            l31 = s_i64_0;
                            l32 = l1;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l31, l32, host)?;
                            l33 = s_i32_0;
                            return Ok(l33);
                        } else {
                            l34 = l12;
                            l35 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l34, l35, host)?;
                            l12 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l36 = 0i32;
    return Ok(l36);
    }

    #[inline(never)]
    pub fn f_48e9221a4807(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    l4 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 4i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_4: {
                l9 = l8;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
                l10 = s_i32_0;
                s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                l11 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l12 = l8;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
                        l13 = s_i32_0;
                        s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                        l14 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l14, host)?;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l15 = 0i32;
                        return Ok(l15);
                    } else {
                    }
                }
                l16 = l8;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l16, host)?;
                l17 = s_i32_0;
                s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                l18 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l17, l18, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        l19 = 0i32;
                        return Ok(l19);
                    } else {
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l20 = 1i32;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_af5f41773c17(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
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
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 6i64;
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, l6, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
    l9 = s_i32_0;
    l10 = 260i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = 0i32;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    l13 = 1i64;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l12, l13, l14, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l15, host)?;
    l16 = s_i32_0;
    l17 = 262i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l17, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l18 = 0i32;
            return Ok(l18);
        } else {
        }
    }
    l19 = l0;
    l20 = 2i64;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l19, l20, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l22, host)?;
    l23 = s_i32_0;
    l24 = 280i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l23, l24, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l25 = 0i32;
            return Ok(l25);
        } else {
        }
    }
    l26 = l0;
    l27 = 3i64;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l28 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l26, l27, l28, host)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l29, host)?;
    l30 = s_i32_0;
    l31 = 263i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l30, l31, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l32 = 0i32;
            return Ok(l32);
        } else {
        }
    }
    l33 = 4i64;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            l34 = l33;
            l35 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l34, l35, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_6;
            }
            l36 = l0;
            l37 = l33;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l36, l37, l38, host)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l39, host)?;
            l40 = s_i32_0;
            l41 = 261i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l40, l41, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l42 = l33;
                    l43 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l42, l43, host)?;
                    l44 = s_i64_0;
                    l45 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l44, l45, host)?;
                    l46 = s_i32_0;
                    return Ok(l46);
                } else {
                }
            }
            l47 = l33;
            l48 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l47, l48, host)?;
            l33 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l49 = 0i32;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_01c3a0f72954(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    l4 = 15i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, l4, host)?;
    l5 = s_i64_0;
    l6 = l0;
    l7 = l5;
    l8 = l7;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l6, host)?;
    l9 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l10 = 1i32;
            l11 = l6;
            l12 = l7;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l10)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            s_i32_0 = l14;
        } else {
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            s_i32_0 = l18;
        }
    }
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
            l20 = s_i32_0;
            s_i32_0 = l20;
        } else {
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l21)?;
            ops::i32_store(vm, 0, l24, 4u32, l23)?;
            l25 = l24;
            return Ok(l25);
        }
    }
    l26 = s_i32_0;
    l27 = l26;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l29 = s_i32_0;
    l30 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l30, l29) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
            l31 = s_i32_0;
            'blk_5: {
                s_i64_0 = ops::i64_load(vm, 0, l31, 0u32)?;
                l32 = s_i64_0;
                l33 = l1;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
                        l34 = s_i32_0;
                        l35 = l2;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l34, l35, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        l36 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l31, 12u32)?;
                        l37 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                        l38 = s_i32_0;
                        ops::i32_store8(vm, 0, l38, 0u32, l36)?;
                        ops::i32_store(vm, 0, l38, 4u32, l37)?;
                        l39 = l38;
                        return Ok(l39);
                    } else {
                    }
                }
            }
            l30 = ops::i32_add(l30, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l40 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    l42 = l41;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
    l43 = s_i32_0;
    ops::i32_store8(vm, 0, l43, 0u32, l40)?;
    ops::i32_store(vm, 0, l43, 4u32, l42)?;
    l44 = l43;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_4f1af1c7d63c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l1;
    l5 = 15i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, l5, host)?;
    l6 = s_i64_0;
    l7 = l0;
    l8 = l6;
    l9 = l8;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l7, host)?;
    l10 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l9, l10, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l11 = 1i32;
            l12 = l7;
            l13 = l8;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l12, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l11)?;
            ops::i32_store(vm, 0, l15, 4u32, l14)?;
            s_i32_0 = l15;
        } else {
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l16)?;
            ops::i32_store(vm, 0, l19, 4u32, l18)?;
            s_i32_0 = l19;
        }
    }
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            l21 = s_i32_0;
            s_i32_0 = l21;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            s_i32_0 = l22;
        }
    }
    l23 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l23, host)?;
    l25 = s_i64_0;
    l26 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l25, l26, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
    l24 = s_i32_0;
    l27 = l24;
    l28 = l23;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l27, l28, host)?;
    l29 = l24;
    l30 = l1;
    l31 = l2;
    l32 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l33 = s_i32_0;
    ops::i64_store(vm, 0, l33, 0u32, l30)?;
    ops::i32_store(vm, 0, l33, 8u32, l31)?;
    ops::i32_store(vm, 0, l33, 12u32, l32)?;
    l34 = l33;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l29, l34, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l24, host)?;
    l35 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l36 = s_i32_0;
    l37 = l36;
    l38 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l37, l38, host)?;
    l39 = l6;
    l40 = l35;
    l41 = l39;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l36, host)?;
    l42 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l41, l42, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l43 = l36;
            l44 = l39;
            l45 = l40;
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 12usize, l43, l44, l45, host)?;
            l46 = 1i32;
            l47 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
            l48 = s_i32_0;
            ops::i32_store8(vm, 0, l48, 0u32, l46)?;
            ops::i32_store8(vm, 0, l48, 1u32, l47)?;
            s_i32_0 = l48;
        } else {
            l49 = 0i32;
            l50 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l49)?;
            ops::i32_store8(vm, 0, l51, 1u32, l50)?;
            s_i32_0 = l51;
        }
    }
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 1u32)?;
            l53 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l36, host)?;
    l54 = s_i32_0;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_dc9a19c7cc73(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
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
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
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
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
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
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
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
    let mut l204: i64 = 0i64;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            l5 = 1i32;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l4)?;
            ops::i32_store8(vm, 0, l7, 4u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l1, host)?;
    l9 = s_i64_0;
    l10 = l9;
    l11 = 4096i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l10, l11, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l12 = s_i64_0;
    l14 = l9;
    l15 = l12;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l14, l15, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
    l13 = s_i32_0;
    l16 = l0;
    l17 = 0i32;
    l18 = 0i32;
    l19 = 0i32;
    l20 = 0i32;
    l21 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l22 = s_i32_0;
    l23 = 0i32;
    l24 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            l25 = l24;
            l26 = l9;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l25, l26, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_3;
            }
            l27 = l1;
            l28 = l24;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l27, l28, l29, host)?;
            l30 = s_i32_0;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l31, host)?;
            l32 = s_i32_0;
            l33 = l32;
            l34 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l33, l34, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l35 = l13;
                    l36 = l30;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l35, l36, host)?;
                    l37 = l24;
                    l38 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l37, l38, host)?;
                    l39 = s_i64_0;
                    l40 = l39;
                    l41 = l9;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l40, l41, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l42 = l1;
                            l43 = l39;
                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                            l44 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l42, l43, l44, host)?;
                            l45 = s_i32_0;
                            l46 = l13;
                            l47 = l45;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l46, l47, host)?;
                            l48 = l45;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l48, host)?;
                            l22 = s_i32_0;
                            l23 = 1i32;
                            l49 = l39;
                            l50 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l49, l50, host)?;
                            l24 = s_i64_0;
                        } else {
                            l22 = 255i32;
                            l23 = 1i32;
                            l24 = l39;
                        }
                    }
                    continue 'blk_4;
                } else {
                }
            }
            'blk_7: {
                if l17 != 0 {
                    l51 = l32;
                    l52 = l18;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l51, l52, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l17 = 0i32;
                            l53 = l13;
                            l54 = l30;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l53, l54, host)?;
                        } else {
                            l55 = l32;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l56 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l55, l56, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l57 = l30;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l57, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l58 = l30;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l58, host)?;
                                    l59 = s_i32_0;
                                    l60 = l2;
                                    l61 = l59;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l60, l61, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l62 = l16;
                                            l63 = l59;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l62, l63, host)?;
                                            l64 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
                                            l16 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
                                            l65 = s_i32_0;
                                            l66 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l65, l66, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    l67 = l64;
                                                    return Ok(l67);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
                                            l68 = s_i32_0;
                                            l69 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l68, l69, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l64, 8u32)?;
                                                    l70 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l70, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l71 = l13;
                                                    s_i32_0 = ops::i32_load(vm, 0, l64, 8u32)?;
                                                    l72 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l71, l72, host)?;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l22 = s_i32_0;
                                                    l23 = 1i32;
                                                    l73 = l24;
                                                    l74 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l73, l74, host)?;
                                                    l24 = s_i64_0;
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
                            l75 = l13;
                            l76 = l30;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l75, l76, host)?;
                        }
                    }
                    l22 = l32;
                    l23 = 1i32;
                    l77 = l24;
                    l78 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l77, l78, host)?;
                    l24 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            'blk_15: {
                if l19 != 0 {
                    l79 = l32;
                    l80 = 271i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l79, l80, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l19 = 0i32;
                            l81 = l13;
                            l82 = l30;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l81, l82, host)?;
                        } else {
                            l83 = l32;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l84 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l83, l84, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    l85 = l30;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l85, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    l86 = l30;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l86, host)?;
                                    l87 = s_i32_0;
                                    l88 = l2;
                                    l89 = l87;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l88, l89, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            l90 = l16;
                                            l91 = l87;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l90, l91, host)?;
                                            l92 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l92, 0u32)?;
                                            l16 = s_i32_0;
                                            vm.deduct_1(host)?;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l92, 4u32)?;
                                            l93 = s_i32_0;
                                            l94 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l93, l94, host)?;
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    l95 = l92;
                                                    return Ok(l95);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l92, 4u32)?;
                                            l96 = s_i32_0;
                                            l97 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l96, l97, host)?;
                                            'blk_21: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l92, 8u32)?;
                                                    l98 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l98, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    l99 = l13;
                                                    s_i32_0 = ops::i32_load(vm, 0, l92, 8u32)?;
                                                    l100 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l99, l100, host)?;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l22 = s_i32_0;
                                                    l23 = 1i32;
                                                    l101 = l24;
                                                    l102 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l101, l102, host)?;
                                                    l24 = s_i64_0;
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
                            l103 = l13;
                            l104 = l30;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l103, l104, host)?;
                        }
                    }
                    l22 = l32;
                    l23 = 1i32;
                    vm.deduct_1(host)?;
                    l105 = l24;
                    l106 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l105, l106, host)?;
                    l24 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            'blk_23: {
                if l20 != 0 {
                    l107 = l32;
                    l108 = 261i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l107, l108, host)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l20 = 0i32;
                            l21 = 0i32;
                            l109 = l13;
                            l110 = l30;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l109, l110, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l21, host)?;
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    l111 = l32;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l112 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l111, l112, host)?;
                                    'blk_26: {
                                        if s_i32_0 != 0 {
                                            l113 = l30;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l113, host)?;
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
                                    l114 = l30;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l114, host)?;
                                    l115 = s_i32_0;
                                    l116 = l2;
                                    l117 = l115;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l116, l117, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l23, host)?;
                                            'blk_29: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l118 = l22;
                                                    l119 = 616i32;
                                                    vm.deduct_1(host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l118, l119, host)?;
                                                    'blk_30: {
                                                        if s_i32_0 != 0 {
                                                            l120 = l22;
                                                            l121 = 640i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l120, l121, host)?;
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
                                    l122 = s_i32_0;
                                    'blk_31: {
                                        if l122 != 0 {
                                            vm.deduct_1(host)?;
                                            l123 = l16;
                                            l124 = l115;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l123, l124, host)?;
                                            l125 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                                            l16 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 4u32)?;
                                            l126 = s_i32_0;
                                            l127 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l126, l127, host)?;
                                            'blk_32: {
                                                if s_i32_0 != 0 {
                                                    l128 = l125;
                                                    return Ok(l128);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 4u32)?;
                                            l129 = s_i32_0;
                                            l130 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l129, l130, host)?;
                                            'blk_33: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l125, 8u32)?;
                                                    l131 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l131, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_34: {
                                                if s_i32_0 != 0 {
                                                    l132 = l13;
                                                    s_i32_0 = ops::i32_load(vm, 0, l125, 8u32)?;
                                                    l133 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l132, l133, host)?;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l22 = s_i32_0;
                                                    l23 = 1i32;
                                                    l134 = l24;
                                                    l135 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l134, l135, host)?;
                                                    l24 = s_i64_0;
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
                            vm.deduct_1(host)?;
                            l136 = l13;
                            l137 = l30;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l136, l137, host)?;
                        }
                    }
                    l22 = l32;
                    l23 = 1i32;
                    l138 = l24;
                    l139 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l138, l139, host)?;
                    l24 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            l140 = l32;
            l141 = 246i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l140, l141, host)?;
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l142 = l32;
                    l143 = 247i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l142, l143, host)?;
                }
            }
            'blk_36: {
                if s_i32_0 != 0 {
                    l17 = 1i32;
                    vm.deduct_1(host)?;
                    l18 = 248i32;
                    l144 = l13;
                    l145 = l30;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l144, l145, host)?;
                } else {
                    l146 = l32;
                    vm.deduct_1(host)?;
                    l147 = 249i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l146, l147, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l148 = l32;
                            l149 = 250i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l148, l149, host)?;
                        }
                    }
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l17 = 1i32;
                            l18 = 251i32;
                            l150 = l13;
                            l151 = l30;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l150, l151, host)?;
                        } else {
                            l152 = l32;
                            l153 = 270i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l152, l153, host)?;
                            'blk_39: {
                                if s_i32_0 != 0 {
                                    l19 = 1i32;
                                    l154 = l13;
                                    l155 = l30;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l154, l155, host)?;
                                } else {
                                    l156 = l32;
                                    l157 = 260i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l156, l157, host)?;
                                    'blk_40: {
                                        if s_i32_0 != 0 {
                                            l20 = 1i32;
                                            l158 = l1;
                                            l159 = l24;
                                            l160 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l159, l160, host)?;
                                            l161 = s_i64_0;
                                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                            l162 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l158, l161, l162, host)?;
                                            l163 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l163, host)?;
                                            l164 = s_i32_0;
                                            l165 = l1;
                                            l166 = l24;
                                            l167 = 2i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l166, l167, host)?;
                                            l168 = s_i64_0;
                                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                            l169 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l165, l168, l169, host)?;
                                            l170 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l170, host)?;
                                            l171 = s_i32_0;
                                            l172 = l164;
                                            l173 = 640i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l172, l173, host)?;
                                            'blk_41: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l174 = l164;
                                                    l175 = 262i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l174, l175, host)?;
                                                    'blk_42: {
                                                        if s_i32_0 != 0 {
                                                            l176 = l171;
                                                            l177 = 640i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l176, l177, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                            l21 = s_i32_0;
                                            l178 = l13;
                                            l179 = l30;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l178, l179, host)?;
                                        } else {
                                            l180 = l32;
                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                            l181 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l180, l181, host)?;
                                            'blk_43: {
                                                if s_i32_0 != 0 {
                                                    l182 = l30;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l182, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_44: {
                                                if s_i32_0 != 0 {
                                                    l183 = l30;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l183, host)?;
                                                    l184 = s_i32_0;
                                                    l185 = l2;
                                                    l186 = l184;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l185, l186, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                    'blk_45: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l23, host)?;
                                                            'blk_46: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l187 = l22;
                                                                    l188 = 616i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l187, l188, host)?;
                                                                    'blk_47: {
                                                                        if s_i32_0 != 0 {
                                                                            l189 = l22;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l189, host)?;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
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
                                                    l190 = s_i32_0;
                                                    'blk_48: {
                                                        if l190 != 0 {
                                                            l191 = l16;
                                                            l192 = l184;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l191, l192, host)?;
                                                            l193 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l193, 0u32)?;
                                                            l16 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l193, 4u32)?;
                                                            l194 = s_i32_0;
                                                            l195 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l194, l195, host)?;
                                                            'blk_49: {
                                                                if s_i32_0 != 0 {
                                                                    l196 = l193;
                                                                    return Ok(l196);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l193, 4u32)?;
                                                            l197 = s_i32_0;
                                                            l198 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l197, l198, host)?;
                                                            'blk_50: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l193, 8u32)?;
                                                                    l199 = s_i32_0;
                                                                    l200 = l199;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l200, host)?;
                                                                    'blk_51: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l201 = l199;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l201, host)?;
                                                                        }
                                                                    }
                                                                    'blk_52: {
                                                                        if s_i32_0 != 0 {
                                                                            l202 = l13;
                                                                            l203 = l199;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l202, l203, host)?;
                                                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                            l22 = s_i32_0;
                                                                            l23 = 1i32;
                                                                            l204 = l24;
                                                                            l205 = 1i64;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l204, l205, host)?;
                                                                            l24 = s_i64_0;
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
                                            l206 = l13;
                                            l207 = l30;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l206, l207, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l22 = l32;
            l23 = 1i32;
            l208 = l24;
            l209 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l208, l209, host)?;
            l24 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l210 = l16;
    l211 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l13, host)?;
    l212 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l213 = s_i32_0;
    ops::i32_store(vm, 0, l213, 0u32, l210)?;
    ops::i32_store8(vm, 0, l213, 4u32, l211)?;
    ops::i32_store(vm, 0, l213, 8u32, l212)?;
    l214 = l213;
    return Ok(l214);
    }

    #[inline(never)]
    pub fn f_f3525a38dd5d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    l4 = l0;
    l5 = 0i64;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l4, l5, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l7, host)?;
    l8 = s_i32_0;
    l9 = 1927i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l9, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = 1i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    l11 = l0;
    let __t0 = l11;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
    }

    #[inline(never)]
    pub fn f_f3525a38dd5d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f3525a38dd5d_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_36f533d95525(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l2, host)?;
    l3 = s_i64_0;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = l2;
    l7 = 0i64;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l6, l7, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l10 = s_i32_0;
    l11 = l10;
    l12 = 2192i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l12, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l13 = l10;
            l14 = 2221i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l14, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l15 = l10;
                    l16 = 2203i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l15, l16, host)?;
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l17 = 1i32;
            return Ok(l17);
        } else {
        }
    }
    l18 = l10;
    l19 = 2217i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l18, l19, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l20 = l10;
            l21 = 2223i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l20, l21, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l22 = l10;
                    l23 = 2224i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l23, host)?;
                }
            }
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l24 = 1i32;
            return Ok(l24);
        } else {
        }
    }
    l25 = l10;
    l26 = 2230i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l27 = l10;
            l28 = 2199i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l27, l28, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l29 = l10;
                    l30 = 2200i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, l30, host)?;
                }
            }
        }
    }
    l31 = s_i32_0;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_8dee1d807b10(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                        l11 = 647i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l11, host)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                l12 = l7;
                                l13 = 1928i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l13, host)?;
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
                        l14 = 1i32;
                        return Ok(l14);
                    } else {
                    }
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l15 = 0i32;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_fca7f1d75c45(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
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
                l23 = l3;
                l24 = l1;
                l25 = l22;
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l23, l24, l25, host)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l27 = l3;
                        l28 = 2i32;
                        s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
                        l29 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l30 = s_i32_0;
                        ops::i32_store(vm, 0, l30, 0u32, l27)?;
                        ops::i32_store8(vm, 0, l30, 4u32, l28)?;
                        ops::i32_store(vm, 0, l30, 8u32, l29)?;
                        l31 = l30;
                        return Ok(l31);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                l33 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                l34 = s_i32_0;
                l35 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l35, l34) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l33, ops::i32_mul(l35, 4i32)), 0u32)?;
                        l36 = s_i32_0;
                        'blk_7: {
                            l37 = l3;
                            s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                            l38 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l37, l38, host)?;
                            l39 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l40 = l3;
                                    l41 = 2i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                                    l42 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l43 = s_i32_0;
                                    ops::i32_store(vm, 0, l43, 0u32, l40)?;
                                    ops::i32_store8(vm, 0, l43, 4u32, l41)?;
                                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                                    l44 = l43;
                                    return Ok(l44);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 5u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                                    l45 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l45, host)?;
                                    l46 = s_i32_0;
                                    l47 = l46;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l47, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l48 = l3;
                                            l49 = l46;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l48, l49, host)?;
                                            l50 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                                            l3 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                                            l51 = s_i32_0;
                                            l52 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l51, l52, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    l53 = l50;
                                                    return Ok(l53);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                                            l54 = s_i32_0;
                                            l55 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l54, l55, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
                                                    'blk_13: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                                                            l56 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l56, host)?;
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
                                                    l57 = l3;
                                                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                                                    l58 = s_i32_0;
                                                    l59 = l46;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                                    l60 = s_i32_0;
                                                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                                                    ops::i32_store(vm, 0, l60, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l60, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l60, 16u32, l59)?;
                                                    l61 = l60;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l57, l58, l61, host)?;
                                                    l62 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                                                    l3 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 4u32)?;
                                                    l63 = s_i32_0;
                                                    l64 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l63, l64, host)?;
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            l65 = l62;
                                                            return Ok(l65);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 4u32)?;
                                                    l66 = s_i32_0;
                                                    l67 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l66, l67, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l62, 8u32)?;
                                                            l68 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l68, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            l69 = l3;
                                                            l70 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l62, 8u32)?;
                                                            l71 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l72 = s_i32_0;
                                                            ops::i32_store(vm, 0, l72, 0u32, l69)?;
                                                            ops::i32_store8(vm, 0, l72, 4u32, l70)?;
                                                            ops::i32_store(vm, 0, l72, 8u32, l71)?;
                                                            l73 = l72;
                                                            return Ok(l73);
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
                        l35 = ops::i32_add(l35, 1i32);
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
    l74 = l3;
    l75 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    l77 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, l74)?;
    ops::i32_store8(vm, 0, l78, 4u32, l75)?;
    ops::i32_store(vm, 0, l78, 8u32, l77)?;
    l79 = l78;
    return Ok(l79);
    }

    #[inline(never)]
    pub fn f_fd68c93cfe8b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            return Ok(l4);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l5 = s_i64_0;
    l6 = l5;
    l7 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = l0;
            return Ok(l8);
        } else {
        }
    }
    l9 = l0;
    l10 = 0i64;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l9, l10, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
    l13 = s_i32_0;
    l14 = 1927i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l14, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l15 = l0;
            l16 = l5;
            l17 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l16, l17, host)?;
            l18 = s_i64_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l15, l18, l19, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l20, host)?;
            l21 = s_i32_0;
            l22 = 1928i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l22, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l23 = l0;
            l24 = 1i64;
            l25 = l5;
            l26 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l25, l26, host)?;
            l27 = s_i64_0;
            l28 = l24;
            l29 = l27;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l28, l29, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l30 = l27;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l23, host)?;
                    l31 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l30, l31, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l32 = 1i32;
                    l33 = l23;
                    l34 = l24;
                    l35 = l27;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l33, l34, l35, host)?;
                    l36 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l32)?;
                    ops::i32_store(vm, 0, l37, 4u32, l36)?;
                    s_i32_0 = l37;
                } else {
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l38)?;
                    ops::i32_store(vm, 0, l41, 4u32, l40)?;
                    s_i32_0 = l41;
                }
            }
            l42 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = l43;
                } else {
                    s_i32_0 = l0;
                }
            }
        } else {
            s_i32_0 = l0;
        }
    }
    l44 = s_i32_0;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_82a7970240a6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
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
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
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
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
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
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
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
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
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
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i64 = 0i64;
    let mut l213: i64 = 0i64;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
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
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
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
    let mut l250: i64 = 0i64;
    let mut l251: i64 = 0i64;
    let mut l252: i32 = 0i32;
    let mut l253: i64 = 0i64;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i64 = 0i64;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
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
    let mut l315: i64 = 0i64;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i64 = 0i64;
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
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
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
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i64 = 0i64;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i64 = 0i64;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i64 = 0i64;
    let mut l369: i64 = 0i64;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i64 = 0i64;
    let mut l373: i64 = 0i64;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    l6 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l7 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l8 = s_i64_0;
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l10 = l9;
            l11 = l8;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l10, l11, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l12 = l1;
            l13 = l9;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l12, l13, l14, host)?;
            l15 = s_i32_0;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l16, host)?;
            l17 = s_i32_0;
            l18 = l17;
            l19 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l18, l19, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l20 = l7;
                    l21 = l15;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l20, l21, host)?;
                    l22 = l9;
                    l23 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l22, l23, host)?;
                    l24 = s_i64_0;
                    l25 = l24;
                    l26 = l8;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l25, l26, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l27 = l7;
                            l28 = l1;
                            l29 = l24;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l30 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l28, l29, l30, host)?;
                            l31 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l27, l31, host)?;
                            l32 = l24;
                            l33 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l32, l33, host)?;
                            l9 = s_i64_0;
                        } else {
                            l9 = l24;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l34 = l17;
            l35 = 203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l34, l35, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l36 = l7;
                    l37 = l15;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l36, l37, host)?;
                    l38 = l9;
                    l39 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l38, l39, host)?;
                    l9 = s_i64_0;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            l40 = l9;
                            l41 = l8;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l40, l41, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_6;
                            }
                            l42 = l1;
                            l43 = l9;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l44 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l42, l43, l44, host)?;
                            l45 = s_i32_0;
                            l46 = l7;
                            l47 = l45;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l46, l47, host)?;
                            l48 = l9;
                            l49 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l48, l49, host)?;
                            l9 = s_i64_0;
                            l50 = l45;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l50, host)?;
                            l51 = s_i32_0;
                            l52 = 204i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l51, l52, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    break 'blk_6;
                                } else {
                                }
                            }
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l53 = l17;
            l54 = 6i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l53, l54, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l55 = l7;
                    l56 = l15;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l55, l56, host)?;
                    l57 = l9;
                    l58 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l57, l58, host)?;
                    l9 = s_i64_0;
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            l59 = l9;
                            l60 = l8;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l59, l60, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_10;
                            }
                            l61 = l1;
                            l62 = l9;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l63 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l61, l62, l63, host)?;
                            l64 = s_i32_0;
                            l65 = l7;
                            l66 = l64;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l65, l66, host)?;
                            l67 = l9;
                            l68 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l67, l68, host)?;
                            l9 = s_i64_0;
                            l69 = l64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l69, host)?;
                            l70 = s_i32_0;
                            l71 = 7i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l70, l71, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    break 'blk_10;
                                } else {
                                }
                            }
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l72 = l17;
            l73 = 270i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l72, l73, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l74 = l7;
                    l75 = l15;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l74, l75, host)?;
                    l76 = l9;
                    l77 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l76, l77, host)?;
                    l9 = s_i64_0;
                    'blk_14: {
                        'blk_15: loop {
                            vm.deduct_1(host)?;
                            l78 = l9;
                            l79 = l8;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l78, l79, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_14;
                            }
                            l80 = l1;
                            l81 = l9;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l82 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l80, l81, l82, host)?;
                            l83 = s_i32_0;
                            l84 = l83;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l84, host)?;
                            l85 = s_i32_0;
                            l86 = l85;
                            l87 = 255i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l86, l87, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l88 = l7;
                                    l89 = l83;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l88, l89, host)?;
                                    l90 = l9;
                                    l91 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l90, l91, host)?;
                                    l92 = s_i64_0;
                                    l93 = l92;
                                    l94 = l8;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l93, l94, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l95 = l7;
                                            l96 = l1;
                                            l97 = l92;
                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                            l98 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l96, l97, l98, host)?;
                                            l99 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l95, l99, host)?;
                                            l100 = l92;
                                            l101 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l100, l101, host)?;
                                            l9 = s_i64_0;
                                        } else {
                                            l9 = l92;
                                        }
                                    }
                                    continue 'blk_15;
                                } else {
                                }
                            }
                            l102 = l7;
                            l103 = l83;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l102, l103, host)?;
                            l104 = l9;
                            l105 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l104, l105, host)?;
                            l9 = s_i64_0;
                            l106 = l85;
                            l107 = 271i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l106, l107, host)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    break 'blk_14;
                                } else {
                                }
                            }
                            continue 'blk_15;
                            break 'blk_15;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l108 = l17;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l109 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l108, l109, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l110 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l110, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l111 = l15;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l111, host)?;
                            l112 = s_i32_0;
                            l113 = l4;
                            l114 = l112;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l113, l114, host)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    l115 = l5;
                                    l116 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 52i32, host)?;
                                    l117 = s_i32_0;
                                    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                                    ops::i32_store(vm, 0, l117, 4u32, 36i32)?;
                                    ops::i32_store(vm, 0, l117, 8u32, 36i32)?;
                                    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l117, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l117, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l117, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l117, 40u32, 8390891550143434067i64)?;
                                    ops::i32_store8(vm, 0, l117, 48u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l117, 49u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l117, 50u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l117, 51u32, 100i32)?;
                                    l118 = l117;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l118, host)?;
                                    l119 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l120 = s_i32_0;
                                    ops::i32_store(vm, 0, l120, 0u32, l115)?;
                                    ops::i32_store8(vm, 0, l120, 4u32, l116)?;
                                    ops::i32_store(vm, 0, l120, 8u32, l119)?;
                                    l121 = l120;
                                    return Ok(l121);
                                } else {
                                }
                            }
                            l122 = l5;
                            l123 = l15;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l122, l123, host)?;
                            vm.deduct_1(host)?;
                            l124 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l124, 4u32)?;
                            l125 = s_i32_0;
                            l126 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l125, l126, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    l127 = l5;
                                    l128 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l124, 8u32)?;
                                    l129 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l130 = s_i32_0;
                                    ops::i32_store(vm, 0, l130, 0u32, l127)?;
                                    ops::i32_store8(vm, 0, l130, 4u32, l128)?;
                                    ops::i32_store(vm, 0, l130, 8u32, l129)?;
                                    l131 = l130;
                                    return Ok(l131);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l124, 4u32)?;
                            l132 = s_i32_0;
                            l133 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l132, l133, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    l134 = l4;
                                    l135 = l112;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l134, l135, host)?;
                                    l136 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l124, 8u32)?;
                                    l137 = s_i32_0;
                                    l138 = l6;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l137, l138, host)?;
                                    l139 = s_i32_0;
                                    l140 = l5;
                                    l141 = l139;
                                    l142 = l6;
                                    l143 = l3;
                                    l144 = l136;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_82a7970240a6(vm, dispatch, g_map, c_map, l140, l141, l142, l143, l144, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l145 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l145, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l145, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    'blk_24: {
                                        if s_i32_0 != 0 {
                                            l146 = l145;
                                            return Ok(l146);
                                        } else {
                                        }
                                    }
                                    l147 = l7;
                                    s_i32_0 = ops::i32_load(vm, 0, l145, 8u32)?;
                                    l148 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l147, l148, host)?;
                                    l149 = l9;
                                    l150 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l149, l150, host)?;
                                    l9 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l151 = l17;
                    l152 = 1927i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l151, l152, host)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l153 = l17;
                            l154 = 260i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l153, l154, host)?;
                        }
                    }
                    'blk_26: {
                        if s_i32_0 != 0 {
                            l155 = l6;
                            l156 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l155, l156, host)?;
                            l6 = s_i64_0;
                        } else {
                            l157 = l17;
                            l158 = 1928i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l157, l158, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l159 = l17;
                                    l160 = 261i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l159, l160, host)?;
                                }
                            }
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    l161 = l6;
                                    l162 = 0i64;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 21usize, l161, l162, host)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            l163 = l6;
                                            l164 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 22usize, l163, l164, host)?;
                                            l6 = s_i64_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                    }
                    l165 = l7;
                    l166 = l15;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l165, l166, host)?;
                    l167 = l9;
                    l168 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l167, l168, host)?;
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l169 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l169, host)?;
            l170 = s_i32_0;
            l171 = l170;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l172 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l171, l172, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l173 = l170;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l173, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    'blk_31: {
                        if s_i32_0 != 0 {
                            l174 = l15;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l174, host)?;
                            l175 = s_i32_0;
                            l176 = l4;
                            l177 = l175;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l176, l177, host)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    l178 = l5;
                                    l179 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 52i32, host)?;
                                    l180 = s_i32_0;
                                    ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
                                    ops::i32_store(vm, 0, l180, 4u32, 36i32)?;
                                    ops::i32_store(vm, 0, l180, 8u32, 36i32)?;
                                    ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l180, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l180, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l180, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l180, 40u32, 8390891550143434067i64)?;
                                    ops::i32_store8(vm, 0, l180, 48u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l180, 49u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l180, 50u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l180, 51u32, 100i32)?;
                                    l181 = l180;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l181, host)?;
                                    l182 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l183 = s_i32_0;
                                    ops::i32_store(vm, 0, l183, 0u32, l178)?;
                                    ops::i32_store8(vm, 0, l183, 4u32, l179)?;
                                    ops::i32_store(vm, 0, l183, 8u32, l182)?;
                                    l184 = l183;
                                    return Ok(l184);
                                } else {
                                }
                            }
                            l185 = l5;
                            l186 = l15;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l185, l186, host)?;
                            l187 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l187, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l187, 4u32)?;
                            l188 = s_i32_0;
                            l189 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l188, l189, host)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    l190 = l5;
                                    l191 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l187, 8u32)?;
                                    l192 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l193 = s_i32_0;
                                    ops::i32_store(vm, 0, l193, 0u32, l190)?;
                                    ops::i32_store8(vm, 0, l193, 4u32, l191)?;
                                    ops::i32_store(vm, 0, l193, 8u32, l192)?;
                                    l194 = l193;
                                    return Ok(l194);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l187, 4u32)?;
                            l195 = s_i32_0;
                            l196 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l195, l196, host)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    l197 = l4;
                                    l198 = l175;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l197, l198, host)?;
                                    l199 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l187, 8u32)?;
                                    l200 = s_i32_0;
                                    l201 = l6;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l200, l201, host)?;
                                    l202 = s_i32_0;
                                    l203 = l5;
                                    l204 = l202;
                                    l205 = l6;
                                    l206 = l3;
                                    l207 = l199;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_82a7970240a6(vm, dispatch, g_map, c_map, l203, l204, l205, l206, l207, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l208 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l208, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l208, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    'blk_35: {
                                        if s_i32_0 != 0 {
                                            l209 = l208;
                                            return Ok(l209);
                                        } else {
                                        }
                                    }
                                    l210 = l7;
                                    s_i32_0 = ops::i32_load(vm, 0, l208, 8u32)?;
                                    l211 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l210, l211, host)?;
                                    l212 = l9;
                                    l213 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l212, l213, host)?;
                                    l9 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l214 = l7;
                    vm.deduct_1(host)?;
                    l215 = l15;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l214, l215, host)?;
                    l216 = l9;
                    l217 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l216, l217, host)?;
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l218 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l218, host)?;
            l219 = s_i32_0;
            l220 = l219;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l220, host)?;
            vm.deduct_1(host)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    l221 = l3;
                    l222 = l219;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l221, l222, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            l223 = l5;
                            l224 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 47i32, host)?;
                            l225 = s_i32_0;
                            ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
                            ops::i32_store(vm, 0, l225, 4u32, 31i32)?;
                            ops::i32_store(vm, 0, l225, 8u32, 31i32)?;
                            ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l225, 16u32, 8675375877181372739i64)?;
                            ops::i64_store(vm, 0, l225, 24u32, 2334956330750468464i64)?;
                            ops::i64_store(vm, 0, l225, 32u32, 4708267568373264999i64)?;
                            ops::i32_store8(vm, 0, l225, 40u32, 83i32)?;
                            ops::i32_store8(vm, 0, l225, 41u32, 77i32)?;
                            ops::i32_store8(vm, 0, l225, 42u32, 32i32)?;
                            ops::i32_store8(vm, 0, l225, 43u32, 110i32)?;
                            ops::i32_store8(vm, 0, l225, 44u32, 111i32)?;
                            ops::i32_store8(vm, 0, l225, 45u32, 100i32)?;
                            ops::i32_store8(vm, 0, l225, 46u32, 101i32)?;
                            l226 = l225;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l226, host)?;
                            l227 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                            l228 = s_i32_0;
                            ops::i32_store(vm, 0, l228, 0u32, l223)?;
                            ops::i32_store8(vm, 0, l228, 4u32, l224)?;
                            ops::i32_store(vm, 0, l228, 8u32, l227)?;
                            l229 = l228;
                            return Ok(l229);
                        } else {
                        }
                    }
                    l230 = l5;
                    l231 = l219;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l230, l231, host)?;
                    l232 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l232, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l232, 4u32)?;
                    l233 = s_i32_0;
                    l234 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l233, l234, host)?;
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l235 = l5;
                            l236 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l232, 8u32)?;
                            l237 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                            l238 = s_i32_0;
                            ops::i32_store(vm, 0, l238, 0u32, l235)?;
                            ops::i32_store8(vm, 0, l238, 4u32, l236)?;
                            ops::i32_store(vm, 0, l238, 8u32, l237)?;
                            l239 = l238;
                            return Ok(l239);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l232, 4u32)?;
                    l240 = s_i32_0;
                    l241 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l240, l241, host)?;
                    'blk_39: {
                        if s_i32_0 != 0 {
                            l242 = l5;
                            l243 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 54i32, host)?;
                            l244 = s_i32_0;
                            ops::i32_store(vm, 0, l244, 0u32, ops::i32_add(l244, 16i32))?;
                            ops::i32_store(vm, 0, l244, 4u32, 38i32)?;
                            ops::i32_store(vm, 0, l244, 8u32, 38i32)?;
                            ops::i32_store(vm, 0, l244, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l244, 16u32, 4708267568373264967i64)?;
                            ops::i64_store(vm, 0, l244, 24u32, 2334382411613228371i64)?;
                            ops::i64_store(vm, 0, l244, 32u32, 7598543892943762281i64)?;
                            ops::i64_store(vm, 0, l244, 40u32, 7955925892589447022i64)?;
                            ops::i32_store8(vm, 0, l244, 48u32, 97i32)?;
                            ops::i32_store8(vm, 0, l244, 49u32, 99i32)?;
                            ops::i32_store8(vm, 0, l244, 50u32, 116i32)?;
                            ops::i32_store8(vm, 0, l244, 51u32, 105i32)?;
                            ops::i32_store8(vm, 0, l244, 52u32, 118i32)?;
                            ops::i32_store8(vm, 0, l244, 53u32, 101i32)?;
                            l245 = l244;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l245, host)?;
                            l246 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                            l247 = s_i32_0;
                            ops::i32_store(vm, 0, l247, 0u32, l242)?;
                            ops::i32_store8(vm, 0, l247, 4u32, l243)?;
                            ops::i32_store(vm, 0, l247, 8u32, l246)?;
                            l248 = l247;
                            return Ok(l248);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l232, 8u32)?;
                    l249 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l249, host)?;
                    l250 = s_i64_0;
                    l251 = 3i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 28usize, l250, l251, host)?;
                    'blk_40: {
                        if s_i32_0 != 0 {
                            l252 = l249;
                            l253 = 0i64;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l254 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l252, l253, l254, host)?;
                            l255 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l255, host)?;
                            l256 = s_i32_0;
                            l257 = 586i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l256, l257, host)?;
                            'blk_41: {
                                if s_i32_0 != 0 {
                                    l258 = l249;
                                    l259 = 1i64;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l260 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l258, l259, l260, host)?;
                                    l261 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l261, host)?;
                                    l262 = s_i32_0;
                                    l263 = 615i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l262, l263, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    vm.deduct_1(host)?;
                    l264 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 16i32, host)?;
                    l266 = s_i32_0;
                    ops::i32_store(vm, 0, l266, 0u32, ops::i32_add(l266, 16i32))?;
                    ops::i32_store(vm, 0, l266, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l266, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l266, 12u32, 1i32)?;
                    l265 = l266;
                    l268 = l3;
                    l269 = l219;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l268, l269, host)?;
                    l267 = s_i32_0;
                    l270 = l4;
                    'blk_42: {
                        if l264 != 0 {
                            l271 = l4;
                            l272 = l219;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l271, l272, host)?;
                            'blk_43: {
                                if s_i32_0 != 0 {
                                    l273 = l5;
                                    l274 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 59i32, host)?;
                                    l275 = s_i32_0;
                                    ops::i32_store(vm, 0, l275, 0u32, ops::i32_add(l275, 16i32))?;
                                    ops::i32_store(vm, 0, l275, 4u32, 43i32)?;
                                    ops::i32_store(vm, 0, l275, 8u32, 43i32)?;
                                    ops::i32_store(vm, 0, l275, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l275, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l275, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l275, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l275, 40u32, 8388363798446099795i64)?;
                                    ops::i64_store(vm, 0, l275, 48u32, 7526766700062253177i64)?;
                                    ops::i32_store8(vm, 0, l275, 56u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l275, 57u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l275, 58u32, 100i32)?;
                                    l276 = l275;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l276, host)?;
                                    l277 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l278 = s_i32_0;
                                    ops::i32_store(vm, 0, l278, 0u32, l273)?;
                                    ops::i32_store8(vm, 0, l278, 4u32, l274)?;
                                    ops::i32_store(vm, 0, l278, 8u32, l277)?;
                                    l279 = l278;
                                    return Ok(l279);
                                } else {
                                }
                            }
                            l280 = l4;
                            l281 = l219;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l280, l281, host)?;
                            l270 = s_i32_0;
                            l282 = l5;
                            l283 = l15;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l282, l283, host)?;
                            l284 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l284, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l284, 4u32)?;
                            l285 = s_i32_0;
                            l286 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l285, l286, host)?;
                            'blk_44: {
                                if s_i32_0 != 0 {
                                    l287 = l5;
                                    l288 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l284, 8u32)?;
                                    l289 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l290 = s_i32_0;
                                    ops::i32_store(vm, 0, l290, 0u32, l287)?;
                                    ops::i32_store8(vm, 0, l290, 4u32, l288)?;
                                    ops::i32_store(vm, 0, l290, 8u32, l289)?;
                                    l291 = l290;
                                    return Ok(l291);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l284, 4u32)?;
                            l292 = s_i32_0;
                            l293 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l292, l293, host)?;
                            'blk_45: {
                                if s_i32_0 != 0 {
                                    l294 = l5;
                                    l295 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 61i32, host)?;
                                    l296 = s_i32_0;
                                    ops::i32_store(vm, 0, l296, 0u32, ops::i32_add(l296, 16i32))?;
                                    ops::i32_store(vm, 0, l296, 4u32, 45i32)?;
                                    ops::i32_store(vm, 0, l296, 8u32, 45i32)?;
                                    ops::i32_store(vm, 0, l296, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l296, 16u32, 7954799949753971271i64)?;
                                    ops::i64_store(vm, 0, l296, 24u32, 8314040875788560756i64)?;
                                    ops::i64_store(vm, 0, l296, 32u32, 7598807740088020512i64)?;
                                    ops::i64_store(vm, 0, l296, 40u32, 2327608122520135030i64)?;
                                    ops::i64_store(vm, 0, l296, 48u32, 8317990652099126628i64)?;
                                    ops::i32_store8(vm, 0, l296, 56u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l296, 57u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l296, 58u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l296, 59u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l296, 60u32, 110i32)?;
                                    l297 = l296;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l297, host)?;
                                    l298 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l299 = s_i32_0;
                                    ops::i32_store(vm, 0, l299, 0u32, l294)?;
                                    ops::i32_store8(vm, 0, l299, 4u32, l295)?;
                                    ops::i32_store(vm, 0, l299, 8u32, l298)?;
                                    l300 = l299;
                                    return Ok(l300);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l284, 8u32)?;
                            l265 = s_i32_0;
                        } else {
                            l301 = l5;
                            l302 = l249;
                            l303 = l219;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 20i32, host)?;
                            l304 = s_i32_0;
                            ops::i32_store(vm, 0, l304, 0u32, ops::i32_add(l304, 16i32))?;
                            ops::i32_store(vm, 0, l304, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l304, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l304, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l304, 16u32, l303)?;
                            l305 = l304;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 29usize, l301, l302, l305, host)?;
                            l306 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l306, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l306, 4u32)?;
                            l307 = s_i32_0;
                            l308 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l307, l308, host)?;
                            'blk_46: {
                                if s_i32_0 != 0 {
                                    l309 = l5;
                                    l310 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l306, 8u32)?;
                                    l311 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l312 = s_i32_0;
                                    ops::i32_store(vm, 0, l312, 0u32, l309)?;
                                    ops::i32_store8(vm, 0, l312, 4u32, l310)?;
                                    ops::i32_store(vm, 0, l312, 8u32, l311)?;
                                    l313 = l312;
                                    return Ok(l313);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l306, 8u32)?;
                            l265 = s_i32_0;
                        }
                    }
                    l314 = l265;
                    l315 = l6;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l314, l315, host)?;
                    l316 = s_i32_0;
                    l317 = l5;
                    l318 = l316;
                    l319 = l6;
                    vm.deduct_1(host)?;
                    l320 = l267;
                    l321 = l270;
                    vm.enter_call()?;
                    let __call_res = Self::f_82a7970240a6(vm, dispatch, g_map, c_map, l317, l318, l319, l320, l321, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l322 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l322, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l322, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            l323 = l322;
                            return Ok(l323);
                        } else {
                        }
                    }
                    l324 = l7;
                    s_i32_0 = ops::i32_load(vm, 0, l322, 8u32)?;
                    l325 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l324, l325, host)?;
                    l326 = l9;
                    l327 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l326, l327, host)?;
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l328 = l219;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l329 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, l328, l329, host)?;
            'blk_48: {
                if s_i32_0 != 0 {
                    l330 = l219;
                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                    l331 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l330, l331, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_49: {
                if s_i32_0 != 0 {
                    l332 = l4;
                    l333 = l219;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l332, l333, host)?;
                    'blk_50: {
                        if s_i32_0 != 0 {
                            l334 = l5;
                            l335 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 52i32, host)?;
                            l336 = s_i32_0;
                            ops::i32_store(vm, 0, l336, 0u32, ops::i32_add(l336, 16i32))?;
                            ops::i32_store(vm, 0, l336, 4u32, 36i32)?;
                            ops::i32_store(vm, 0, l336, 8u32, 36i32)?;
                            ops::i32_store(vm, 0, l336, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l336, 16u32, 8675375877181372739i64)?;
                            ops::i64_store(vm, 0, l336, 24u32, 2334956330750468464i64)?;
                            ops::i64_store(vm, 0, l336, 32u32, 4708267568373264999i64)?;
                            ops::i64_store(vm, 0, l336, 40u32, 8390891550143434067i64)?;
                            ops::i32_store8(vm, 0, l336, 48u32, 104i32)?;
                            ops::i32_store8(vm, 0, l336, 49u32, 97i32)?;
                            ops::i32_store8(vm, 0, l336, 50u32, 110i32)?;
                            ops::i32_store8(vm, 0, l336, 51u32, 100i32)?;
                            l337 = l336;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l337, host)?;
                            l338 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                            l339 = s_i32_0;
                            ops::i32_store(vm, 0, l339, 0u32, l334)?;
                            ops::i32_store8(vm, 0, l339, 4u32, l335)?;
                            ops::i32_store(vm, 0, l339, 8u32, l338)?;
                            l340 = l339;
                            return Ok(l340);
                        } else {
                        }
                    }
                    l341 = l5;
                    l342 = l15;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l341, l342, host)?;
                    l343 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l343, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l343, 4u32)?;
                    l344 = s_i32_0;
                    l345 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l344, l345, host)?;
                    'blk_51: {
                        if s_i32_0 != 0 {
                            l346 = l5;
                            l347 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l343, 8u32)?;
                            l348 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                            l349 = s_i32_0;
                            ops::i32_store(vm, 0, l349, 0u32, l346)?;
                            ops::i32_store8(vm, 0, l349, 4u32, l347)?;
                            ops::i32_store(vm, 0, l349, 8u32, l348)?;
                            l350 = l349;
                            return Ok(l350);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l343, 4u32)?;
                    l351 = s_i32_0;
                    l352 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l351, l352, host)?;
                    'blk_52: {
                        if s_i32_0 != 0 {
                            l353 = l4;
                            l354 = l219;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l353, l354, host)?;
                            l355 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l343, 8u32)?;
                            l356 = s_i32_0;
                            l357 = l6;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l356, l357, host)?;
                            l358 = s_i32_0;
                            l359 = l5;
                            l360 = l358;
                            l361 = l6;
                            l362 = l3;
                            l363 = l355;
                            vm.enter_call()?;
                            let __call_res = Self::f_82a7970240a6(vm, dispatch, g_map, c_map, l359, l360, l361, l362, l363, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l364 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l364, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l364, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                            'blk_53: {
                                if s_i32_0 != 0 {
                                    l365 = l364;
                                    return Ok(l365);
                                } else {
                                }
                            }
                            l366 = l7;
                            s_i32_0 = ops::i32_load(vm, 0, l364, 8u32)?;
                            l367 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l366, l367, host)?;
                            l368 = l9;
                            l369 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l368, l369, host)?;
                            l9 = s_i64_0;
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            l370 = l7;
            l371 = l15;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l370, l371, host)?;
            l372 = l9;
            l373 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l372, l373, host)?;
            vm.deduct_1(host)?;
            l9 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l374 = l5;
    l375 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 32usize, l7, host)?;
    l376 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
    l377 = s_i32_0;
    ops::i32_store(vm, 0, l377, 0u32, l374)?;
    ops::i32_store8(vm, 0, l377, 4u32, l375)?;
    ops::i32_store(vm, 0, l377, 8u32, l376)?;
    l378 = l377;
    return Ok(l378);
    }

    #[inline(never)]
    pub fn f_11b966fab84f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l4 = s_i64_0;
    l6 = l1;
    l7 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l6, l7, host)?;
    l5 = s_i64_0;
    l8 = 1i64;
    l9 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l10 = s_i32_0;
    l11 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l11, host)?;
    l12 = s_i32_0;
    l13 = l10;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l14, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l15 = l12;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l16, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    l17 = l5;
                    l18 = l4;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l19 = l8;
                            l20 = 0i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l19, l20, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_3;
                    }
                    l21 = l0;
                    l22 = l5;
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l21, l22, l23, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l24, host)?;
                    l25 = s_i32_0;
                    l26 = l25;
                    l27 = 255i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l26, l27, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l28 = l5;
                            l29 = 2i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l28, l29, host)?;
                            l5 = s_i64_0;
                            l30 = l5;
                            l31 = l4;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l30, l31, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    l5 = l4;
                                } else {
                                }
                            }
                            continue 'blk_4;
                        } else {
                        }
                    }
                    l32 = l25;
                    l33 = l10;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l32, l33, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l34 = l8;
                            l35 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l34, l35, host)?;
                            l8 = s_i64_0;
                        } else {
                            l36 = l25;
                            l37 = l12;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l36, l37, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l38 = l8;
                                    l39 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l38, l39, host)?;
                                    l8 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                    l40 = l5;
                    l41 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l40, l41, host)?;
                    l5 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l42 = l5;
            return Ok(l42);
        } else {
        }
    }
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            l43 = l5;
            l44 = l4;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l43, l44, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l45 = l8;
                    l46 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l45, l46, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_10;
            }
            l47 = l0;
            l48 = l5;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l47, l48, l49, host)?;
            l50 = s_i32_0;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l51, host)?;
            l52 = s_i32_0;
            l53 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l52, l53, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l54 = l5;
                    l55 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l54, l55, host)?;
                    l5 = s_i64_0;
                    l56 = l5;
                    l57 = l4;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l56, l57, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l5 = l4;
                        } else {
                        }
                    }
                    continue 'blk_11;
                } else {
                }
            }
            l58 = l50;
            l59 = l2;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l58, l59, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l60 = l8;
                    l61 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l60, l61, host)?;
                    l8 = s_i64_0;
                } else {
                    l62 = l50;
                    l63 = l3;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l62, l63, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l64 = l8;
                            l65 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l64, l65, host)?;
                            l8 = s_i64_0;
                        } else {
                        }
                    }
                }
            }
            l66 = l5;
            l67 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l66, l67, host)?;
            l5 = s_i64_0;
            continue 'blk_11;
            break 'blk_11;
        }
    }
    l68 = l5;
    return Ok(l68);
    }

    #[inline(never)]
    pub fn f_bbae6e37d929(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    l4 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l5 = l3;
            l6 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l7 = l4;
                    l8 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l9 = l0;
            l10 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l9, l10, l11, host)?;
            l12 = s_i32_0;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l13, host)?;
            l14 = s_i32_0;
            l15 = l14;
            l16 = 2576i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l15, l16, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l17 = l14;
                    l18 = 2577i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l17, l18, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l19 = l14;
                            l20 = 2674i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l19, l20, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l21 = l14;
                                    l22 = 2675i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l22, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l23 = l14;
                                            l24 = 2677i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l23, l24, host)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l25 = l14;
                                                    l26 = 2678i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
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
            'blk_9: {
                if s_i32_0 != 0 {
                    l27 = l3;
                    l28 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l27, l28, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l29 = l14;
            l30 = 262i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, l30, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l31 = l0;
                    l32 = l3;
                    l33 = 1114374i64;
                    l34 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    l37 = 1114375i64;
                    l38 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i64_store(vm, 0, l39, 0u32, l37)?;
                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                    l40 = l39;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l31, l32, l36, l40, host)?;
                    l3 = s_i64_0;
                    l41 = l4;
                    l42 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l41, l42, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l43 = l14;
            l44 = 2672i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l43, l44, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l45 = l0;
                    l46 = l3;
                    l47 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l46, l47, host)?;
                    l48 = s_i64_0;
                    l49 = 1114422i64;
                    l50 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    l53 = 1114423i64;
                    l54 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    l56 = l55;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l45, l48, l52, l56, host)?;
                    l3 = s_i64_0;
                    l57 = l4;
                    l58 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l57, l58, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l59 = l14;
            l60 = 2673i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l59, l60, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l61 = l14;
                    l62 = 2679i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l61, l62, host)?;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    l63 = l3;
                    l64 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l63, l64, host)?;
                    l3 = s_i64_0;
                    l65 = l3;
                    l66 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l65, l66, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l67 = l0;
                            l68 = l3;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l67, l68, l69, host)?;
                            l70 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l70, host)?;
                            l71 = s_i32_0;
                            vm.deduct_1(host)?;
                            l72 = 270i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l71, l72, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    l73 = l0;
                                    l74 = l3;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l73, l74, host)?;
                                    l75 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l75, 8u32)?;
                                    l3 = s_i64_0;
                                } else {
                                    l76 = l0;
                                    l77 = l3;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l76, l77, host)?;
                                    l78 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
                                            l79 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l79, 8u32)?;
                                            l3 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                    l80 = l4;
                    l81 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l80, l81, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l82 = l3;
            l83 = 1i64;
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l82, l83, host)?;
            l3 = s_i64_0;
            l84 = l4;
            l85 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l84, l85, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l86 = l3;
    return Ok(l86);
    }

    #[inline(never)]
    pub fn f_77d6dc581cfb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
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
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l3 = s_i32_0;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l5 = l4;
            l6 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l7 = l0;
            l8 = l4;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l7, l8, l9, host)?;
            l10 = s_i32_0;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
            l12 = s_i32_0;
            l13 = l12;
            l14 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, l14, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l15 = l4;
                    l16 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l15, l16, host)?;
                    l4 = s_i64_0;
                    l17 = l4;
                    l18 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l17, l18, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l19 = l12;
            l20 = 246i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l20, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l21 = l12;
                    l22 = 247i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l21, l22, host)?;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l23 = l12;
                    l24 = 249i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l23, l24, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l25 = l12;
                            l26 = 250i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l25, l26, host)?;
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l27 = l0;
                    l28 = l4;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l27, l28, host)?;
                    l4 = s_i64_0;
                    l29 = l4;
                    l30 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l29, l30, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l31 = l12;
            l32 = 203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l31, l32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l33 = l4;
                    l34 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l33, l34, host)?;
                    l4 = s_i64_0;
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            l35 = l4;
                            l36 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l35, l36, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_11;
                            }
                            l37 = l0;
                            l38 = l4;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l39 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l37, l38, l39, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l40, host)?;
                            l41 = s_i32_0;
                            l42 = l4;
                            l43 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l42, l43, host)?;
                            l4 = s_i64_0;
                            l44 = l41;
                            l45 = 204i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l44, l45, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    break 'blk_11;
                                } else {
                                }
                            }
                            continue 'blk_12;
                            break 'blk_12;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l46 = l12;
            l47 = 270i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l46, l47, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l48 = l0;
                    l49 = l4;
                    l50 = 1114382i64;
                    l51 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    l54 = 1114383i64;
                    l55 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 10usize, l48, l49, l53, l57, host)?;
                    l4 = s_i64_0;
                    l58 = l4;
                    l59 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l58, l59, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l60 = l12;
            l61 = 260i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l60, l61, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l62 = l0;
                    l63 = l4;
                    l64 = 1114372i64;
                    l65 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i64_store(vm, 0, l66, 0u32, l64)?;
                    ops::i64_store(vm, 0, l66, 8u32, l65)?;
                    l67 = l66;
                    l68 = 1114373i64;
                    l69 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 10usize, l62, l63, l67, l71, host)?;
                    l4 = s_i64_0;
                    l72 = l4;
                    l73 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l72, l73, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l74 = l12;
            l75 = 2673i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l74, l75, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l76 = l12;
                    l77 = 2679i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l76, l77, host)?;
                }
            }
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    vm.deduct_1(host)?;
                    l78 = l12;
                    l79 = 2211i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l78, l79, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l80 = l12;
                            l81 = 2219i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l80, l81, host)?;
                        }
                    }
                }
            }
            vm.deduct_1(host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    l82 = l12;
                    l83 = 2227i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l82, l83, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l84 = l12;
                            l85 = 2233i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l84, l85, host)?;
                        }
                    }
                    'blk_23: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l86 = l12;
                            l87 = 2197i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l86, l87, host)?;
                        }
                    }
                } else {
                    l88 = l4;
                    l89 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l88, l89, host)?;
                    l4 = s_i64_0;
                    l90 = l4;
                    l91 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l90, l91, host)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l92 = l0;
                            l93 = l4;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l94 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l92, l93, l94, host)?;
                            l95 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l95, host)?;
                            l96 = s_i32_0;
                            l97 = 270i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l96, l97, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_25: {
                        if s_i32_0 != 0 {
                            l98 = l0;
                            l99 = l4;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l98, l99, host)?;
                            l100 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 0u32)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                                    l101 = s_i32_0;
                                    l102 = l3;
                                    s_i32_0 = ops::i32_load(vm, 0, l101, 0u32)?;
                                    l103 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l102, l103, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l101, 8u32)?;
                                    l4 = s_i64_0;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_2;
                }
            }
            l104 = l12;
            l105 = 2202i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l104, l105, host)?;
            'blk_27: {
                if s_i32_0 != 0 {
                    l106 = l4;
                    l107 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l106, l107, host)?;
                    l4 = s_i64_0;
                    l108 = l4;
                    l109 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l108, l109, host)?;
                    'blk_28: {
                        if s_i32_0 != 0 {
                            l110 = l0;
                            l111 = l4;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l112 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l110, l111, l112, host)?;
                            l113 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l113, host)?;
                            l114 = s_i32_0;
                            l115 = 316i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l114, l115, host)?;
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    l116 = l4;
                                    l117 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l116, l117, host)?;
                                    l4 = s_i64_0;
                                } else {
                                    l118 = l4;
                                    l119 = l0;
                                    l120 = l118;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 14usize, l119, l120, host)?;
                                    l121 = s_i64_0;
                                    l122 = l0;
                                    l123 = l118;
                                    l124 = l121;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_77d6dc581cfb(vm, dispatch, g_map, c_map, l122, l123, l124, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l125 = s_i32_0;
                                    l126 = l3;
                                    l127 = l125;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l126, l127, host)?;
                                    l4 = l121;
                                }
                            }
                            l128 = l4;
                            l129 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l128, l129, host)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    l130 = l0;
                                    l131 = l4;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l132 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l130, l131, l132, host)?;
                                    l133 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l133, host)?;
                                    l134 = s_i32_0;
                                    l135 = 270i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l134, l135, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    l136 = l0;
                                    l137 = l4;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l136, l137, host)?;
                                    l138 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
                                    'blk_32: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l138, 4u32)?;
                                            l139 = s_i32_0;
                                            l140 = l3;
                                            s_i32_0 = ops::i32_load(vm, 0, l139, 0u32)?;
                                            l141 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l140, l141, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l139, 8u32)?;
                                            l4 = s_i64_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l142 = l4;
            l143 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l142, l143, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l3, host)?;
    l144 = s_i32_0;
    return Ok(l144);
    }

    #[inline(never)]
    pub fn f_efece056ac16(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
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
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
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
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l6, l7, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = s_i32_0;
            l11 = l10;
            l12 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l13 = l3;
                    l14 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l13, l14, host)?;
                    l3 = s_i64_0;
                    l15 = l3;
                    l16 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l15, l16, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l3 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l17 = l10;
            l18 = 2577i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l17, l18, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l19 = 1i32;
                    return Ok(l19);
                } else {
                }
            }
            l20 = l10;
            l21 = 246i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l20, l21, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l22 = l10;
                    l23 = 247i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l23, host)?;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l24 = l10;
                    l25 = 249i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l24, l25, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l26 = l10;
                            l27 = 250i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l26, l27, host)?;
                        }
                    }
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    l28 = l0;
                    l29 = l3;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l28, l29, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l30 = l10;
            l31 = 270i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l30, l31, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l32 = l0;
                    l33 = l3;
                    l34 = 1114382i64;
                    l35 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    l38 = 1114383i64;
                    l39 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    l41 = l40;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l32, l33, l37, l41, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l42 = l10;
            l43 = 260i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l42, l43, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l44 = l0;
                    l45 = l3;
                    l46 = 1114372i64;
                    l47 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    l50 = 1114373i64;
                    l51 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l44, l45, l49, l53, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l54 = l10;
            l55 = 203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l54, l55, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l56 = l3;
                    l57 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l56, l57, host)?;
                    l3 = s_i64_0;
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            l58 = l3;
                            l59 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l58, l59, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_13;
                            }
                            l60 = l0;
                            l61 = l3;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l62 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l60, l61, l62, host)?;
                            l63 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l63, host)?;
                            l64 = s_i32_0;
                            l65 = l3;
                            l66 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l65, l66, host)?;
                            l3 = s_i64_0;
                            l67 = l64;
                            l68 = 204i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l67, l68, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    break 'blk_13;
                                } else {
                                }
                            }
                            continue 'blk_14;
                            break 'blk_14;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l69 = l3;
            l70 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l69, l70, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l71 = 0i32;
    return Ok(l71);
    }

    #[inline(never)]
    pub fn f_203089cbfcbf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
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
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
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
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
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
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    l5 = 0i32;
    l6 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l7 = l6;
            l8 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l7, l8, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l9 = l0;
            l10 = l6;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l9, l10, l11, host)?;
            l12 = s_i32_0;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
            l14 = s_i32_0;
            l15 = l14;
            l16 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l16, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l17 = l6;
                    l18 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l17, l18, host)?;
                    l6 = s_i64_0;
                    l19 = l6;
                    l20 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l19, l20, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l6 = l2;
                        } else {
                        }
                    }
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            l21 = l14;
            l22 = 246i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l21, l22, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l23 = l14;
                    l24 = 247i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l23, l24, host)?;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l25 = l14;
                    l26 = 249i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l25, l26, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l27 = l14;
                            l28 = 250i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l27, l28, host)?;
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l29 = l0;
                    l30 = l6;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l29, l30, host)?;
                    l6 = s_i64_0;
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            l31 = l14;
            l32 = 203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l31, l32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l33 = l6;
                    l34 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l33, l34, host)?;
                    l6 = s_i64_0;
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            l35 = l6;
                            l36 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l35, l36, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_10;
                            }
                            l37 = l0;
                            l38 = l6;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l39 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l37, l38, l39, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l40, host)?;
                            l41 = s_i32_0;
                            l42 = l6;
                            l43 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l42, l43, host)?;
                            l6 = s_i64_0;
                            l44 = l41;
                            l45 = 204i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l44, l45, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    break 'blk_10;
                                } else {
                                }
                            }
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            l46 = l14;
            l47 = 270i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l46, l47, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l48 = l0;
                    l49 = l6;
                    l50 = 1114382i64;
                    l51 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    l54 = 1114383i64;
                    l55 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 10usize, l48, l49, l53, l57, host)?;
                    l6 = s_i64_0;
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            l58 = l14;
            l59 = 260i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l58, l59, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l4 = 1i32;
                    l60 = l0;
                    l61 = l6;
                    l62 = 1114372i64;
                    l63 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                    l65 = l64;
                    l66 = 1114373i64;
                    l67 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 10usize, l60, l61, l65, l69, host)?;
                    l6 = s_i64_0;
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            l70 = l14;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l71 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l70, l71, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l72 = l14;
                    l73 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l72, l73, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l4 = 1i32;
                        } else {
                        }
                    }
                    l74 = l14;
                    l75 = 2199i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l74, l75, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l76 = l14;
                            l77 = 2200i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l76, l77, host)?;
                        }
                    }
                    'blk_18: {
                        if s_i32_0 != 0 {
                            vm.deduct_1(host)?;
                            l78 = l6;
                            l79 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l78, l79, host)?;
                            l80 = s_i64_0;
                            l81 = l80;
                            l82 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l81, l82, host)?;
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    l83 = l0;
                                    l84 = l80;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l85 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l83, l84, l85, host)?;
                                    l86 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l86, host)?;
                                    l87 = s_i32_0;
                                    l88 = 316i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l87, l88, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    l89 = l0;
                                    l90 = l80;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l89, l90, host)?;
                                    l91 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
                                    'blk_21: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                                            l92 = s_i32_0;
                                            l93 = l3;
                                            s_i32_0 = ops::i32_load(vm, 0, l92, 0u32)?;
                                            l94 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l93, l94, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                            vm.deduct_1(host)?;
                            l95 = l14;
                            l96 = 2203i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l95, l96, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l97 = l14;
                                    l98 = 2217i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l97, l98, host)?;
                                    'blk_23: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l99 = l14;
                                            l100 = 2224i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l99, l100, host)?;
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l101 = l14;
                                                    l102 = 2230i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l101, l102, host)?;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    l103 = l6;
                                    l104 = 2i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l103, l104, host)?;
                                    l105 = s_i64_0;
                                    l106 = l105;
                                    l107 = l2;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l106, l107, host)?;
                                    'blk_26: {
                                        if s_i32_0 != 0 {
                                            l108 = l0;
                                            l109 = l105;
                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                            l110 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l108, l109, l110, host)?;
                                            l111 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l111, host)?;
                                            l112 = s_i32_0;
                                            l113 = 316i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l112, l113, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_27: {
                                        if s_i32_0 != 0 {
                                            l114 = l0;
                                            l115 = l105;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l114, l115, host)?;
                                            l116 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l116, 0u32)?;
                                            'blk_28: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
                                                    l117 = s_i32_0;
                                                    l118 = l3;
                                                    s_i32_0 = ops::i32_load(vm, 0, l117, 0u32)?;
                                                    l119 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l118, l119, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                    l120 = l14;
                                    l121 = 2223i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l120, l121, host)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            l122 = l6;
                                            l123 = 3i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l122, l123, host)?;
                                            l124 = s_i64_0;
                                            l125 = l124;
                                            l126 = l2;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l125, l126, host)?;
                                            'blk_30: {
                                                if s_i32_0 != 0 {
                                                    l127 = l0;
                                                    l128 = l124;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l129 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l127, l128, l129, host)?;
                                                    l130 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l130, host)?;
                                                    l131 = s_i32_0;
                                                    l132 = 316i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l131, l132, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_31: {
                                                if s_i32_0 != 0 {
                                                    l133 = l0;
                                                    l134 = l124;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l133, l134, host)?;
                                                    l135 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l135, 0u32)?;
                                                    'blk_32: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
                                                            l136 = s_i32_0;
                                                            l137 = l3;
                                                            s_i32_0 = ops::i32_load(vm, 0, l136, 0u32)?;
                                                            l138 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l137, l138, host)?;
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
                            }
                        }
                    }
                    l139 = l14;
                    l140 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l139, l140, host)?;
                    l5 = s_i32_0;
                    l141 = l6;
                    l142 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l141, l142, host)?;
                    l6 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l143 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l143, host)?;
            l144 = s_i32_0;
            l145 = l144;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l146 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l145, l146, host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    l147 = l144;
                    l148 = l5;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l147, l148, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    l4 = 1i32;
                } else {
                }
            }
            l5 = 0i32;
            l149 = l6;
            vm.deduct_1(host)?;
            l150 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l149, l150, host)?;
            l6 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l3, host)?;
    l151 = s_i32_0;
    l152 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
    l153 = s_i32_0;
    ops::i32_store(vm, 0, l153, 0u32, l151)?;
    ops::i32_store8(vm, 0, l153, 4u32, l152)?;
    l154 = l153;
    return Ok(l154);
    }

    #[inline(never)]
    pub fn f_0ed108367617(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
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
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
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
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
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
    let mut l192: i64 = 0i64;
    let mut l193: i64 = 0i64;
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
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
    let mut l226: i64 = 0i64;
    let mut l227: i64 = 0i64;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i64 = 0i64;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i64 = 0i64;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i64 = 0i64;
    let mut l246: i64 = 0i64;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i64 = 0i64;
    let mut l251: i64 = 0i64;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i64 = 0i64;
    let mut l256: i64 = 0i64;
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
    let mut l272: i64 = 0i64;
    let mut l273: i64 = 0i64;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i64 = 0i64;
    let mut l280: i64 = 0i64;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i64 = 0i64;
    let mut l285: i64 = 0i64;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i64 = 0i64;
    let mut l292: i64 = 0i64;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i64 = 0i64;
    let mut l297: i64 = 0i64;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l3 = s_i32_0;
    l4 = l3;
    l5 = 1116692i64;
    l6 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l8, host)?;
    l9 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    l11 = s_i32_0;
    l12 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l12, l11) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 4i32)), 0u32)?;
            l13 = s_i32_0;
            'blk_3: {
                l14 = l13;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
                l15 = s_i32_0;
                l16 = l15;
                s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                l17 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l17, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l18 = l15;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l18, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l19 = 0i32;
                        l20 = 0i32;
                        l21 = 0i32;
                        l22 = 0i64;
                        'blk_6: {
                            'blk_7: loop {
                                vm.deduct_1(host)?;
                                l23 = l22;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l3, host)?;
                                l24 = s_i64_0;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l23, l24, host)?;
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_6;
                                }
                                l25 = l22;
                                l26 = l25;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l3, host)?;
                                l27 = s_i64_0;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l26, l27, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l28 = 1i32;
                                        l29 = l3;
                                        l30 = l25;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l29, l30, host)?;
                                        l31 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l32 = s_i32_0;
                                        ops::i32_store8(vm, 0, l32, 0u32, l28)?;
                                        ops::i32_store(vm, 0, l32, 4u32, l31)?;
                                        s_i32_0 = l32;
                                    } else {
                                        l33 = 0i32;
                                        l34 = 0i64;
                                        l35 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l36 = s_i32_0;
                                        ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                        ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                        l37 = l36;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l38 = s_i32_0;
                                        ops::i32_store8(vm, 0, l38, 0u32, l33)?;
                                        ops::i32_store(vm, 0, l38, 4u32, l37)?;
                                        s_i32_0 = l38;
                                    }
                                }
                                l39 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                                'blk_9: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                                        l40 = s_i32_0;
                                        s_i32_0 = l40;
                                    } else {
                                        break 'blk_6;
                                    }
                                }
                                l41 = s_i32_0;
                                l42 = l41;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l42, host)?;
                                l43 = s_i32_0;
                                l44 = l43;
                                l45 = l15;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l44, l45, host)?;
                                'blk_10: {
                                    if s_i32_0 != 0 {
                                        l19 = 1i32;
                                    } else {
                                    }
                                }
                                l46 = l43;
                                l47 = 2535i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l46, l47, host)?;
                                'blk_11: {
                                    if s_i32_0 != 0 {
                                        l20 = 1i32;
                                    } else {
                                    }
                                }
                                l48 = l43;
                                l49 = 2536i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l48, l49, host)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                        l21 = 1i32;
                                    } else {
                                    }
                                }
                                l50 = l22;
                                l51 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l50, l51, host)?;
                                l22 = s_i64_0;
                                continue 'blk_7;
                                break 'blk_7;
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l19, host)?;
                        'blk_13: {
                            if s_i32_0 != 0 {
                                l52 = l3;
                                l53 = l13;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l52, l53, host)?;
                            } else {
                            }
                        }
                        l54 = l15;
                        l55 = 2535i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l54, l55, host)?;
                        'blk_14: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                l56 = l15;
                                l57 = 2536i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l56, l57, host)?;
                            }
                        }
                        'blk_15: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l20, host)?;
                                'blk_16: {
                                    if s_i32_0 != 0 {
                                        l58 = l15;
                                        l59 = 2535i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l58, l59, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_17: {
                                    if s_i32_0 != 0 {
                                        l60 = l3;
                                        l61 = 1116647i64;
                                        l62 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l63 = s_i32_0;
                                        ops::i64_store(vm, 0, l63, 0u32, l61)?;
                                        ops::i64_store(vm, 0, l63, 8u32, l62)?;
                                        l64 = l63;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l60, l64, host)?;
                                    } else {
                                    }
                                }
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l21, host)?;
                                'blk_18: {
                                    if s_i32_0 != 0 {
                                        l65 = l15;
                                        l66 = 2536i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l65, l66, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_19: {
                                    if s_i32_0 != 0 {
                                        l67 = l3;
                                        l68 = 1116648i64;
                                        l69 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l70 = s_i32_0;
                                        ops::i64_store(vm, 0, l70, 0u32, l68)?;
                                        ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                        l71 = l70;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l67, l71, host)?;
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
            l12 = ops::i32_add(l12, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l3, host)?;
    l72 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l1, host)?;
    l74 = s_i64_0;
    l75 = 512i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l74, l75, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
    l73 = s_i32_0;
    l76 = l73;
    l77 = 1114671i64;
    l78 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l79 = s_i32_0;
    ops::i64_store(vm, 0, l79, 0u32, l77)?;
    ops::i64_store(vm, 0, l79, 8u32, l78)?;
    l80 = l79;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l76, l80, host)?;
    l81 = l73;
    l82 = 1114387i64;
    l83 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l84 = s_i32_0;
    ops::i64_store(vm, 0, l84, 0u32, l82)?;
    ops::i64_store(vm, 0, l84, 8u32, l83)?;
    l85 = l84;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l81, l85, host)?;
    l86 = l73;
    l87 = 1114387i64;
    l88 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l89 = s_i32_0;
    ops::i64_store(vm, 0, l89, 0u32, l87)?;
    ops::i64_store(vm, 0, l89, 8u32, l88)?;
    l90 = l89;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l86, l90, host)?;
    l91 = 1114723i64;
    l92 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l93 = s_i32_0;
    ops::i64_store(vm, 0, l93, 0u32, l91)?;
    ops::i64_store(vm, 0, l93, 8u32, l92)?;
    l94 = l93;
    l95 = 1114683i64;
    l96 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l97 = s_i32_0;
    ops::i64_store(vm, 0, l97, 0u32, l95)?;
    ops::i64_store(vm, 0, l97, 8u32, l96)?;
    l98 = l97;
    l99 = 1114726i64;
    l100 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l101 = s_i32_0;
    ops::i64_store(vm, 0, l101, 0u32, l99)?;
    ops::i64_store(vm, 0, l101, 8u32, l100)?;
    l102 = l101;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l103 = s_i32_0;
    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
    ops::i32_store(vm, 0, l103, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l103, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l103, 16u32, l94)?;
    ops::i32_store(vm, 0, l103, 20u32, l98)?;
    ops::i32_store(vm, 0, l103, 24u32, l102)?;
    l104 = l103;
    l105 = l72;
    s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
    l106 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l105, 4u32)?;
    l107 = s_i32_0;
    l108 = 0i32;
    'blk_20: {
        'blk_21: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l108, l107) != 0 {
                break 'blk_20;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l106, ops::i32_mul(l108, 4i32)), 0u32)?;
            l109 = s_i32_0;
            'blk_22: {
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
                l110 = s_i32_0;
                l111 = l104;
                s_i32_0 = ops::i32_load(vm, 0, l111, 0u32)?;
                l112 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                l113 = s_i32_0;
                l114 = 0i32;
                'blk_23: {
                    'blk_24: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l114, l113) != 0 {
                            break 'blk_23;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l112, ops::i32_mul(l114, 4i32)), 0u32)?;
                        l115 = s_i32_0;
                        'blk_25: {
                            l116 = l2;
                            l117 = l109;
                            l118 = l115;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l116, l117, l118, host)?;
                            l119 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l119, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l119, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l120 = l2;
                                    l121 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l119, 12u32)?;
                                    l122 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l123 = s_i32_0;
                                    ops::i32_store(vm, 0, l123, 0u32, l120)?;
                                    ops::i32_store8(vm, 0, l123, 4u32, l121)?;
                                    ops::i32_store(vm, 0, l123, 8u32, l122)?;
                                    l124 = l123;
                                    return Ok(l124);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
                            l125 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                            l126 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l125, 4u32)?;
                            l127 = s_i32_0;
                            l128 = 0i32;
                            'blk_27: {
                                'blk_28: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l128, l127) != 0 {
                                        break 'blk_27;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l126, ops::i32_mul(l128, 4i32)), 0u32)?;
                                    l129 = s_i32_0;
                                    'blk_29: {
                                        s_i32_0 = ops::i32_load(vm, 0, l129, 4u32)?;
                                        l130 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l130, host)?;
                                        l131 = s_i32_0;
                                        l132 = l131;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l132, host)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                        'blk_30: {
                                            if s_i32_0 != 0 {
                                                break 'blk_29;
                                            } else {
                                            }
                                        }
                                        l133 = l2;
                                        l134 = 1i32;
                                        l135 = 1114758i64;
                                        l136 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l137 = s_i32_0;
                                        ops::i64_store(vm, 0, l137, 0u32, l135)?;
                                        ops::i64_store(vm, 0, l137, 8u32, l136)?;
                                        l138 = l137;
                                        l139 = 1i32;
                                        s_i32_0 = ops::i32_load(vm, 0, l129, 0u32)?;
                                        l140 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l140, host)?;
                                        l141 = s_i32_0;
                                        l142 = 0i32;
                                        l143 = 1114112i64;
                                        l144 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l145 = s_i32_0;
                                        ops::i64_store(vm, 0, l145, 0u32, l143)?;
                                        ops::i64_store(vm, 0, l145, 8u32, l144)?;
                                        l146 = l145;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l133, l134, l138, l139, l141, l142, l146, host)?;
                                        l147 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l147, 0u32)?;
                                        l2 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l147, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                        'blk_31: {
                                            if s_i32_0 != 0 {
                                                l148 = l2;
                                                l149 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l147, 12u32)?;
                                                l150 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l151 = s_i32_0;
                                                ops::i32_store(vm, 0, l151, 0u32, l148)?;
                                                ops::i32_store8(vm, 0, l151, 4u32, l149)?;
                                                ops::i32_store(vm, 0, l151, 8u32, l150)?;
                                                l152 = l151;
                                                return Ok(l152);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l147, 8u32)?;
                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, s_i32_0, host)?;
                                        l153 = s_i64_0;
                                        l154 = 0i64;
                                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 20usize, l153, l154, host)?;
                                        'blk_32: {
                                            if s_i32_0 != 0 {
                                                break 'blk_29;
                                            } else {
                                            }
                                        }
                                        l155 = l2;
                                        l156 = l131;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l155, l156, host)?;
                                        l157 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l157, 0u32)?;
                                        l2 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l157, 4u32)?;
                                        l158 = s_i32_0;
                                        l159 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l158, l159, host)?;
                                        'blk_33: {
                                            if s_i32_0 != 0 {
                                                l160 = l2;
                                                l161 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l157, 8u32)?;
                                                l162 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l163 = s_i32_0;
                                                ops::i32_store(vm, 0, l163, 0u32, l160)?;
                                                ops::i32_store8(vm, 0, l163, 4u32, l161)?;
                                                ops::i32_store(vm, 0, l163, 8u32, l162)?;
                                                l164 = l163;
                                                return Ok(l164);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l157, 4u32)?;
                                        l165 = s_i32_0;
                                        l166 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l165, l166, host)?;
                                        'blk_34: {
                                            if s_i32_0 != 0 {
                                                break 'blk_29;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l157, 8u32)?;
                                        l167 = s_i32_0;
                                        l168 = l167;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l168, host)?;
                                        'blk_35: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                l169 = l167;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l169, host)?;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                        'blk_36: {
                                            if s_i32_0 != 0 {
                                                break 'blk_29;
                                            } else {
                                            }
                                        }
                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l167, host)?;
                                        l171 = s_i64_0;
                                        l172 = 2i64;
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l171, l172, host)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
                                        l170 = s_i32_0;
                                        l173 = l167;
                                        l174 = 0i64;
                                        l175 = 1114112i64;
                                        l176 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l177 = s_i32_0;
                                        ops::i64_store(vm, 0, l177, 0u32, l175)?;
                                        ops::i64_store(vm, 0, l177, 8u32, l176)?;
                                        l178 = l177;
                                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 26usize, l173, l174, l178, host)?;
                                        l179 = s_i32_0;
                                        l180 = 1116039i64;
                                        l181 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l182 = s_i32_0;
                                        ops::i64_store(vm, 0, l182, 0u32, l180)?;
                                        ops::i64_store(vm, 0, l182, 8u32, l181)?;
                                        l183 = l182;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l179, l183, host)?;
                                        'blk_37: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l184 = l170;
                                                l185 = 1116039i64;
                                                l186 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l187 = s_i32_0;
                                                ops::i64_store(vm, 0, l187, 0u32, l185)?;
                                                ops::i64_store(vm, 0, l187, 8u32, l186)?;
                                                vm.deduct_1(host)?;
                                                l188 = l187;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l184, l188, host)?;
                                                l189 = l170;
                                                l190 = l167;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l189, l190, host)?;
                                                l191 = l170;
                                                l192 = 1116040i64;
                                                l193 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l194 = s_i32_0;
                                                ops::i64_store(vm, 0, l194, 0u32, l192)?;
                                                ops::i64_store(vm, 0, l194, 8u32, l193)?;
                                                l195 = l194;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l191, l195, host)?;
                                            } else {
                                                l196 = l170;
                                                l197 = l167;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l196, l197, host)?;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l170, host)?;
                                        l198 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l147, 8u32)?;
                                        l199 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l199, 0u32)?;
                                        vm.deduct_1(host)?;
                                        l200 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l199, 4u32)?;
                                        l201 = s_i32_0;
                                        l202 = 0i32;
                                        'blk_38: {
                                            'blk_39: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l202, l201) != 0 {
                                                    break 'blk_38;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l200, ops::i32_mul(l202, 4i32)), 0u32)?;
                                                l203 = s_i32_0;
                                                'blk_40: {
                                                    s_i32_0 = ops::i32_load(vm, 0, l203, 12u32)?;
                                                    l204 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l204, host)?;
                                                    l205 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l207 = s_i32_0;
                                                    ops::i32_store(vm, 0, l207, 0u32, ops::i32_add(l207, 16i32))?;
                                                    ops::i32_store(vm, 0, l207, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l207, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l207, 12u32, 1i32)?;
                                                    l206 = l207;
                                                    l208 = l205;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l208, host)?;
                                                    'blk_41: {
                                                        if s_i32_0 != 0 {
                                                            l209 = l2;
                                                            l210 = l205;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l209, l210, host)?;
                                                            l211 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l211, 0u32)?;
                                                            l2 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l211, 4u32)?;
                                                            l212 = s_i32_0;
                                                            l213 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l212, l213, host)?;
                                                            'blk_42: {
                                                                if s_i32_0 != 0 {
                                                                    l214 = l2;
                                                                    l215 = 0i32;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l211, 8u32)?;
                                                                    l216 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l217 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l217, 0u32, l214)?;
                                                                    ops::i32_store8(vm, 0, l217, 4u32, l215)?;
                                                                    ops::i32_store(vm, 0, l217, 8u32, l216)?;
                                                                    l218 = l217;
                                                                    return Ok(l218);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l211, 4u32)?;
                                                            l219 = s_i32_0;
                                                            l220 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l219, l220, host)?;
                                                            'blk_43: {
                                                                if s_i32_0 != 0 {
                                                                    break 'blk_40;
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, l211, 8u32)?;
                                                            l206 = s_i32_0;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l203, 12u32)?;
                                                            l221 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                                            l222 = s_i32_0;
                                                            ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
                                                            ops::i32_store(vm, 0, l222, 4u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l222, 8u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l222, 16u32, l221)?;
                                                            l206 = l222;
                                                        }
                                                    }
                                                    l223 = 0i32;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l110, host)?;
                                                    l224 = s_i64_0;
                                                    l225 = 0i64;
                                                    'blk_44: {
                                                        'blk_45: loop {
                                                            vm.deduct_1(host)?;
                                                            l226 = l225;
                                                            l227 = l224;
                                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l226, l227, host)?;
                                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                                break 'blk_44;
                                                            }
                                                            l228 = l225;
                                                            l229 = l228;
                                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l110, host)?;
                                                            l230 = s_i64_0;
                                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l229, l230, host)?;
                                                            'blk_46: {
                                                                if s_i32_0 != 0 {
                                                                    l231 = 1i32;
                                                                    l232 = l110;
                                                                    l233 = l228;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l232, l233, host)?;
                                                                    l234 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l235 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l235, 0u32, l231)?;
                                                                    ops::i32_store(vm, 0, l235, 4u32, l234)?;
                                                                    s_i32_0 = l235;
                                                                } else {
                                                                    l236 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l237 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
                                                                    ops::i32_store(vm, 0, l237, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l237, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
                                                                    l238 = l237;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l239 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l239, 0u32, l236)?;
                                                                    ops::i32_store(vm, 0, l239, 4u32, l238)?;
                                                                    s_i32_0 = l239;
                                                                }
                                                            }
                                                            l240 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l240, 0u32)?;
                                                            'blk_47: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l240, 4u32)?;
                                                                    l241 = s_i32_0;
                                                                    l242 = l241;
                                                                    l243 = l206;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, l242, l243, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            l244 = s_i32_0;
                                                            'blk_48: {
                                                                if l244 != 0 {
                                                                    l223 = 1i32;
                                                                    break 'blk_44;
                                                                } else {
                                                                }
                                                            }
                                                            l245 = l225;
                                                            l246 = 1i64;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l245, l246, host)?;
                                                            l225 = s_i64_0;
                                                            continue 'blk_45;
                                                            break 'blk_45;
                                                        }
                                                    }
                                                    'blk_49: {
                                                        if l223 != 0 {
                                                            break 'blk_40;
                                                        } else {
                                                        }
                                                    }
                                                    l247 = l110;
                                                    l248 = l206;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l247, l248, host)?;
                                                    l249 = l73;
                                                    l250 = 1114626i64;
                                                    l251 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l252 = s_i32_0;
                                                    ops::i64_store(vm, 0, l252, 0u32, l250)?;
                                                    ops::i64_store(vm, 0, l252, 8u32, l251)?;
                                                    l253 = l252;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l249, l253, host)?;
                                                    l254 = l73;
                                                    l255 = 1114422i64;
                                                    l256 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l257 = s_i32_0;
                                                    ops::i64_store(vm, 0, l257, 0u32, l255)?;
                                                    ops::i64_store(vm, 0, l257, 8u32, l256)?;
                                                    l258 = l257;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l254, l258, host)?;
                                                    l259 = l73;
                                                    l260 = 1114387i64;
                                                    l261 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l262 = s_i32_0;
                                                    ops::i64_store(vm, 0, l262, 0u32, l260)?;
                                                    ops::i64_store(vm, 0, l262, 8u32, l261)?;
                                                    l263 = l262;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l259, l263, host)?;
                                                    l264 = l73;
                                                    l265 = l109;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l264, l265, host)?;
                                                    l266 = l206;
                                                    s_i32_0 = ops::i32_load(vm, 0, l266, 0u32)?;
                                                    l267 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l266, 4u32)?;
                                                    l268 = s_i32_0;
                                                    l269 = 0i32;
                                                    'blk_50: {
                                                        'blk_51: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l269, l268) != 0 {
                                                                break 'blk_50;
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l267, ops::i32_mul(l269, 4i32)), 0u32)?;
                                                            l270 = s_i32_0;
                                                            'blk_52: {
                                                                l271 = l73;
                                                                l272 = 1114424i64;
                                                                l273 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                l274 = s_i32_0;
                                                                ops::i64_store(vm, 0, l274, 0u32, l272)?;
                                                                ops::i64_store(vm, 0, l274, 8u32, l273)?;
                                                                l275 = l274;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l271, l275, host)?;
                                                                l276 = l73;
                                                                l277 = l270;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l276, l277, host)?;
                                                            }
                                                            l269 = ops::i32_add(l269, 1i32);
                                                            continue 'blk_51;
                                                            break 'blk_51;
                                                        }
                                                    }
                                                    l278 = l73;
                                                    l279 = 1114423i64;
                                                    l280 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l281 = s_i32_0;
                                                    ops::i64_store(vm, 0, l281, 0u32, l279)?;
                                                    ops::i64_store(vm, 0, l281, 8u32, l280)?;
                                                    l282 = l281;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l278, l282, host)?;
                                                    l283 = l73;
                                                    l284 = 1114424i64;
                                                    l285 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l286 = s_i32_0;
                                                    ops::i64_store(vm, 0, l286, 0u32, l284)?;
                                                    ops::i64_store(vm, 0, l286, 8u32, l285)?;
                                                    l287 = l286;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l283, l287, host)?;
                                                    l288 = l73;
                                                    l289 = l198;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l288, l289, host)?;
                                                    l290 = l73;
                                                    l291 = 1114627i64;
                                                    l292 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l293 = s_i32_0;
                                                    ops::i64_store(vm, 0, l293, 0u32, l291)?;
                                                    ops::i64_store(vm, 0, l293, 8u32, l292)?;
                                                    vm.deduct_1(host)?;
                                                    l294 = l293;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l290, l294, host)?;
                                                }
                                                l202 = ops::i32_add(l202, 1i32);
                                                continue 'blk_39;
                                                break 'blk_39;
                                            }
                                        }
                                    }
                                    l128 = ops::i32_add(l128, 1i32);
                                    continue 'blk_28;
                                    break 'blk_28;
                                }
                            }
                        }
                        l114 = ops::i32_add(l114, 1i32);
                        continue 'blk_24;
                        break 'blk_24;
                    }
                }
            }
            l108 = ops::i32_add(l108, 1i32);
            continue 'blk_21;
            break 'blk_21;
        }
    }
    l295 = l73;
    l296 = 1114672i64;
    l297 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l298 = s_i32_0;
    ops::i64_store(vm, 0, l298, 0u32, l296)?;
    ops::i64_store(vm, 0, l298, 8u32, l297)?;
    l299 = l298;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l295, l299, host)?;
    l300 = l73;
    l301 = l1;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l300, l301, host)?;
    l302 = l2;
    l303 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l73, host)?;
    l304 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l305 = s_i32_0;
    ops::i32_store(vm, 0, l305, 0u32, l302)?;
    ops::i32_store8(vm, 0, l305, 4u32, l303)?;
    ops::i32_store(vm, 0, l305, 8u32, l304)?;
    l306 = l305;
    return Ok(l306);
    }

}
