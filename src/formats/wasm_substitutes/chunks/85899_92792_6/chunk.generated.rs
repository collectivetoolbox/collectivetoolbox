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

//! Generated native Rust WebAssembly substitute chunk `85899_92792_6`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_5cca95432b04_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l325: i64 = 0i64;
    let mut l326: i64 = 0i64;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i32 = 0i32;
    let mut l331: i64 = 0i64;
    let mut l332: i64 = 0i64;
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
    let mut l345: i64 = 0i64;
    let mut l346: i64 = 0i64;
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
    let mut l357: i32 = 0i32;
    let mut l358: i64 = 0i64;
    let mut l359: i64 = 0i64;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i64 = 0i64;
    let mut l370: i64 = 0i64;
    let mut l371: i32 = 0i32;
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
    let mut l382: i64 = 0i64;
    let mut l383: i32 = 0i32;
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
    let mut l460: i64 = 0i64;
    let mut l461: i64 = 0i64;
    let mut l462: i32 = 0i32;
    let mut l463: i32 = 0i32;
    let mut l464: i32 = 0i32;
    let mut l465: i32 = 0i32;
    let mut l466: i32 = 0i32;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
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
    let mut l537: i64 = 0i64;
    let mut l538: i64 = 0i64;
    let mut l539: i64 = 0i64;
    let mut l540: i32 = 0i32;
    let mut l541: i64 = 0i64;
    let mut l542: i64 = 0i64;
    let mut l543: i64 = 0i64;
    let mut l544: i32 = 0i32;
    let mut l545: i32 = 0i32;
    let mut l546: i32 = 0i32;
    let mut l547: i64 = 0i64;
    let mut l548: i64 = 0i64;
    let mut l549: i32 = 0i32;
    let mut l550: i32 = 0i32;
    let mut l551: i32 = 0i32;
    let mut l552: i64 = 0i64;
    let mut l553: i64 = 0i64;
    let mut l554: i64 = 0i64;
    let mut l555: i64 = 0i64;
    let mut l556: i64 = 0i64;
    let mut l557: i32 = 0i32;
    let mut l558: i32 = 0i32;
    let mut l559: i32 = 0i32;
    let mut l560: i64 = 0i64;
    let mut l561: i64 = 0i64;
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
    let mut l582: i32 = 0i32;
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l301 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l300, l301, host)?;
    'blk_37: {
        if s_i32_0 != 0 {
            l302 = l1;
            l303 = l95;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l302, l303, host)?;
            l304 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l304, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    l305 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l306 = s_i32_0;
                    ops::i32_store(vm, 0, l306, 0u32, ops::i32_add(l306, 16i32))?;
                    ops::i32_store(vm, 0, l306, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l306, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l306, 12u32, 1i32)?;
                    l307 = l306;
                    s_i32_0 = ops::i32_load(vm, 0, l304, 8u32)?;
                    l308 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l309 = s_i32_0;
                    ops::i32_store(vm, 0, l309, 0u32, l305)?;
                    ops::i32_store(vm, 0, l309, 4u32, l307)?;
                    ops::i32_store(vm, 0, l309, 8u32, l308)?;
                    l310 = l309;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l310));
                } else {
                }
            }
            l311 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l304, 8u32)?;
            l312 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l313 = s_i32_0;
            ops::i32_store(vm, 0, l313, 0u32, ops::i32_add(l313, 16i32))?;
            ops::i32_store(vm, 0, l313, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l313, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l313, 12u32, 1i32)?;
            l314 = l313;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l315 = s_i32_0;
            ops::i32_store(vm, 0, l315, 0u32, l311)?;
            ops::i32_store(vm, 0, l315, 4u32, l312)?;
            ops::i32_store(vm, 0, l315, 8u32, l314)?;
            l316 = l315;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l316));
        } else {
        }
    }
    l317 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l317, host)?;
    l318 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l318, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l318, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_39: {
        if s_i32_0 != 0 {
            l319 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l320 = s_i32_0;
            ops::i32_store(vm, 0, l320, 0u32, ops::i32_add(l320, 16i32))?;
            ops::i32_store(vm, 0, l320, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l320, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l320, 12u32, 1i32)?;
            l321 = l320;
            s_i32_0 = ops::i32_load(vm, 0, l318, 12u32)?;
            l322 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l323 = s_i32_0;
            ops::i32_store(vm, 0, l323, 0u32, l319)?;
            ops::i32_store(vm, 0, l323, 4u32, l321)?;
            ops::i32_store(vm, 0, l323, 8u32, l322)?;
            l324 = l323;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l324));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l318, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
    l325 = s_i64_0;
    l326 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l325, l326, host)?;
    'blk_40: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 80i32, host)?;
            l327 = s_i32_0;
            ops::i32_store(vm, 0, l327, 0u32, ops::i32_add(l327, 16i32))?;
            ops::i32_store(vm, 0, l327, 4u32, 64i32)?;
            ops::i32_store(vm, 0, l327, 8u32, 64i32)?;
            ops::i32_store(vm, 0, l327, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l327, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l327, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l327, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l327, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l327, 48u32, 8101242550510120480i64)?;
            ops::i64_store(vm, 0, l327, 56u32, 7310595060052031860i64)?;
            ops::i64_store(vm, 0, l327, 64u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l327, 72u32, 8390039475830484595i64)?;
            l328 = l327;
            let __t9 = l328;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t9);
        } else {
        }
    }
    l329 = l1;
    l330 = l299;
    l331 = 1116039i64;
    l332 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l333 = s_i32_0;
    ops::i64_store(vm, 0, l333, 0u32, l331)?;
    ops::i64_store(vm, 0, l333, 8u32, l332)?;
    l334 = l333;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l329, l330, l334, host)?;
    l335 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l335, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l335, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_41: {
        if s_i32_0 != 0 {
            l336 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l337 = s_i32_0;
            ops::i32_store(vm, 0, l337, 0u32, ops::i32_add(l337, 16i32))?;
            ops::i32_store(vm, 0, l337, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l337, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l337, 12u32, 1i32)?;
            l338 = l337;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l335, 12u32)?;
            l339 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l340 = s_i32_0;
            ops::i32_store(vm, 0, l340, 0u32, l336)?;
            ops::i32_store(vm, 0, l340, 4u32, l338)?;
            ops::i32_store(vm, 0, l340, 8u32, l339)?;
            l341 = l340;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l341));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l335, 8u32)?;
    l342 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l344 = s_i32_0;
    ops::i32_store(vm, 0, l344, 0u32, ops::i32_add(l344, 16i32))?;
    ops::i32_store(vm, 0, l344, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l344, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l344, 12u32, 1i32)?;
    l343 = l344;
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l342, host)?;
    l345 = s_i64_0;
    l346 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l345, l346, host)?;
    'blk_42: {
        if s_i32_0 != 0 {
            l347 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 37usize, l347, host)?;
            l348 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l348, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l348, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_43: {
                if s_i32_0 != 0 {
                    l349 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l350 = s_i32_0;
                    ops::i32_store(vm, 0, l350, 0u32, ops::i32_add(l350, 16i32))?;
                    ops::i32_store(vm, 0, l350, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l350, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l350, 12u32, 1i32)?;
                    l351 = l350;
                    s_i32_0 = ops::i32_load(vm, 0, l348, 12u32)?;
                    l352 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l353 = s_i32_0;
                    ops::i32_store(vm, 0, l353, 0u32, l349)?;
                    ops::i32_store(vm, 0, l353, 4u32, l351)?;
                    ops::i32_store(vm, 0, l353, 8u32, l352)?;
                    l354 = l353;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l354));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l348, 8u32)?;
            l343 = s_i32_0;
            l355 = l1;
            l356 = l343;
            l357 = l299;
            l358 = 1116039i64;
            l359 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l360 = s_i32_0;
            ops::i64_store(vm, 0, l360, 0u32, l358)?;
            ops::i64_store(vm, 0, l360, 8u32, l359)?;
            l361 = l360;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 38usize, l355, l356, l357, l361, host)?;
            l362 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l362, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l362, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_44: {
                if s_i32_0 != 0 {
                    l363 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l364 = s_i32_0;
                    ops::i32_store(vm, 0, l364, 0u32, ops::i32_add(l364, 16i32))?;
                    ops::i32_store(vm, 0, l364, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l364, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l364, 12u32, 1i32)?;
                    l365 = l364;
                    s_i32_0 = ops::i32_load(vm, 0, l362, 12u32)?;
                    l366 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l367 = s_i32_0;
                    ops::i32_store(vm, 0, l367, 0u32, l363)?;
                    ops::i32_store(vm, 0, l367, 4u32, l365)?;
                    ops::i32_store(vm, 0, l367, 8u32, l366)?;
                    l368 = l367;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l368));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l362, 8u32)?;
            l342 = s_i32_0;
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l342, host)?;
    l369 = s_i64_0;
    l370 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l369, l370, host)?;
    'blk_45: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 83i32, host)?;
            l371 = s_i32_0;
            ops::i32_store(vm, 0, l371, 0u32, ops::i32_add(l371, 16i32))?;
            ops::i32_store(vm, 0, l371, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l371, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l371, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l371, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l371, 24u32, 8243124909658808421i64)?;
            ops::i64_store(vm, 0, l371, 32u32, 8391736016636110196i64)?;
            ops::i64_store(vm, 0, l371, 40u32, 7142834830620061289i64)?;
            ops::i64_store(vm, 0, l371, 48u32, 8462094514329837928i64)?;
            ops::i64_store(vm, 0, l371, 56u32, 8742366960238486638i64)?;
            ops::i64_store(vm, 0, l371, 64u32, 7021788157996004467i64)?;
            ops::i64_store(vm, 0, l371, 72u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l371, 80u32, 104i32)?;
            ops::i32_store8(vm, 0, l371, 81u32, 111i32)?;
            ops::i32_store8(vm, 0, l371, 82u32, 116i32)?;
            l372 = l371;
            let __t10 = l372;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t10);
        } else {
        }
    }
    l373 = l95;
    l374 = l342;
    s_i32_0 = ops::i32_load(vm, 0, l374, 0u32)?;
    l375 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l374, 4u32)?;
    l376 = s_i32_0;
    l377 = 0i32;
    'blk_46: {
        'blk_47: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l377, l376) != 0 {
                break 'blk_46;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l375, ops::i32_mul(l377, 4i32)), 0u32)?;
            l378 = s_i32_0;
            'blk_48: {
                l379 = l373;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l379, host)?;
                l380 = s_i32_0;
                l381 = l380;
                l382 = 0i64;
                s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                l383 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l381, l382, l383, host)?;
                l384 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 39usize, l384, host)?;
                l385 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l378, 12u32)?;
                l386 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 39usize, l386, host)?;
                l387 = s_i32_0;
                l388 = 1927i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l387, l388, host)?;
                l389 = s_i32_0;
                l390 = l385;
                l391 = 2192i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l390, l391, host)?;
                l392 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l378, 8u32)?;
                l393 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 39usize, l393, host)?;
                l394 = s_i32_0;
                l395 = 2221i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l394, l395, host)?;
                l396 = s_i32_0;
                l397 = l385;
                l398 = 2221i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l397, l398, host)?;
                'blk_49: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l399 = l385;
                        l400 = 2192i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l399, l400, host)?;
                    }
                }
                l401 = s_i32_0;
                l402 = l373;
                'blk_50: {
                    if l389 != 0 {
                        s_i32_0 = l392;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_51: {
                    if s_i32_0 != 0 {
                        l403 = l1;
                        l404 = l373;
                        l405 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 40usize, l403, l404, l405, host)?;
                        l406 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l406, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l406, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_52: {
                            if s_i32_0 != 0 {
                                l407 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l408 = s_i32_0;
                                ops::i32_store(vm, 0, l408, 0u32, ops::i32_add(l408, 16i32))?;
                                ops::i32_store(vm, 0, l408, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l408, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l408, 12u32, 1i32)?;
                                l409 = l408;
                                s_i32_0 = ops::i32_load(vm, 0, l406, 8u32)?;
                                l410 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l411 = s_i32_0;
                                ops::i32_store(vm, 0, l411, 0u32, l407)?;
                                ops::i32_store(vm, 0, l411, 4u32, l409)?;
                                ops::i32_store(vm, 0, l411, 8u32, l410)?;
                                l412 = l411;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l412));
                            } else {
                            }
                        }
                        l413 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l406, 8u32)?;
                        l414 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 41usize, l413, l414, host)?;
                        l415 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l415, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l415, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_53: {
                            if s_i32_0 != 0 {
                                l416 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l417 = s_i32_0;
                                ops::i32_store(vm, 0, l417, 0u32, ops::i32_add(l417, 16i32))?;
                                ops::i32_store(vm, 0, l417, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l417, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l417, 12u32, 1i32)?;
                                l418 = l417;
                                s_i32_0 = ops::i32_load(vm, 0, l415, 8u32)?;
                                l419 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l420 = s_i32_0;
                                ops::i32_store(vm, 0, l420, 0u32, l416)?;
                                ops::i32_store(vm, 0, l420, 4u32, l418)?;
                                ops::i32_store(vm, 0, l420, 8u32, l419)?;
                                l421 = l420;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l421));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l415, 8u32)?;
                        l402 = s_i32_0;
                    } else {
                        'blk_54: {
                            if l396 != 0 {
                                s_i32_0 = l401;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_55: {
                            if s_i32_0 != 0 {
                                l422 = l1;
                                l423 = l373;
                                l424 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 40usize, l422, l423, l424, host)?;
                                l425 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l425, 0u32)?;
                                l1 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l425, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                'blk_56: {
                                    if s_i32_0 != 0 {
                                        l426 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l427 = s_i32_0;
                                        ops::i32_store(vm, 0, l427, 0u32, ops::i32_add(l427, 16i32))?;
                                        ops::i32_store(vm, 0, l427, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l427, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l427, 12u32, 1i32)?;
                                        l428 = l427;
                                        s_i32_0 = ops::i32_load(vm, 0, l425, 8u32)?;
                                        l429 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                        l430 = s_i32_0;
                                        ops::i32_store(vm, 0, l430, 0u32, l426)?;
                                        ops::i32_store(vm, 0, l430, 4u32, l428)?;
                                        ops::i32_store(vm, 0, l430, 8u32, l429)?;
                                        l431 = l430;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l431));
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l425, 8u32)?;
                                l402 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l378, 18u32)?;
                l432 = s_i32_0;
                l433 = 0i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l432, l433, host)?;
                'blk_57: {
                    if s_i32_0 != 0 {
                        l434 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l378, 20u32)?;
                        l435 = s_i32_0;
                        l436 = l402;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 42usize, l434, l435, l436, host)?;
                        l437 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l437, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l437, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_58: {
                            if s_i32_0 != 0 {
                                l438 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l439 = s_i32_0;
                                ops::i32_store(vm, 0, l439, 0u32, ops::i32_add(l439, 16i32))?;
                                ops::i32_store(vm, 0, l439, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l439, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l439, 12u32, 1i32)?;
                                l440 = l439;
                                s_i32_0 = ops::i32_load(vm, 0, l437, 8u32)?;
                                l441 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                vm.deduct_1(host)?;
                                l442 = s_i32_0;
                                ops::i32_store(vm, 0, l442, 0u32, l438)?;
                                ops::i32_store(vm, 0, l442, 4u32, l440)?;
                                ops::i32_store(vm, 0, l442, 8u32, l441)?;
                                l443 = l442;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l443));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l437, 8u32)?;
                        l373 = s_i32_0;
                    } else {
                        l444 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l446 = s_i32_0;
                        ops::i32_store(vm, 0, l446, 0u32, ops::i32_add(l446, 16i32))?;
                        ops::i32_store(vm, 0, l446, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l446, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l446, 12u32, 1i32)?;
                        l445 = l446;
                        l447 = l342;
                        s_i32_0 = ops::i32_load(vm, 0, l447, 0u32)?;
                        l448 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l447, 4u32)?;
                        l449 = s_i32_0;
                        l450 = 0i32;
                        'blk_59: {
                            'blk_60: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l450, l449) != 0 {
                                    break 'blk_59;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l448, ops::i32_mul(l450, 4i32)), 0u32)?;
                                l451 = s_i32_0;
                                'blk_61: {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l451, 18u32)?;
                                    l452 = s_i32_0;
                                    l453 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l452, l453, host)?;
                                    'blk_62: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l451, 17u32)?;
                                            'blk_63: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l451, 8u32)?;
                                                    l454 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 39usize, l454, host)?;
                                                    l455 = s_i32_0;
                                                    l456 = 2192i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l455, l456, host)?;
                                                    'blk_64: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l451, 12u32)?;
                                                            l457 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 39usize, l457, host)?;
                                                            l458 = s_i32_0;
                                                            l459 = 1927i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l458, l459, host)?;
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
                                    'blk_65: {
                                        if s_i32_0 != 0 {
                                            l444 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l451, 20u32)?;
                                            l445 = s_i32_0;
                                            break 'blk_59;
                                        } else {
                                        }
                                    }
                                }
                                l450 = ops::i32_add(l450, 1i32);
                                continue 'blk_60;
                                break 'blk_60;
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l444, host)?;
                        'blk_66: {
                            if s_i32_0 != 0 {
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l343, host)?;
                                l460 = s_i64_0;
                                l461 = 0i64;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l460, l461, host)?;
                                'blk_67: {
                                    if s_i32_0 != 0 {
                                        vm.deduct_1(host)?;
                                        l462 = l1;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 37usize, l462, host)?;
                                        l463 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l463, 0u32)?;
                                        l1 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l463, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                        'blk_68: {
                                            if s_i32_0 != 0 {
                                                l464 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l465 = s_i32_0;
                                                ops::i32_store(vm, 0, l465, 0u32, ops::i32_add(l465, 16i32))?;
                                                ops::i32_store(vm, 0, l465, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l465, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l465, 12u32, 1i32)?;
                                                l466 = l465;
                                                s_i32_0 = ops::i32_load(vm, 0, l463, 12u32)?;
                                                l467 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                                l468 = s_i32_0;
                                                ops::i32_store(vm, 0, l468, 0u32, l464)?;
                                                ops::i32_store(vm, 0, l468, 4u32, l466)?;
                                                ops::i32_store(vm, 0, l468, 8u32, l467)?;
                                                l469 = l468;
                                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l469));
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l463, 8u32)?;
                                        l343 = s_i32_0;
                                    } else {
                                    }
                                }
                                vm.deduct_1(host)?;
                                l470 = l343;
                                s_i32_0 = ops::i32_load(vm, 0, l470, 0u32)?;
                                l471 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l470, 4u32)?;
                                l472 = s_i32_0;
                                l473 = 0i32;
                                'blk_69: {
                                    'blk_70: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l473, l472) != 0 {
                                            break 'blk_69;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l471, ops::i32_mul(l473, 4i32)), 0u32)?;
                                        l474 = s_i32_0;
                                        'blk_71: {
                                            s_i32_0 = ops::i32_load(vm, 0, l474, 8u32)?;
                                            l475 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 39usize, l475, host)?;
                                            l476 = s_i32_0;
                                            l477 = 2192i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l476, l477, host)?;
                                            'blk_72: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l474, 12u32)?;
                                                    l478 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 39usize, l478, host)?;
                                                    l479 = s_i32_0;
                                                    l480 = 1927i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l479, l480, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_73: {
                                                if s_i32_0 != 0 {
                                                    l481 = l1;
                                                    s_i32_0 = ops::i32_load(vm, 0, l474, 0u32)?;
                                                    l482 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l481, l482, host)?;
                                                    l483 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l483, 0u32)?;
                                                    l1 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l483, 4u32)?;
                                                    l484 = s_i32_0;
                                                    l485 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l484, l485, host)?;
                                                    'blk_74: {
                                                        if s_i32_0 != 0 {
                                                            l486 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l487 = s_i32_0;
                                                            ops::i32_store(vm, 0, l487, 0u32, ops::i32_add(l487, 16i32))?;
                                                            ops::i32_store(vm, 0, l487, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l487, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l487, 12u32, 1i32)?;
                                                            l488 = l487;
                                                            s_i32_0 = ops::i32_load(vm, 0, l483, 8u32)?;
                                                            l489 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                                            l490 = s_i32_0;
                                                            ops::i32_store(vm, 0, l490, 0u32, l486)?;
                                                            ops::i32_store(vm, 0, l490, 4u32, l488)?;
                                                            ops::i32_store(vm, 0, l490, 8u32, l489)?;
                                                            l491 = l490;
                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l491));
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l483, 4u32)?;
                                                    l492 = s_i32_0;
                                                    l493 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l492, l493, host)?;
                                                    'blk_75: {
                                                        if s_i32_0 != 0 {
                                                            l444 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l483, 8u32)?;
                                                            l445 = s_i32_0;
                                                            break 'blk_69;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l473 = ops::i32_add(l473, 1i32);
                                        continue 'blk_70;
                                        break 'blk_70;
                                    }
                                }
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l444, host)?;
                        'blk_76: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 81i32, host)?;
                                l494 = s_i32_0;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l494, 0u32, ops::i32_add(l494, 16i32))?;
                                ops::i32_store(vm, 0, l494, 4u32, 65i32)?;
                                ops::i32_store(vm, 0, l494, 8u32, 65i32)?;
                                ops::i32_store(vm, 0, l494, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l494, 16u32, 8532478939210215246i64)?;
                                ops::i64_store(vm, 0, l494, 24u32, 5504919787791392869i64)?;
                                ops::i64_store(vm, 0, l494, 32u32, 5571869006667674669i64)?;
                                ops::i64_store(vm, 0, l494, 40u32, 8390880615077995296i64)?;
                                ops::i64_store(vm, 0, l494, 48u32, 7236850772546187877i64)?;
                                ops::i64_store(vm, 0, l494, 56u32, 8391183928654719264i64)?;
                                ops::i64_store(vm, 0, l494, 64u32, 7525622121320443237i64)?;
                                ops::i64_store(vm, 0, l494, 72u32, 8027793262296068896i64)?;
                                ops::i32_store8(vm, 0, l494, 80u32, 116i32)?;
                                l495 = l494;
                                let __t11 = l495;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t11);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l378, 0u32)?;
                        l496 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 43usize, l496, host)?;
                        l497 = s_i32_0;
                        vm.deduct_1(host)?;
                        l498 = l1;
                        l499 = l497;
                        l500 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 40usize, l498, l499, l500, host)?;
                        l501 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l501, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l501, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_77: {
                            if s_i32_0 != 0 {
                                l502 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l503 = s_i32_0;
                                ops::i32_store(vm, 0, l503, 0u32, ops::i32_add(l503, 16i32))?;
                                ops::i32_store(vm, 0, l503, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l503, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l503, 12u32, 1i32)?;
                                l504 = l503;
                                s_i32_0 = ops::i32_load(vm, 0, l501, 8u32)?;
                                l505 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l506 = s_i32_0;
                                ops::i32_store(vm, 0, l506, 0u32, l502)?;
                                ops::i32_store(vm, 0, l506, 4u32, l504)?;
                                ops::i32_store(vm, 0, l506, 8u32, l505)?;
                                l507 = l506;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l507));
                            } else {
                            }
                        }
                        l508 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l501, 8u32)?;
                        l509 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 41usize, l508, l509, host)?;
                        l510 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l510, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l510, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_78: {
                            if s_i32_0 != 0 {
                                l511 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l512 = s_i32_0;
                                ops::i32_store(vm, 0, l512, 0u32, ops::i32_add(l512, 16i32))?;
                                ops::i32_store(vm, 0, l512, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l512, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l512, 12u32, 1i32)?;
                                l513 = l512;
                                s_i32_0 = ops::i32_load(vm, 0, l510, 8u32)?;
                                l514 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l515 = s_i32_0;
                                ops::i32_store(vm, 0, l515, 0u32, l511)?;
                                ops::i32_store(vm, 0, l515, 4u32, l513)?;
                                ops::i32_store(vm, 0, l515, 8u32, l514)?;
                                l516 = l515;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l516));
                            } else {
                            }
                        }
                        l517 = l1;
                        l518 = l445;
                        s_i32_0 = ops::i32_load(vm, 0, l510, 8u32)?;
                        l519 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 42usize, l517, l518, l519, host)?;
                        l520 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l520, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l520, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_79: {
                            if s_i32_0 != 0 {
                                l521 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l522 = s_i32_0;
                                ops::i32_store(vm, 0, l522, 0u32, ops::i32_add(l522, 16i32))?;
                                ops::i32_store(vm, 0, l522, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l522, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l522, 12u32, 1i32)?;
                                l523 = l522;
                                s_i32_0 = ops::i32_load(vm, 0, l520, 8u32)?;
                                l524 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l525 = s_i32_0;
                                ops::i32_store(vm, 0, l525, 0u32, l521)?;
                                ops::i32_store(vm, 0, l525, 4u32, l523)?;
                                ops::i32_store(vm, 0, l525, 8u32, l524)?;
                                l526 = l525;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l526));
                            } else {
                            }
                        }
                        l527 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l520, 8u32)?;
                        l528 = s_i32_0;
                        l529 = l402;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 42usize, l527, l528, l529, host)?;
                        l530 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l530, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l530, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_80: {
                            if s_i32_0 != 0 {
                                l531 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l532 = s_i32_0;
                                ops::i32_store(vm, 0, l532, 0u32, ops::i32_add(l532, 16i32))?;
                                ops::i32_store(vm, 0, l532, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l532, 8u32, 0i32)?;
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
                        s_i32_0 = ops::i32_load(vm, 0, l530, 8u32)?;
                        l373 = s_i32_0;
                    }
                }
            }
            l377 = ops::i32_add(l377, 1i32);
            continue 'blk_47;
            break 'blk_47;
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l373, host)?;
    l537 = s_i64_0;
    l538 = l537;
    l539 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l538, l539, host)?;
    'blk_81: {
        if s_i32_0 != 0 {
            l540 = l373;
            l541 = 0i64;
            l542 = 1114112i64;
            l543 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l544 = s_i32_0;
            ops::i64_store(vm, 0, l544, 0u32, l542)?;
            ops::i64_store(vm, 0, l544, 8u32, l543)?;
            l545 = l544;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l540, l541, l545, host)?;
            l546 = s_i32_0;
            l547 = 1116039i64;
            l548 = 0i64;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l549 = s_i32_0;
            ops::i64_store(vm, 0, l549, 0u32, l547)?;
            ops::i64_store(vm, 0, l549, 8u32, l548)?;
            l550 = l549;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l546, l550, host)?;
            'blk_82: {
                if s_i32_0 != 0 {
                    l551 = l373;
                    l552 = l537;
                    l553 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 44usize, l552, l553, host)?;
                    l554 = s_i64_0;
                    l555 = 1114112i64;
                    l556 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l557 = s_i32_0;
                    ops::i64_store(vm, 0, l557, 0u32, l555)?;
                    ops::i64_store(vm, 0, l557, 8u32, l556)?;
                    l558 = l557;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l551, l554, l558, host)?;
                    l559 = s_i32_0;
                    l560 = 1116040i64;
                    l561 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l562 = s_i32_0;
                    ops::i64_store(vm, 0, l562, 0u32, l560)?;
                    ops::i64_store(vm, 0, l562, 8u32, l561)?;
                    l563 = l562;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l559, l563, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_83: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l564 = l373;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l564, host)?;
        }
    }
    l565 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l565, host)?;
    'blk_84: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 87i32, host)?;
            l566 = s_i32_0;
            ops::i32_store(vm, 0, l566, 0u32, ops::i32_add(l566, 16i32))?;
            ops::i32_store(vm, 0, l566, 4u32, 71i32)?;
            ops::i32_store(vm, 0, l566, 8u32, 71i32)?;
            ops::i32_store(vm, 0, l566, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l566, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l566, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l566, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l566, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l566, 48u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l566, 56u32, 8030604369593581911i64)?;
            ops::i64_store(vm, 0, l566, 64u32, 7152886227910357607i64)?;
            ops::i64_store(vm, 0, l566, 72u32, 4912915058108477728i64)?;
            ops::i32_store8(vm, 0, l566, 80u32, 99i32)?;
            ops::i32_store8(vm, 0, l566, 81u32, 32i32)?;
            ops::i32_store8(vm, 0, l566, 82u32, 49i32)?;
            ops::i32_store8(vm, 0, l566, 83u32, 57i32)?;
            ops::i32_store8(vm, 0, l566, 84u32, 50i32)?;
            ops::i32_store8(vm, 0, l566, 85u32, 56i32)?;
            ops::i32_store8(vm, 0, l566, 86u32, 41i32)?;
            l567 = l566;
            let __t12 = l567;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t12);
        } else {
        }
    }
    l568 = l1;
    l569 = l373;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l568, l569, host)?;
    l570 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l570, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_85: {
        if s_i32_0 != 0 {
            l571 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l572 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l572, 0u32, ops::i32_add(l572, 16i32))?;
            ops::i32_store(vm, 0, l572, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l572, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l572, 12u32, 1i32)?;
            l573 = l572;
            s_i32_0 = ops::i32_load(vm, 0, l570, 8u32)?;
            l574 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l575 = s_i32_0;
            ops::i32_store(vm, 0, l575, 0u32, l571)?;
            ops::i32_store(vm, 0, l575, 4u32, l573)?;
            ops::i32_store(vm, 0, l575, 8u32, l574)?;
            l576 = l575;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l576));
        } else {
        }
    }
    l577 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l570, 8u32)?;
    l578 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l579 = s_i32_0;
    ops::i32_store(vm, 0, l579, 0u32, ops::i32_add(l579, 16i32))?;
    ops::i32_store(vm, 0, l579, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l579, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l579, 12u32, 1i32)?;
    l580 = l579;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l581 = s_i32_0;
    ops::i32_store(vm, 0, l581, 0u32, l577)?;
    ops::i32_store(vm, 0, l581, 4u32, l578)?;
    ops::i32_store(vm, 0, l581, 8u32, l580)?;
    l582 = l581;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l582));
    }

    #[inline(never)]
    pub fn f_5cca95432b04(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5cca95432b04_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4bba168edf79(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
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
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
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
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l3 = l2;
            l4 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l5 = l0;
            l6 = l2;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, l6, l7, host)?;
            l8 = s_i32_0;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            l11 = l10;
            l12 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l12, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l13 = l2;
                    l14 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l13, l14, host)?;
                    l15 = s_i64_0;
                    l16 = l15;
                    l17 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l16, l17, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l18 = l15;
                            l19 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l18, l19, host)?;
                        } else {
                            s_i64_0 = l15;
                        }
                    }
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l20 = l10;
            l21 = 203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, l21, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l22 = l2;
                    l23 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l22, l23, host)?;
                    l2 = s_i64_0;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            l24 = l2;
                            l25 = l1;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l24, l25, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_6;
                            }
                            l26 = l0;
                            l27 = l2;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l28 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l26, l27, l28, host)?;
                            l29 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l29, host)?;
                            l30 = s_i32_0;
                            l31 = l2;
                            l32 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l31, l32, host)?;
                            l2 = s_i64_0;
                            l33 = l30;
                            l34 = 204i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l33, l34, host)?;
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
            l35 = l10;
            l36 = 6i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l35, l36, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l37 = l2;
                    l38 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l37, l38, host)?;
                    l2 = s_i64_0;
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            l39 = l2;
                            l40 = l1;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l39, l40, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_10;
                            }
                            l41 = l0;
                            l42 = l2;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l41, l42, l43, host)?;
                            l44 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l44, host)?;
                            l45 = s_i32_0;
                            l46 = l2;
                            l47 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l46, l47, host)?;
                            l2 = s_i64_0;
                            l48 = l45;
                            l49 = 7i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l48, l49, host)?;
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
            l50 = l10;
            l51 = 270i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l50, l51, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l52 = l2;
                    l53 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l52, l53, host)?;
                    l2 = s_i64_0;
                    'blk_14: {
                        'blk_15: loop {
                            vm.deduct_1(host)?;
                            l54 = l2;
                            l55 = l1;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l54, l55, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_14;
                            }
                            l56 = l0;
                            l57 = l2;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l58 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l56, l57, l58, host)?;
                            l59 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l59, host)?;
                            l60 = s_i32_0;
                            l61 = l60;
                            l62 = 255i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l61, l62, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l63 = l2;
                                    l64 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l63, l64, host)?;
                                    l65 = s_i64_0;
                                    l66 = l65;
                                    l67 = l1;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l66, l67, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l68 = l65;
                                            l69 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l68, l69, host)?;
                                        } else {
                                            s_i64_0 = l65;
                                        }
                                    }
                                    l2 = s_i64_0;
                                    continue 'blk_15;
                                } else {
                                }
                            }
                            l70 = l2;
                            l71 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l70, l71, host)?;
                            l2 = s_i64_0;
                            l72 = l60;
                            l73 = 271i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l72, l73, host)?;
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
            l74 = l10;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l74, l75, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l76 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l76, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l77 = 1i32;
                            return Ok(l77);
                        } else {
                        }
                    }
                    l78 = l2;
                    l79 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l78, l79, host)?;
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l80 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l80, host)?;
            l81 = s_i32_0;
            l82 = l81;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l83 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l82, l83, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    l84 = l81;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l84, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            l85 = 1i32;
                            return Ok(l85);
                        } else {
                        }
                    }
                    l86 = l2;
                    l87 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l86, l87, host)?;
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l88 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l88, host)?;
            l89 = s_i32_0;
            l90 = l89;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l90, host)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    l91 = 1i32;
                    return Ok(l91);
                } else {
                }
            }
            l92 = l89;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l93 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l92, l93, host)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    l94 = l89;
                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                    l95 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l94, l95, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_25: {
                if s_i32_0 != 0 {
                    l96 = 1i32;
                    return Ok(l96);
                } else {
                }
            }
            l97 = l2;
            l98 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l97, l98, host)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l99 = 0i32;
    return Ok(l99);
    }

    #[inline(never)]
    pub fn f_43096567d7c2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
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
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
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
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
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
                l13 = l12;
                s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                l14 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, l14, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l15 = l1;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l12, host)?;
                        l16 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l15, l16, host)?;
                        l17 = s_i64_0;
                        l18 = 1099511628211i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l17, l18, host)?;
                        l1 = s_i64_0;
                        break 'blk_3;
                    } else {
                    }
                }
                l19 = l10;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l19, host)?;
                l20 = s_i32_0;
                l21 = l20;
                s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                l22 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l21, l22, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l23 = l1;
                        l24 = 2228224i64;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l20, host)?;
                        l25 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l24, l25, host)?;
                        l26 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l23, l26, host)?;
                        l27 = s_i64_0;
                        l28 = 1099511628211i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l27, l28, host)?;
                        l1 = s_i64_0;
                        break 'blk_3;
                    } else {
                    }
                }
                l29 = l10;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l29, host)?;
                l30 = s_i32_0;
                l31 = 0i64;
                l32 = 0i64;
                l33 = l30;
                s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                l34 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l33, l34, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l35 = l30;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l35, host)?;
                        l36 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i64_0 = ops::i64_load(vm, 0, l36, 8u32)?;
                                l37 = s_i64_0;
                                s_i64_0 = l37;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l36, 16u32)?;
                                l38 = s_i32_0;
                                s_i64_0 = 0i64;
                            }
                        }
                        l31 = s_i64_0;
                    } else {
                        l39 = l30;
                        s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                        l40 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l39, l40, host)?;
                        l41 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l41, host)?;
                        l42 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i64_0 = ops::i64_load(vm, 0, l42, 8u32)?;
                                l43 = s_i64_0;
                                s_i64_0 = l43;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l42, 16u32)?;
                                l44 = s_i32_0;
                                s_i64_0 = 0i64;
                            }
                        }
                        l31 = s_i64_0;
                        l45 = l30;
                        l46 = 64i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l45, l46, host)?;
                        l47 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                                l48 = s_i32_0;
                                s_i32_0 = l48;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l47, 8u32)?;
                                l49 = s_i32_0;
                                s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            }
                        }
                        l50 = s_i32_0;
                        l51 = l50;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l51, host)?;
                        l52 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                s_i64_0 = ops::i64_load(vm, 0, l52, 8u32)?;
                                l53 = s_i64_0;
                                s_i64_0 = l53;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l52, 16u32)?;
                                l54 = s_i32_0;
                                s_i64_0 = 0i64;
                            }
                        }
                        l32 = s_i64_0;
                    }
                }
                l55 = l1;
                l56 = l31;
                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l55, l56, host)?;
                l57 = s_i64_0;
                l58 = 1099511628211i64;
                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l57, l58, host)?;
                l1 = s_i64_0;
                l59 = l32;
                l60 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l59, l60, host)?;
                'blk_11: {
                    if s_i32_0 != 0 {
                        l61 = l1;
                        l62 = l32;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l61, l62, host)?;
                        l63 = s_i64_0;
                        l64 = 1099511628211i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l63, l64, host)?;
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
    l65 = l1;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_ff54f9c636bf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l5 = s_i64_0;
            s_i64_0 = l5;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 16u32)?;
            l6 = s_i32_0;
            s_i64_0 = 0i64;
        }
    }
    l7 = s_i64_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_028d3acd4c7f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_d6139ee2f358(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 16i64, host)?;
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
    pub fn f_302f30b0d1b2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, l6, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
    l9 = s_i32_0;
    l10 = 1927i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l0;
            l12 = 1i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l11, l12, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
            l15 = s_i32_0;
            l16 = 559i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l16, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l17 = l0;
                    l18 = l1;
                    l19 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l18, l19, host)?;
                    l20 = s_i64_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    l21 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l17, l20, l21, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l22, host)?;
                    l23 = s_i32_0;
                    l24 = 560i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l23, l24, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l25 = l0;
                            l26 = l1;
                            l27 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l26, l27, host)?;
                            l28 = s_i64_0;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l29 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l25, l28, l29, host)?;
                            l30 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l30, host)?;
                            l31 = s_i32_0;
                            l32 = 1928i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l31, l32, host)?;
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
    l33 = s_i32_0;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_665387c7da41(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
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
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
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
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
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
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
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
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l7, 28u32)?;
                l9 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                l10 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                l11 = s_i32_0;
                l12 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l12, l11) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 4i32)), 0u32)?;
                        l13 = s_i32_0;
                        'blk_6: {
                            l14 = l8;
                            l15 = l13;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l15, host)?;
                            l8 = s_i32_0;
                        }
                        l12 = ops::i32_add(l12, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                l16 = l2;
                l17 = l8;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l17, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l19 = s_i32_0;
    l20 = 0i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            l21 = l20;
            l22 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l21, l22, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_7;
            }
            l23 = l0;
            l24 = l20;
            l25 = l24;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l23, host)?;
            l26 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l25, l26, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    l28 = l23;
                    l29 = l24;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l28, l29, host)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store8(vm, 0, l31, 0u32, l27)?;
                    ops::i32_store(vm, 0, l31, 4u32, l30)?;
                    s_i32_0 = l31;
                } else {
                    l32 = 0i32;
                    l33 = 0i32;
                    l34 = 0i32;
                    l35 = 0i32;
                    l36 = 0i32;
                    l37 = 0i32;
                    l38 = 0i32;
                    l39 = 0i64;
                    l40 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    l44 = l43;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    l46 = l45;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    l48 = l47;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    l50 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    l52 = l51;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    l54 = l53;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    l56 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 44i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store8(vm, 0, l59, 0u32, l33)?;
                    ops::i32_store8(vm, 0, l59, 1u32, l34)?;
                    ops::i32_store8(vm, 0, l59, 2u32, l35)?;
                    ops::i32_store8(vm, 0, l59, 3u32, l36)?;
                    ops::i32_store8(vm, 0, l59, 4u32, l37)?;
                    ops::i32_store8(vm, 0, l59, 5u32, l38)?;
                    ops::i32_store(vm, 0, l59, 8u32, l42)?;
                    ops::i32_store(vm, 0, l59, 12u32, l44)?;
                    ops::i32_store(vm, 0, l59, 16u32, l46)?;
                    ops::i32_store(vm, 0, l59, 20u32, l48)?;
                    ops::i32_store(vm, 0, l59, 24u32, l50)?;
                    ops::i32_store(vm, 0, l59, 28u32, l52)?;
                    ops::i32_store(vm, 0, l59, 32u32, l54)?;
                    ops::i32_store(vm, 0, l59, 36u32, l56)?;
                    ops::i32_store(vm, 0, l59, 40u32, l58)?;
                    l60 = l59;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                    l61 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l61, 0u32, l32)?;
                    ops::i32_store(vm, 0, l61, 4u32, l60)?;
                    s_i32_0 = l61;
                }
            }
            l62 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                    l63 = s_i32_0;
                    s_i32_0 = l63;
                } else {
                    break 'blk_7;
                }
            }
            l64 = s_i32_0;
            l65 = l18;
            l66 = l20;
            l67 = l66;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l65, host)?;
            l68 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l67, l68, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l69 = 1i32;
                    l70 = l65;
                    l71 = l66;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l70, l71, host)?;
                    l72 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store8(vm, 0, l73, 0u32, l69)?;
                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                    s_i32_0 = l73;
                } else {
                    l74 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l76 = l75;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store8(vm, 0, l77, 0u32, l74)?;
                    ops::i32_store(vm, 0, l77, 4u32, l76)?;
                    s_i32_0 = l77;
                }
            }
            l78 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
                    l79 = s_i32_0;
                    s_i32_0 = l79;
                } else {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
                }
            }
            l80 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, 4i64, host)?;
            l81 = s_i32_0;
            l82 = 0i64;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    l83 = l82;
                    l84 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l83, l84, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_13;
                    }
                    l85 = l20;
                    l86 = l82;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l85, l86, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            l87 = l0;
                            l88 = l82;
                            l89 = l88;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l87, host)?;
                            l90 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l89, l90, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l91 = 1i32;
                                    l92 = l87;
                                    l93 = l88;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l92, l93, host)?;
                                    l94 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                    l95 = s_i32_0;
                                    ops::i32_store8(vm, 0, l95, 0u32, l91)?;
                                    ops::i32_store(vm, 0, l95, 4u32, l94)?;
                                    s_i32_0 = l95;
                                } else {
                                    l96 = 0i32;
                                    l97 = 0i32;
                                    l98 = 0i32;
                                    l99 = 0i32;
                                    l100 = 0i32;
                                    l101 = 0i32;
                                    l102 = 0i32;
                                    l103 = 0i64;
                                    l104 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i64_store(vm, 0, l105, 0u32, l103)?;
                                    ops::i64_store(vm, 0, l105, 8u32, l104)?;
                                    l106 = l105;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                    l107 = s_i32_0;
                                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                                    ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                                    l108 = l107;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                    l109 = s_i32_0;
                                    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                                    ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                                    l110 = l109;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                    l111 = s_i32_0;
                                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                                    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                                    l112 = l111;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                    l113 = s_i32_0;
                                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                    l114 = l113;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                    l115 = s_i32_0;
                                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                                    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                                    l116 = l115;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                    l117 = s_i32_0;
                                    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                                    ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                                    l118 = l117;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                    l119 = s_i32_0;
                                    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                                    ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                                    l120 = l119;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                    l121 = s_i32_0;
                                    ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                                    ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                                    l122 = l121;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 44i32, host)?;
                                    l123 = s_i32_0;
                                    ops::i32_store8(vm, 0, l123, 0u32, l97)?;
                                    ops::i32_store8(vm, 0, l123, 1u32, l98)?;
                                    ops::i32_store8(vm, 0, l123, 2u32, l99)?;
                                    ops::i32_store8(vm, 0, l123, 3u32, l100)?;
                                    ops::i32_store8(vm, 0, l123, 4u32, l101)?;
                                    ops::i32_store8(vm, 0, l123, 5u32, l102)?;
                                    ops::i32_store(vm, 0, l123, 8u32, l106)?;
                                    ops::i32_store(vm, 0, l123, 12u32, l108)?;
                                    ops::i32_store(vm, 0, l123, 16u32, l110)?;
                                    ops::i32_store(vm, 0, l123, 20u32, l112)?;
                                    ops::i32_store(vm, 0, l123, 24u32, l114)?;
                                    ops::i32_store(vm, 0, l123, 28u32, l116)?;
                                    ops::i32_store(vm, 0, l123, 32u32, l118)?;
                                    ops::i32_store(vm, 0, l123, 36u32, l120)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l123, 40u32, l122)?;
                                    l124 = l123;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                    l125 = s_i32_0;
                                    ops::i32_store8(vm, 0, l125, 0u32, l96)?;
                                    ops::i32_store(vm, 0, l125, 4u32, l124)?;
                                    s_i32_0 = l125;
                                }
                            }
                            l126 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l126, 4u32)?;
                                    l127 = s_i32_0;
                                    s_i32_0 = l127;
                                } else {
                                    break 'blk_13;
                                }
                            }
                            l128 = s_i32_0;
                            l129 = l18;
                            l130 = l82;
                            l131 = l130;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l129, host)?;
                            l132 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l131, l132, host)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    l133 = 1i32;
                                    l134 = l129;
                                    l135 = l130;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l134, l135, host)?;
                                    l136 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                    l137 = s_i32_0;
                                    ops::i32_store8(vm, 0, l137, 0u32, l133)?;
                                    ops::i32_store(vm, 0, l137, 4u32, l136)?;
                                    s_i32_0 = l137;
                                } else {
                                    l138 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                    l139 = s_i32_0;
                                    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                                    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                                    l140 = l139;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                    l141 = s_i32_0;
                                    ops::i32_store8(vm, 0, l141, 0u32, l138)?;
                                    ops::i32_store(vm, 0, l141, 4u32, l140)?;
                                    s_i32_0 = l141;
                                }
                            }
                            l142 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l142, 0u32)?;
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l142, 4u32)?;
                                    l143 = s_i32_0;
                                    s_i32_0 = l143;
                                } else {
                                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
                                }
                            }
                            l144 = s_i32_0;
                            l145 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l128, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                    'blk_21: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l64, 12u32)?;
                                            l146 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l128, 12u32)?;
                                            l147 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l146, l147, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    l145 = 1i32;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l145, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l64, 20u32)?;
                                    l148 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l128, 12u32)?;
                                    l149 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l148, l149, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                                    'blk_25: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l128, 0u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                            'blk_26: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l150 = l0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l128, 12u32)?;
                                                    l151 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l150, l151, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                }
                                            }
                                        }
                                    }
                                    'blk_27: {
                                        if s_i32_0 != 0 {
                                            l145 = 1i32;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l145, host)?;
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l64, 32u32)?;
                                    l152 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l152, 0u32)?;
                                    l153 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l152, 4u32)?;
                                    l154 = s_i32_0;
                                    l155 = 0i32;
                                    'blk_29: {
                                        'blk_30: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l155, l154) != 0 {
                                                break 'blk_29;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l153, ops::i32_mul(l155, 4i32)), 0u32)?;
                                            l156 = s_i32_0;
                                            'blk_31: {
                                                l157 = l80;
                                                l158 = l156;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l157, l158, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                'blk_32: {
                                                    if s_i32_0 != 0 {
                                                        l159 = l144;
                                                        l160 = l156;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l159, l160, host)?;
                                                    } else {
                                                        s_i32_0 = 0i32;
                                                    }
                                                }
                                                'blk_33: {
                                                    if s_i32_0 != 0 {
                                                        l145 = 1i32;
                                                        break 'blk_29;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l155 = ops::i32_add(l155, 1i32);
                                            continue 'blk_30;
                                            break 'blk_30;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_34: {
                                if l145 != 0 {
                                    l161 = l81;
                                    l162 = l82;
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 17usize, l161, l162, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l163 = l82;
                    l164 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 18usize, l163, l164, host)?;
                    l82 = s_i64_0;
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            l165 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l81, host)?;
            l166 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l165, l166, host)?;
            l167 = l20;
            l168 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 18usize, l167, l168, host)?;
            l20 = s_i64_0;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l19, host)?;
    l169 = s_i32_0;
    return Ok(l169);
    }

    #[inline(never)]
    pub fn f_aa45b5c014ac_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l4));
        } else {
        }
    }
    l5 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
        } else {
        }
    }
    l9 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l10 = s_i32_0;
    let __t0 = l10;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
    }

    #[inline(never)]
    pub fn f_aa45b5c014ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_aa45b5c014ac_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c28e0e7d022d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                'blk_4: {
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
    pub fn f_757b7335fd39(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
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
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l2;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l2;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l7, l8, host)?;
            l9 = s_i32_0;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l10, host)?;
            l11 = s_i32_0;
            l12 = l11;
            l13 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l14 = l2;
                    l15 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l14, l15, host)?;
                    l2 = s_i64_0;
                    l16 = l2;
                    l17 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l16, l17, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l2 = l1;
                        } else {
                        }
                    }
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            l18 = l11;
            l19 = 246i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, l19, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l20 = l11;
                    l21 = 247i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, l21, host)?;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l22 = l11;
                    l23 = 249i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l22, l23, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l24 = l11;
                            l25 = 250i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l24, l25, host)?;
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l26 = l0;
                    l27 = l2;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l26, l27, host)?;
                    l2 = s_i64_0;
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            l28 = l11;
            l29 = 203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l28, l29, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l30 = l2;
                    l31 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l30, l31, host)?;
                    l2 = s_i64_0;
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            l32 = l2;
                            l33 = l1;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l32, l33, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_10;
                            }
                            l34 = l0;
                            l35 = l2;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l36 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l34, l35, l36, host)?;
                            l37 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l37, host)?;
                            l38 = s_i32_0;
                            l39 = 204i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l38, l39, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l40 = l2;
                                    l41 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l40, l41, host)?;
                                    l2 = s_i64_0;
                                    break 'blk_10;
                                } else {
                                }
                            }
                            l42 = l2;
                            l43 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l42, l43, host)?;
                            l2 = s_i64_0;
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            l44 = l11;
            l45 = 270i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l44, l45, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l46 = l0;
                    l47 = l2;
                    l48 = 1114382i64;
                    l49 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i64_store(vm, 0, l50, 0u32, l48)?;
                    ops::i64_store(vm, 0, l50, 8u32, l49)?;
                    l51 = l50;
                    l52 = 1114383i64;
                    l53 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 10usize, l46, l47, l51, l55, host)?;
                    l2 = s_i64_0;
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            l56 = l11;
            l57 = 260i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l56, l57, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l58 = l0;
                    l59 = l2;
                    l60 = 1114372i64;
                    l61 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i64_store(vm, 0, l62, 0u32, l60)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    l63 = l62;
                    l64 = 1114373i64;
                    l65 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i64_store(vm, 0, l66, 0u32, l64)?;
                    ops::i64_store(vm, 0, l66, 8u32, l65)?;
                    l67 = l66;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 10usize, l58, l59, l63, l67, host)?;
                    l2 = s_i64_0;
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            l68 = l11;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l69 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l68, l69, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l70 = l11;
                    l71 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l70, l71, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l72 = 1i32;
                            return Ok(l72);
                        } else {
                        }
                    }
                    l73 = l11;
                    l74 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l73, l74, host)?;
                    l3 = s_i32_0;
                    l75 = l2;
                    l76 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l75, l76, host)?;
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            l77 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l77, host)?;
            l78 = s_i32_0;
            l79 = l78;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l80 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l79, l80, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l81 = l78;
                    l82 = l3;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l81, l82, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l83 = 1i32;
                    return Ok(l83);
                } else {
                }
            }
            l3 = 0i32;
            l84 = l2;
            l85 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l84, l85, host)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l86 = 0i32;
    return Ok(l86);
    }

    #[inline(never)]
    pub fn f_f9a7a98b2720(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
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
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l157 = s_i32_0;
                                                            ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
                                                            ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
                                                            l158 = l157;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                            l159 = s_i32_0;
                                                            ops::i32_store(vm, 0, l159, 0u32, l150)?;
                                                            ops::i32_store(vm, 0, l159, 4u32, l151)?;
                                                            ops::i32_store(vm, 0, l159, 8u32, l152)?;
                                                            ops::i32_store(vm, 0, l159, 12u32, l153)?;
                                                            ops::i32_store8(vm, 0, l159, 16u32, l154)?;
                                                            ops::i32_store8(vm, 0, l159, 17u32, l155)?;
                                                            ops::i32_store8(vm, 0, l159, 18u32, l156)?;
                                                            ops::i32_store(vm, 0, l159, 20u32, l158)?;
                                                            l160 = l159;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l149, l160, host)?;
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
    l161 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 16usize, l161, host)?;
    l162 = s_i64_0;
    l163 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 25usize, l162, l163, host)?;
    'blk_28: {
        if s_i32_0 != 0 {
            l164 = l3;
            l165 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l166 = s_i32_0;
            ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
            ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
            l167 = l166;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l168 = s_i32_0;
            ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
            ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
            l169 = l168;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l170 = s_i32_0;
            ops::i32_store(vm, 0, l170, 0u32, l164)?;
            ops::i32_store8(vm, 0, l170, 4u32, l165)?;
            ops::i32_store(vm, 0, l170, 8u32, l167)?;
            ops::i32_store(vm, 0, l170, 12u32, l169)?;
            l171 = l170;
            return Ok(l171);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 16usize, l161, host)?;
    l172 = s_i64_0;
    l173 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 26usize, l172, l173, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 16usize, l161, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
            l174 = s_i32_0;
            l175 = l161;
            s_i32_0 = ops::i32_load(vm, 0, l175, 0u32)?;
            l176 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l175, 4u32)?;
            l177 = s_i32_0;
            l178 = 0i32;
            'blk_30: {
                'blk_31: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l178, l177) != 0 {
                        break 'blk_30;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l176, ops::i32_mul(l178, 4i32)), 0u32)?;
                    l179 = s_i32_0;
                    'blk_32: {
                        l180 = l3;
                        s_i32_0 = ops::i32_load(vm, 0, l179, 0u32)?;
                        l181 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l180, l181, host)?;
                        l182 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l182, 0u32)?;
                        l3 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l182, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        'blk_33: {
                            if s_i32_0 != 0 {
                                l183 = l3;
                                l184 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l185 = s_i32_0;
                                ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
                                ops::i32_store(vm, 0, l185, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l185, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
                                l186 = l185;
                                s_i32_0 = ops::i32_load(vm, 0, l182, 8u32)?;
                                l187 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l188 = s_i32_0;
                                ops::i32_store(vm, 0, l188, 0u32, l183)?;
                                ops::i32_store8(vm, 0, l188, 4u32, l184)?;
                                ops::i32_store(vm, 0, l188, 8u32, l186)?;
                                ops::i32_store(vm, 0, l188, 12u32, l187)?;
                                l189 = l188;
                                return Ok(l189);
                            } else {
                            }
                        }
                        l190 = l174;
                        l191 = l179;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l182, 5u32)?;
                        l192 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                        l193 = s_i32_0;
                        vm.memory_copy(0, 0, l193, l191, 24i32, host)?;
                        ops::i32_store8(vm, 0, l193, 16u32, l192)?;
                        l194 = l193;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l190, l194, host)?;
                    }
                    l178 = ops::i32_add(l178, 1i32);
                    continue 'blk_31;
                    break 'blk_31;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l174, host)?;
            l195 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, l195, host)?;
            l161 = s_i32_0;
        } else {
        }
    }
    l196 = l161;
    s_i32_0 = ops::i32_load(vm, 0, l196, 0u32)?;
    l197 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l196, 4u32)?;
    l198 = s_i32_0;
    l199 = 0i32;
    'blk_34: {
        'blk_35: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l199, l198) != 0 {
                break 'blk_34;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l197, ops::i32_mul(l199, 4i32)), 0u32)?;
            l200 = s_i32_0;
            'blk_36: {
                l201 = l3;
                l202 = l200;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l201, l202, host)?;
                l203 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l203, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l203, 4u32)?;
                l204 = s_i32_0;
                l205 = 2i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l204, l205, host)?;
                'blk_37: {
                    if s_i32_0 != 0 {
                        l206 = l3;
                        l207 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l208 = s_i32_0;
                        ops::i32_store(vm, 0, l208, 0u32, ops::i32_add(l208, 16i32))?;
                        ops::i32_store(vm, 0, l208, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l208, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l208, 12u32, 1i32)?;
                        l209 = l208;
                        s_i32_0 = ops::i32_load(vm, 0, l203, 12u32)?;
                        l210 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l211 = s_i32_0;
                        ops::i32_store(vm, 0, l211, 0u32, l206)?;
                        ops::i32_store8(vm, 0, l211, 4u32, l207)?;
                        ops::i32_store(vm, 0, l211, 8u32, l209)?;
                        ops::i32_store(vm, 0, l211, 12u32, l210)?;
                        l212 = l211;
                        return Ok(l212);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l203, 4u32)?;
                l213 = s_i32_0;
                l214 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l213, l214, host)?;
                'blk_38: {
                    if s_i32_0 != 0 {
                        l215 = l3;
                        l216 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l203, 8u32)?;
                        l217 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                        l218 = s_i32_0;
                        ops::i32_store(vm, 0, l218, 0u32, ops::i32_add(l218, 16i32))?;
                        ops::i32_store(vm, 0, l218, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l218, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l218, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l218, 16u32, l217)?;
                        l219 = l218;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l220 = s_i32_0;
                        ops::i32_store(vm, 0, l220, 0u32, ops::i32_add(l220, 16i32))?;
                        ops::i32_store(vm, 0, l220, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l220, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l220, 12u32, 1i32)?;
                        l221 = l220;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l222 = s_i32_0;
                        ops::i32_store(vm, 0, l222, 0u32, l215)?;
                        ops::i32_store8(vm, 0, l222, 4u32, l216)?;
                        ops::i32_store(vm, 0, l222, 8u32, l219)?;
                        ops::i32_store(vm, 0, l222, 12u32, l221)?;
                        l223 = l222;
                        return Ok(l223);
                    } else {
                    }
                }
            }
            l199 = ops::i32_add(l199, 1i32);
            continue 'blk_35;
            break 'blk_35;
        }
    }
    l224 = l3;
    l225 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l226 = s_i32_0;
    ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
    ops::i32_store(vm, 0, l226, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l226, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
    l227 = l226;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l228 = s_i32_0;
    ops::i32_store(vm, 0, l228, 0u32, ops::i32_add(l228, 16i32))?;
    ops::i32_store(vm, 0, l228, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l228, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l228, 12u32, 1i32)?;
    l229 = l228;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l230 = s_i32_0;
    ops::i32_store(vm, 0, l230, 0u32, l224)?;
    ops::i32_store8(vm, 0, l230, 4u32, l225)?;
    ops::i32_store(vm, 0, l230, 8u32, l227)?;
    ops::i32_store(vm, 0, l230, 12u32, l229)?;
    l231 = l230;
    return Ok(l231);
    }

    #[inline(never)]
    pub fn f_a294f40fa218(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
            l4 = 1928i32;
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
    pub fn f_378ecb64168d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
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
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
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
                                }
                            }
                        }
                    }
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l23 = l3;
                    l24 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l23, l24, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l25 = l14;
            l26 = 262i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l27 = l0;
                    l28 = l3;
                    l29 = 1114374i64;
                    l30 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    l33 = 1114375i64;
                    l34 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l27, l28, l32, l36, host)?;
                    l3 = s_i64_0;
                    l37 = l4;
                    l38 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l37, l38, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l39 = l14;
            l40 = 2672i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l39, l40, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l41 = l0;
                    l42 = l3;
                    l43 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l42, l43, host)?;
                    l44 = s_i64_0;
                    l45 = 1114422i64;
                    l46 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                    l48 = l47;
                    l49 = 1114423i64;
                    l50 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l41, l44, l48, l52, host)?;
                    l3 = s_i64_0;
                    l53 = l4;
                    l54 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l53, l54, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l55 = l14;
            l56 = 2673i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l55, l56, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l57 = l14;
                    l58 = 2679i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l57, l58, host)?;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l59 = l3;
                    l60 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l59, l60, host)?;
                    l3 = s_i64_0;
                    l61 = l3;
                    l62 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l61, l62, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l63 = l0;
                            l64 = l3;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l65 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l63, l64, l65, host)?;
                            l66 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l66, host)?;
                            l67 = s_i32_0;
                            l68 = 270i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l67, l68, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    l69 = l0;
                                    l70 = l3;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l69, l70, host)?;
                                    l71 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l71, 8u32)?;
                                    vm.deduct_1(host)?;
                                    l3 = s_i64_0;
                                } else {
                                    l72 = l0;
                                    l73 = l3;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l72, l73, host)?;
                                    l74 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
                                    vm.deduct_1(host)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                                            l75 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l75, 8u32)?;
                                            l3 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                    l76 = l4;
                    l77 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l76, l77, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l78 = l3;
            l79 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l78, l79, host)?;
            l3 = s_i64_0;
            l80 = l4;
            l81 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l80, l81, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l82 = l3;
    return Ok(l82);
    }

    #[inline(never)]
    pub fn f_858d8dde2c96(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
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
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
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
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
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
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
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
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i64 = 0i64;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i64 = 0i64;
    let mut l192: i64 = 0i64;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i64 = 0i64;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i64 = 0i64;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i64 = 0i64;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
    let mut l226: i64 = 0i64;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i64 = 0i64;
    let mut l230: i64 = 0i64;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i64 = 0i64;
    let mut l234: i32 = 0i32;
    let mut l235: i64 = 0i64;
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i64 = 0i64;
    let mut l239: i32 = 0i32;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    l5 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l4, l5, host)?;
    l3 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l6 = l3;
            l7 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l8 = l0;
            l9 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l8, l9, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
            l12 = s_i32_0;
            l13 = l12;
            l14 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, l14, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l15 = l3;
                    l16 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l15, l16, host)?;
                    l3 = s_i64_0;
                    l17 = l3;
                    l18 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l17, l18, host)?;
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
                    l28 = l3;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l27, l28, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l29 = l12;
            l30 = 270i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l29, l30, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l31 = l0;
                    l32 = l3;
                    l33 = 1114382i64;
                    l34 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    l37 = 1114383i64;
                    l38 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i64_store(vm, 0, l39, 0u32, l37)?;
                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                    l40 = l39;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l31, l32, l36, l40, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l41 = l12;
            l42 = 260i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l41, l42, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l43 = l0;
                    l44 = l3;
                    l45 = 1114372i64;
                    l46 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                    l48 = l47;
                    l49 = 1114373i64;
                    l50 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l43, l44, l48, l52, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l53 = l12;
            l54 = 203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l53, l54, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l55 = l3;
                    l56 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l55, l56, host)?;
                    l3 = s_i64_0;
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            l57 = l3;
                            l58 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l57, l58, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_12;
                            }
                            l59 = l0;
                            l60 = l3;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l61 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l59, l60, l61, host)?;
                            l62 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l62, host)?;
                            l63 = s_i32_0;
                            l64 = l3;
                            l65 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l64, l65, host)?;
                            l3 = s_i64_0;
                            l66 = l63;
                            l67 = 204i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l66, l67, host)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    break 'blk_12;
                                } else {
                                }
                            }
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l68 = l12;
            l69 = 2203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l68, l69, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l71 = l3;
                    l72 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l71, l72, host)?;
                    l70 = s_i64_0;
                    l73 = l0;
                    l74 = l70;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l73, l74, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                            l76 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l76, 8u32)?;
                            l70 = s_i64_0;
                        } else {
                        }
                    }
                    l77 = l0;
                    l78 = l70;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l77, l78, host)?;
                    l79 = s_i64_0;
                    l80 = l79;
                    l81 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l80, l81, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            vm.deduct_1(host)?;
                            s_i64_0 = l79;
                        } else {
                            vm.deduct_1(host)?;
                            s_i64_0 = l2;
                        }
                    }
                    l82 = s_i64_0;
                    l83 = l0;
                    l84 = l70;
                    l85 = l82;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l83, l84, l85, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l86 = 1i32;
                            return Ok(l86);
                        } else {
                        }
                    }
                    l70 = l79;
                    l87 = l70;
                    l88 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l87, l88, host)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            l89 = l0;
                            l90 = l70;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l91 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l89, l90, l91, host)?;
                            l92 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l92, host)?;
                            l93 = s_i32_0;
                            l94 = 270i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l93, l94, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l95 = l0;
                            l96 = l70;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l95, l96, host)?;
                            l97 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l97, 8u32)?;
                            l70 = s_i64_0;
                        } else {
                        }
                    }
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            l98 = l70;
                            l99 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l98, l99, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_21;
                            }
                            l100 = l0;
                            l101 = l70;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l100, l101, host)?;
                            l70 = s_i64_0;
                            l102 = l70;
                            l103 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l102, l103, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l104 = l0;
                                    l105 = l70;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l106 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l104, l105, l106, host)?;
                                    l107 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l107, host)?;
                                    l108 = s_i32_0;
                                    l109 = 2205i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l108, l109, host)?;
                                }
                            }
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    break 'blk_21;
                                } else {
                                }
                            }
                            l110 = l70;
                            l111 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l110, l111, host)?;
                            l70 = s_i64_0;
                            l112 = l0;
                            l113 = l70;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l112, l113, host)?;
                            l114 = s_i64_0;
                            l115 = l114;
                            l116 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l115, l116, host)?;
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l114;
                                } else {
                                    s_i64_0 = l2;
                                }
                            }
                            l117 = s_i64_0;
                            l118 = l0;
                            l119 = l70;
                            l120 = l117;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l118, l119, l120, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l121 = 1i32;
                                    return Ok(l121);
                                } else {
                                }
                            }
                            l70 = l114;
                            l122 = l70;
                            l123 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l122, l123, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l124 = l0;
                                    l125 = l70;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l126 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l124, l125, l126, host)?;
                                    l127 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l127, host)?;
                                    l128 = s_i32_0;
                                    l129 = 270i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l128, l129, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    l130 = l0;
                                    l131 = l70;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l130, l131, host)?;
                                    l132 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l132, 8u32)?;
                                    l70 = s_i64_0;
                                } else {
                                }
                            }
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    l133 = l0;
                    l134 = l3;
                    l135 = 1116315i64;
                    l136 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l137 = s_i32_0;
                    ops::i64_store(vm, 0, l137, 0u32, l135)?;
                    ops::i64_store(vm, 0, l137, 8u32, l136)?;
                    l138 = l137;
                    l139 = 1116316i64;
                    l140 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l141 = s_i32_0;
                    ops::i64_store(vm, 0, l141, 0u32, l139)?;
                    ops::i64_store(vm, 0, l141, 8u32, l140)?;
                    l142 = l141;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l133, l134, l138, l142, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l143 = l12;
            l144 = 2199i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l143, l144, host)?;
            'blk_29: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l145 = l12;
                    l146 = 2200i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l145, l146, host)?;
                }
            }
            'blk_30: {
                if s_i32_0 != 0 {
                    l148 = l3;
                    l149 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l148, l149, host)?;
                    l147 = s_i64_0;
                    l150 = l0;
                    l151 = l147;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l150, l151, host)?;
                    l152 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l152, 0u32)?;
                    'blk_31: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l152, 4u32)?;
                            l153 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l153, 8u32)?;
                            l147 = s_i64_0;
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    l154 = l0;
                    l155 = l147;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l154, l155, host)?;
                    l156 = s_i64_0;
                    l157 = l156;
                    l158 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l157, l158, host)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l156;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l159 = s_i64_0;
                    l160 = l0;
                    l161 = l147;
                    l162 = l159;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l160, l161, l162, host)?;
                    'blk_33: {
                        if s_i32_0 != 0 {
                            l163 = 1i32;
                            return Ok(l163);
                        } else {
                        }
                    }
                    l3 = l156;
                    continue 'blk_2;
                } else {
                }
            }
            l164 = l12;
            l165 = 2223i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l164, l165, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    l167 = l3;
                    l168 = 3i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l167, l168, host)?;
                    l166 = s_i64_0;
                    l169 = l0;
                    l170 = l166;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l169, l170, host)?;
                    l171 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l171, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l171, 4u32)?;
                            l172 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l172, 8u32)?;
                            l166 = s_i64_0;
                        } else {
                        }
                    }
                    l173 = l0;
                    l174 = l166;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l173, l174, host)?;
                    l175 = s_i64_0;
                    l176 = l175;
                    l177 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l176, l177, host)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l175;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l178 = s_i64_0;
                    l179 = l0;
                    l180 = l166;
                    l181 = l178;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l179, l180, l181, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            l182 = 1i32;
                            return Ok(l182);
                        } else {
                        }
                    }
                    l3 = l175;
                    continue 'blk_2;
                } else {
                }
            }
            l183 = l12;
            l184 = 2217i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l183, l184, host)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    l185 = l0;
                    l186 = l3;
                    l187 = 1116329i64;
                    l188 = 0i64;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l189 = s_i32_0;
                    ops::i64_store(vm, 0, l189, 0u32, l187)?;
                    ops::i64_store(vm, 0, l189, 8u32, l188)?;
                    l190 = l189;
                    l191 = 1116330i64;
                    l192 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l193 = s_i32_0;
                    ops::i64_store(vm, 0, l193, 0u32, l191)?;
                    ops::i64_store(vm, 0, l193, 8u32, l192)?;
                    l194 = l193;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l185, l186, l190, l194, host)?;
                    l195 = s_i64_0;
                    l196 = l0;
                    l197 = l3;
                    l198 = l195;
                    l199 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l198, l199, host)?;
                    'blk_39: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l195;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l200 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l196, l197, l200, host)?;
                    'blk_40: {
                        if s_i32_0 != 0 {
                            l201 = 1i32;
                            return Ok(l201);
                        } else {
                        }
                    }
                    l3 = l195;
                    continue 'blk_2;
                } else {
                }
            }
            l202 = l12;
            l203 = 2224i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l202, l203, host)?;
            'blk_41: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l204 = l0;
                    l205 = l3;
                    l206 = 1116336i64;
                    l207 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l208 = s_i32_0;
                    ops::i64_store(vm, 0, l208, 0u32, l206)?;
                    ops::i64_store(vm, 0, l208, 8u32, l207)?;
                    l209 = l208;
                    l210 = 1116337i64;
                    l211 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l212 = s_i32_0;
                    ops::i64_store(vm, 0, l212, 0u32, l210)?;
                    ops::i64_store(vm, 0, l212, 8u32, l211)?;
                    l213 = l212;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l204, l205, l209, l213, host)?;
                    l214 = s_i64_0;
                    l215 = l0;
                    l216 = l3;
                    l217 = l214;
                    l218 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l217, l218, host)?;
                    'blk_42: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l214;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l219 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l215, l216, l219, host)?;
                    'blk_43: {
                        if s_i32_0 != 0 {
                            l220 = 1i32;
                            return Ok(l220);
                        } else {
                        }
                    }
                    l3 = l214;
                    continue 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            l221 = l12;
            l222 = 2230i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l221, l222, host)?;
            'blk_44: {
                if s_i32_0 != 0 {
                    l223 = l0;
                    l224 = l3;
                    l225 = 1116342i64;
                    l226 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l227 = s_i32_0;
                    ops::i64_store(vm, 0, l227, 0u32, l225)?;
                    ops::i64_store(vm, 0, l227, 8u32, l226)?;
                    l228 = l227;
                    l229 = 1116343i64;
                    l230 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l231 = s_i32_0;
                    ops::i64_store(vm, 0, l231, 0u32, l229)?;
                    ops::i64_store(vm, 0, l231, 8u32, l230)?;
                    l232 = l231;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l223, l224, l228, l232, host)?;
                    l233 = s_i64_0;
                    l234 = l0;
                    l235 = l3;
                    l236 = l233;
                    l237 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l236, l237, host)?;
                    'blk_45: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l233;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l238 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l234, l235, l238, host)?;
                    'blk_46: {
                        if s_i32_0 != 0 {
                            l239 = 1i32;
                            return Ok(l239);
                        } else {
                        }
                    }
                    l3 = l233;
                    continue 'blk_2;
                } else {
                }
            }
            l240 = l3;
            l241 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l240, l241, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l242 = 0i32;
    return Ok(l242);
    }

    #[inline(never)]
    pub fn f_37f0cebc4b71(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    return Ok(());
    }

    #[inline(never)]
    pub fn f_c675129cb49a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_3c736a285f03(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 256i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = 256i64;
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
    pub fn f_128e7a110311(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 5i64;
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
    l26 = 3i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            l27 = l26;
            l28 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l27, l28, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_5;
            }
            l29 = l0;
            l30 = l26;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l29, l30, l31, host)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l32, host)?;
            l33 = s_i32_0;
            l34 = l33;
            l35 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l34, l35, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l36 = l26;
                    l37 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l36, l37, host)?;
                    l26 = s_i64_0;
                    l38 = l26;
                    l39 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l38, l39, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l40 = 0i32;
                            return Ok(l40);
                        } else {
                        }
                    }
                    continue 'blk_6;
                } else {
                }
            }
            l41 = l33;
            l42 = 261i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l41, l42, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l43 = l26;
                    l44 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l43, l44, host)?;
                    l45 = s_i64_0;
                    l46 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l45, l46, host)?;
                    l47 = s_i32_0;
                    return Ok(l47);
                } else {
                }
            }
            l48 = l26;
            l49 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l48, l49, host)?;
            l26 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l50 = 0i32;
    return Ok(l50);
    }

    #[inline(never)]
    pub fn f_d8783e405e70(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l4 = 255i64;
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
    pub fn f_ed54f7825cd0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l5 = 255i64;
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 256i64, host)?;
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
    pub fn f_f68940b61c82(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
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
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    l5 = l2;
    l6 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l0;
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l7)?;
            ops::i32_store8(vm, 0, l14, 4u32, l8)?;
            ops::i32_store8(vm, 0, l14, 5u32, l9)?;
            ops::i32_store(vm, 0, l14, 8u32, l11)?;
            ops::i32_store(vm, 0, l14, 12u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = l2;
    l17 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l17, host)?;
    l18 = s_i32_0;
    l19 = l0;
    l20 = 1114723i64;
    l21 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    l23 = l22;
    l24 = 1114683i64;
    l25 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    l28 = 1114726i64;
    l29 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i64_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l32, 16u32, l23)?;
    ops::i32_store(vm, 0, l32, 20u32, l27)?;
    ops::i32_store(vm, 0, l32, 24u32, l31)?;
    l33 = l32;
    l34 = l33;
    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
    l36 = s_i32_0;
    l37 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l37, l36) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l35, ops::i32_mul(l37, 4i32)), 0u32)?;
            l38 = s_i32_0;
            'blk_4: {
                l39 = l19;
                l40 = l1;
                l41 = l38;
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l39, l40, l41, host)?;
                l42 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                l19 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l43 = l19;
                        l44 = 2i32;
                        l45 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l42, 12u32)?;
                        l46 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l47 = s_i32_0;
                        ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                        ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                        l48 = l47;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l49 = s_i32_0;
                        ops::i32_store(vm, 0, l49, 0u32, l43)?;
                        ops::i32_store8(vm, 0, l49, 4u32, l44)?;
                        ops::i32_store8(vm, 0, l49, 5u32, l45)?;
                        ops::i32_store(vm, 0, l49, 8u32, l46)?;
                        ops::i32_store(vm, 0, l49, 12u32, l48)?;
                        l50 = l49;
                        return Ok(l50);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
                l51 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
                l52 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                l53 = s_i32_0;
                l54 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l54, l53) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l52, ops::i32_mul(l54, 4i32)), 0u32)?;
                        l55 = s_i32_0;
                        'blk_8: {
                            l56 = l19;
                            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                            l57 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l56, l57, host)?;
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                            l19 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l59 = l19;
                                    l60 = 2i32;
                                    l61 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
                                    l62 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l63 = s_i32_0;
                                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                    l64 = l63;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l65 = s_i32_0;
                                    ops::i32_store(vm, 0, l65, 0u32, l59)?;
                                    ops::i32_store8(vm, 0, l65, 4u32, l60)?;
                                    ops::i32_store8(vm, 0, l65, 5u32, l61)?;
                                    ops::i32_store(vm, 0, l65, 8u32, l62)?;
                                    ops::i32_store(vm, 0, l65, 12u32, l64)?;
                                    l66 = l65;
                                    return Ok(l66);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 5u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                                    l67 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l67, host)?;
                                    l68 = s_i32_0;
                                    l69 = l68;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l69, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l70 = l19;
                                            l71 = l68;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l70, l71, host)?;
                                            l72 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l72, 0u32)?;
                                            l19 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 4u32)?;
                                            l73 = s_i32_0;
                                            l74 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l73, l74, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    l75 = l19;
                                                    l76 = 2i32;
                                                    l77 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l72, 12u32)?;
                                                    l78 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l79 = s_i32_0;
                                                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                                    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                                    l80 = l79;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l81 = s_i32_0;
                                                    ops::i32_store(vm, 0, l81, 0u32, l75)?;
                                                    ops::i32_store8(vm, 0, l81, 4u32, l76)?;
                                                    ops::i32_store8(vm, 0, l81, 5u32, l77)?;
                                                    ops::i32_store(vm, 0, l81, 8u32, l78)?;
                                                    ops::i32_store(vm, 0, l81, 12u32, l80)?;
                                                    l82 = l81;
                                                    return Ok(l82);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 4u32)?;
                                            l83 = s_i32_0;
                                            l84 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l83, l84, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l72, 8u32)?;
                                                    l85 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l72, 5u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            l86 = l85;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l86, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            l87 = l19;
                                                            l88 = 1i32;
                                                            l89 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l90 = s_i32_0;
                                                            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                                                            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                                                            l91 = l90;
                                                            l92 = l85;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l93 = s_i32_0;
                                                            ops::i32_store(vm, 0, l93, 0u32, l87)?;
                                                            ops::i32_store8(vm, 0, l93, 4u32, l88)?;
                                                            ops::i32_store8(vm, 0, l93, 5u32, l89)?;
                                                            ops::i32_store(vm, 0, l93, 8u32, l91)?;
                                                            ops::i32_store(vm, 0, l93, 12u32, l92)?;
                                                            l94 = l93;
                                                            return Ok(l94);
                                                        } else {
                                                        }
                                                    }
                                                    l95 = l85;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l95, host)?;
                                                    l96 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l96, 0u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            l97 = l19;
                                                            l98 = 2i32;
                                                            l99 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 46i32, host)?;
                                                            l100 = s_i32_0;
                                                            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store(vm, 0, l100, 4u32, 30i32)?;
                                                            ops::i32_store(vm, 0, l100, 8u32, 30i32)?;
                                                            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                                                            ops::i64_store(vm, 0, l100, 16u32, 7308623593077498189i64)?;
                                                            ops::i64_store(vm, 0, l100, 24u32, 3691035384780955748i64)?;
                                                            ops::i64_store(vm, 0, l100, 32u32, 8079569213543292985i64)?;
                                                            ops::i32_store8(vm, 0, l100, 40u32, 97i32)?;
                                                            ops::i32_store8(vm, 0, l100, 41u32, 121i32)?;
                                                            ops::i32_store8(vm, 0, l100, 42u32, 108i32)?;
                                                            ops::i32_store8(vm, 0, l100, 43u32, 111i32)?;
                                                            ops::i32_store8(vm, 0, l100, 44u32, 97i32)?;
                                                            ops::i32_store8(vm, 0, l100, 45u32, 100i32)?;
                                                            l101 = l100;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l101, host)?;
                                                            l102 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l103 = s_i32_0;
                                                            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                                                            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                                                            l104 = l103;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l105 = s_i32_0;
                                                            ops::i32_store(vm, 0, l105, 0u32, l97)?;
                                                            ops::i32_store8(vm, 0, l105, 4u32, l98)?;
                                                            ops::i32_store8(vm, 0, l105, 5u32, l99)?;
                                                            ops::i32_store(vm, 0, l105, 8u32, l102)?;
                                                            ops::i32_store(vm, 0, l105, 12u32, l104)?;
                                                            l106 = l105;
                                                            return Ok(l106);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                                                    l107 = s_i32_0;
                                                    l108 = l107;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l108, host)?;
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            l109 = l19;
                                                            l110 = 1i32;
                                                            l111 = 0i32;
                                                            vm.deduct_1(host)?;
                                                            l112 = l107;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l113 = s_i32_0;
                                                            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                                            ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                                            l114 = l113;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l115 = s_i32_0;
                                                            ops::i32_store(vm, 0, l115, 0u32, l109)?;
                                                            ops::i32_store8(vm, 0, l115, 4u32, l110)?;
                                                            ops::i32_store8(vm, 0, l115, 5u32, l111)?;
                                                            ops::i32_store(vm, 0, l115, 8u32, l112)?;
                                                            ops::i32_store(vm, 0, l115, 12u32, l114)?;
                                                            l116 = l115;
                                                            return Ok(l116);
                                                        } else {
                                                        }
                                                    }
                                                    l117 = l19;
                                                    l118 = l107;
                                                    l119 = l68;
                                                    vm.deduct_1(host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                                    l120 = s_i32_0;
                                                    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                                                    ops::i32_store(vm, 0, l120, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l120, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l120, 16u32, l119)?;
                                                    l121 = l120;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l117, l118, l121, host)?;
                                                    l122 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
                                                    l19 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 4u32)?;
                                                    l123 = s_i32_0;
                                                    l124 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l123, l124, host)?;
                                                    'blk_18: {
                                                        if s_i32_0 != 0 {
                                                            l125 = l19;
                                                            l126 = 2i32;
                                                            l127 = 0i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l122, 8u32)?;
                                                            l128 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l129 = s_i32_0;
                                                            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                                                            ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                                                            l130 = l129;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l131 = s_i32_0;
                                                            ops::i32_store(vm, 0, l131, 0u32, l125)?;
                                                            ops::i32_store8(vm, 0, l131, 4u32, l126)?;
                                                            ops::i32_store8(vm, 0, l131, 5u32, l127)?;
                                                            ops::i32_store(vm, 0, l131, 8u32, l128)?;
                                                            ops::i32_store(vm, 0, l131, 12u32, l130)?;
                                                            l132 = l131;
                                                            return Ok(l132);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 4u32)?;
                                                    l133 = s_i32_0;
                                                    l134 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l133, l134, host)?;
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l122, 8u32)?;
                                                            l135 = s_i32_0;
                                                            l136 = l135;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l136, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                            'blk_20: {
                                                                if s_i32_0 != 0 {
                                                                    l137 = l135;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l137, host)?;
                                                                    'blk_21: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l138 = l135;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l138, host)?;
                                                                            'blk_22: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 19usize, l135, host)?;
                                                                                    l139 = s_i64_0;
                                                                                    l140 = 1i64;
                                                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 20usize, l139, l140, host)?;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_23: {
                                                                if s_i32_0 != 0 {
                                                                    l141 = l135;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l141, host)?;
                                                                    'blk_24: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l142 = l135;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l142, host)?;
                                                                        }
                                                                    }
                                                                    'blk_25: {
                                                                        if s_i32_0 != 0 {
                                                                            l143 = l19;
                                                                            l144 = 1i32;
                                                                            l145 = 0i32;
                                                                            l146 = l135;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l147 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                                                                            ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                                                                            l148 = l147;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l149 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l149, 0u32, l143)?;
                                                                            ops::i32_store8(vm, 0, l149, 4u32, l144)?;
                                                                            ops::i32_store8(vm, 0, l149, 5u32, l145)?;
                                                                            ops::i32_store(vm, 0, l149, 8u32, l146)?;
                                                                            ops::i32_store(vm, 0, l149, 12u32, l148)?;
                                                                            l150 = l149;
                                                                            return Ok(l150);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 19usize, l135, host)?;
                                                                    l151 = s_i64_0;
                                                                    l152 = 1i64;
                                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 20usize, l151, l152, host)?;
                                                                    'blk_26: {
                                                                        if s_i32_0 != 0 {
                                                                            l153 = l135;
                                                                            l154 = 0i64;
                                                                            l155 = 1114112i64;
                                                                            l156 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l157 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l157, 0u32, l155)?;
                                                                            ops::i64_store(vm, 0, l157, 8u32, l156)?;
                                                                            l158 = l157;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l153, l154, l158, host)?;
                                                                            l159 = s_i32_0;
                                                                            l160 = 1114372i64;
                                                                            l161 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l162 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l162, 0u32, l160)?;
                                                                            ops::i64_store(vm, 0, l162, 8u32, l161)?;
                                                                            l163 = l162;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l159, l163, host)?;
                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_27: {
                                                                        if s_i32_0 != 0 {
                                                                            l164 = l135;
                                                                            l165 = 0i64;
                                                                            l166 = 1114112i64;
                                                                            l167 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l168 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l168, 0u32, l166)?;
                                                                            ops::i64_store(vm, 0, l168, 8u32, l167)?;
                                                                            vm.deduct_1(host)?;
                                                                            l169 = l168;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l164, l165, l169, host)?;
                                                                            l170 = s_i32_0;
                                                                            l171 = l19;
                                                                            l172 = l170;
                                                                            l173 = l18;
                                                                            vm.enter_call()?;
                                                                            let __call_res = Self::f_f68940b61c82(vm, dispatch, g_map, c_map, l171, l172, l173, host);
                                                                            vm.exit_call();
                                                                            s_i32_0 = __call_res?;
                                                                            l174 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load(vm, 0, l174, 0u32)?;
                                                                            l19 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l174, 4u32)?;
                                                                            l175 = s_i32_0;
                                                                            l176 = 2i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l175, l176, host)?;
                                                                            'blk_28: {
                                                                                if s_i32_0 != 0 {
                                                                                    l177 = l174;
                                                                                    return Ok(l177);
                                                                                } else {
                                                                                }
                                                                            }
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l174, 4u32)?;
                                                                            l178 = s_i32_0;
                                                                            l179 = 1i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l178, l179, host)?;
                                                                            'blk_29: {
                                                                                if s_i32_0 != 0 {
                                                                                    l180 = l19;
                                                                                    l181 = 1i32;
                                                                                    l182 = 0i32;
                                                                                    l183 = l135;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                    l184 = s_i32_0;
                                                                                    ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                                                                                    ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                                                                                    l185 = l184;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                    l186 = s_i32_0;
                                                                                    ops::i32_store(vm, 0, l186, 0u32, l180)?;
                                                                                    ops::i32_store8(vm, 0, l186, 4u32, l181)?;
                                                                                    ops::i32_store8(vm, 0, l186, 5u32, l182)?;
                                                                                    ops::i32_store(vm, 0, l186, 8u32, l183)?;
                                                                                    ops::i32_store(vm, 0, l186, 12u32, l185)?;
                                                                                    l187 = l186;
                                                                                    return Ok(l187);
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
                                                } else {
                                                }
                                            }
                                        } else {
                                            l188 = l19;
                                            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                                            l189 = s_i32_0;
                                            l190 = l18;
                                            vm.enter_call()?;
                                            let __call_res = Self::f_f68940b61c82(vm, dispatch, g_map, c_map, l188, l189, l190, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l191 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l191, 0u32)?;
                                            l19 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l191, 4u32)?;
                                            l192 = s_i32_0;
                                            l193 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l192, l193, host)?;
                                            'blk_30: {
                                                if s_i32_0 != 0 {
                                                    l194 = l191;
                                                    return Ok(l194);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l191, 4u32)?;
                                            l195 = s_i32_0;
                                            l196 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l195, l196, host)?;
                                            'blk_31: {
                                                if s_i32_0 != 0 {
                                                    l197 = l191;
                                                    return Ok(l197);
                                                } else {
                                                }
                                            }
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l54 = ops::i32_add(l54, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l37 = ops::i32_add(l37, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l198 = l19;
    l199 = 0i32;
    l200 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l201 = s_i32_0;
    ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
    ops::i32_store(vm, 0, l201, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l201, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
    l202 = l201;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l203 = s_i32_0;
    ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
    ops::i32_store(vm, 0, l203, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l203, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
    l204 = l203;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l205 = s_i32_0;
    ops::i32_store(vm, 0, l205, 0u32, l198)?;
    ops::i32_store8(vm, 0, l205, 4u32, l199)?;
    ops::i32_store8(vm, 0, l205, 5u32, l200)?;
    ops::i32_store(vm, 0, l205, 8u32, l202)?;
    ops::i32_store(vm, 0, l205, 12u32, l204)?;
    l206 = l205;
    return Ok(l206);
    }

    #[inline(never)]
    pub fn f_9c76a2592ad1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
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
    let mut l203: i64 = 0i64;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i64 = 0i64;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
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
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i64 = 0i64;
    let mut l253: i64 = 0i64;
    let mut l254: i32 = 0i32;
    let mut l255: i64 = 0i64;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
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
    let mut l318: i64 = 0i64;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i64 = 0i64;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i64 = 0i64;
    let mut l330: i64 = 0i64;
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
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i64 = 0i64;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i64 = 0i64;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i64 = 0i64;
    let mut l373: i64 = 0i64;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i64 = 0i64;
    let mut l377: i64 = 0i64;
    let mut l378: i32 = 0i32;
    let mut l379: i32 = 0i32;
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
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
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l124, host)?;
                            l125 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 4u32)?;
                            l126 = s_i32_0;
                            l127 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l126, l127, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    l128 = l5;
                                    l129 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l125, 8u32)?;
                                    l130 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l131 = s_i32_0;
                                    ops::i32_store(vm, 0, l131, 0u32, l128)?;
                                    ops::i32_store8(vm, 0, l131, 4u32, l129)?;
                                    ops::i32_store(vm, 0, l131, 8u32, l130)?;
                                    l132 = l131;
                                    return Ok(l132);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 4u32)?;
                            l133 = s_i32_0;
                            l134 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l133, l134, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    l135 = l4;
                                    l136 = l112;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l135, l136, host)?;
                                    l137 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l125, 8u32)?;
                                    l138 = s_i32_0;
                                    l139 = l6;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l138, l139, host)?;
                                    l140 = s_i32_0;
                                    l141 = l5;
                                    l142 = l140;
                                    l143 = l6;
                                    l144 = l3;
                                    l145 = l137;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_9c76a2592ad1(vm, dispatch, g_map, c_map, l141, l142, l143, l144, l145, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l146 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l146, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    'blk_24: {
                                        if s_i32_0 != 0 {
                                            l147 = l146;
                                            return Ok(l147);
                                        } else {
                                        }
                                    }
                                    l148 = l7;
                                    s_i32_0 = ops::i32_load(vm, 0, l146, 8u32)?;
                                    l149 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l148, l149, host)?;
                                    l150 = l9;
                                    l151 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l150, l151, host)?;
                                    l9 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l152 = l17;
                    l153 = 1927i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l152, l153, host)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l154 = l17;
                            l155 = 260i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l154, l155, host)?;
                        }
                    }
                    'blk_26: {
                        if s_i32_0 != 0 {
                            l156 = l6;
                            l157 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l156, l157, host)?;
                            l6 = s_i64_0;
                        } else {
                            l158 = l17;
                            l159 = 1928i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l158, l159, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l160 = l17;
                                    l161 = 261i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l160, l161, host)?;
                                }
                            }
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    l162 = l6;
                                    l163 = 0i64;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 22usize, l162, l163, host)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            l164 = l6;
                                            l165 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 23usize, l164, l165, host)?;
                                            l6 = s_i64_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                    }
                    l166 = l7;
                    l167 = l15;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l166, l167, host)?;
                    l168 = l9;
                    l169 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l168, l169, host)?;
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l170 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l170, host)?;
            l171 = s_i32_0;
            l172 = l171;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l173 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l172, l173, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l174 = l171;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l174, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    'blk_31: {
                        if s_i32_0 != 0 {
                            l175 = l15;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l175, host)?;
                            l176 = s_i32_0;
                            l177 = l4;
                            l178 = l176;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l177, l178, host)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    l179 = l5;
                                    l180 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 52i32, host)?;
                                    l181 = s_i32_0;
                                    ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
                                    ops::i32_store(vm, 0, l181, 4u32, 36i32)?;
                                    ops::i32_store(vm, 0, l181, 8u32, 36i32)?;
                                    ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l181, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l181, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l181, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l181, 40u32, 8390891550143434067i64)?;
                                    ops::i32_store8(vm, 0, l181, 48u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l181, 49u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l181, 50u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l181, 51u32, 100i32)?;
                                    l182 = l181;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l182, host)?;
                                    l183 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l184 = s_i32_0;
                                    ops::i32_store(vm, 0, l184, 0u32, l179)?;
                                    ops::i32_store8(vm, 0, l184, 4u32, l180)?;
                                    ops::i32_store(vm, 0, l184, 8u32, l183)?;
                                    l185 = l184;
                                    return Ok(l185);
                                } else {
                                }
                            }
                            l186 = l5;
                            l187 = l15;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l186, l187, host)?;
                            l188 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l188, host)?;
                            l189 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l189, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l189, 4u32)?;
                            l190 = s_i32_0;
                            l191 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l190, l191, host)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    l192 = l5;
                                    l193 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l189, 8u32)?;
                                    l194 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l195 = s_i32_0;
                                    ops::i32_store(vm, 0, l195, 0u32, l192)?;
                                    ops::i32_store8(vm, 0, l195, 4u32, l193)?;
                                    ops::i32_store(vm, 0, l195, 8u32, l194)?;
                                    l196 = l195;
                                    return Ok(l196);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l189, 4u32)?;
                            l197 = s_i32_0;
                            l198 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l197, l198, host)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    l199 = l4;
                                    l200 = l176;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l199, l200, host)?;
                                    l201 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l189, 8u32)?;
                                    l202 = s_i32_0;
                                    l203 = l6;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l202, l203, host)?;
                                    l204 = s_i32_0;
                                    l205 = l5;
                                    l206 = l204;
                                    l207 = l6;
                                    l208 = l3;
                                    l209 = l201;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_9c76a2592ad1(vm, dispatch, g_map, c_map, l205, l206, l207, l208, l209, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l210 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l210, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l210, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    'blk_35: {
                                        if s_i32_0 != 0 {
                                            l211 = l210;
                                            return Ok(l211);
                                        } else {
                                        }
                                    }
                                    l212 = l7;
                                    s_i32_0 = ops::i32_load(vm, 0, l210, 8u32)?;
                                    l213 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l212, l213, host)?;
                                    l214 = l9;
                                    l215 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l214, l215, host)?;
                                    l9 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l216 = l7;
                    vm.deduct_1(host)?;
                    l217 = l15;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l216, l217, host)?;
                    l218 = l9;
                    l219 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l218, l219, host)?;
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l220 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l220, host)?;
            l221 = s_i32_0;
            l222 = l221;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l222, host)?;
            vm.deduct_1(host)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    l223 = l3;
                    l224 = l221;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l223, l224, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            l225 = l5;
                            l226 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 47i32, host)?;
                            l227 = s_i32_0;
                            ops::i32_store(vm, 0, l227, 0u32, ops::i32_add(l227, 16i32))?;
                            ops::i32_store(vm, 0, l227, 4u32, 31i32)?;
                            ops::i32_store(vm, 0, l227, 8u32, 31i32)?;
                            ops::i32_store(vm, 0, l227, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l227, 16u32, 8675375877181372739i64)?;
                            ops::i64_store(vm, 0, l227, 24u32, 2334956330750468464i64)?;
                            ops::i64_store(vm, 0, l227, 32u32, 4708267568373264999i64)?;
                            ops::i32_store8(vm, 0, l227, 40u32, 83i32)?;
                            ops::i32_store8(vm, 0, l227, 41u32, 77i32)?;
                            ops::i32_store8(vm, 0, l227, 42u32, 32i32)?;
                            ops::i32_store8(vm, 0, l227, 43u32, 110i32)?;
                            ops::i32_store8(vm, 0, l227, 44u32, 111i32)?;
                            ops::i32_store8(vm, 0, l227, 45u32, 100i32)?;
                            ops::i32_store8(vm, 0, l227, 46u32, 101i32)?;
                            l228 = l227;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l228, host)?;
                            l229 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                            l230 = s_i32_0;
                            ops::i32_store(vm, 0, l230, 0u32, l225)?;
                            ops::i32_store8(vm, 0, l230, 4u32, l226)?;
                            ops::i32_store(vm, 0, l230, 8u32, l229)?;
                            l231 = l230;
                            return Ok(l231);
                        } else {
                        }
                    }
                    l232 = l5;
                    l233 = l221;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l232, l233, host)?;
                    l234 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l234, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l234, 4u32)?;
                    l235 = s_i32_0;
                    l236 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l235, l236, host)?;
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l237 = l5;
                            l238 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l234, 8u32)?;
                            l239 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                            l240 = s_i32_0;
                            ops::i32_store(vm, 0, l240, 0u32, l237)?;
                            ops::i32_store8(vm, 0, l240, 4u32, l238)?;
                            ops::i32_store(vm, 0, l240, 8u32, l239)?;
                            l241 = l240;
                            return Ok(l241);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l234, 4u32)?;
                    l242 = s_i32_0;
                    l243 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l242, l243, host)?;
                    'blk_39: {
                        if s_i32_0 != 0 {
                            l244 = l5;
                            l245 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 54i32, host)?;
                            l246 = s_i32_0;
                            ops::i32_store(vm, 0, l246, 0u32, ops::i32_add(l246, 16i32))?;
                            ops::i32_store(vm, 0, l246, 4u32, 38i32)?;
                            ops::i32_store(vm, 0, l246, 8u32, 38i32)?;
                            ops::i32_store(vm, 0, l246, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l246, 16u32, 4708267568373264967i64)?;
                            ops::i64_store(vm, 0, l246, 24u32, 2334382411613228371i64)?;
                            ops::i64_store(vm, 0, l246, 32u32, 7598543892943762281i64)?;
                            ops::i64_store(vm, 0, l246, 40u32, 7955925892589447022i64)?;
                            ops::i32_store8(vm, 0, l246, 48u32, 97i32)?;
                            ops::i32_store8(vm, 0, l246, 49u32, 99i32)?;
                            ops::i32_store8(vm, 0, l246, 50u32, 116i32)?;
                            ops::i32_store8(vm, 0, l246, 51u32, 105i32)?;
                            ops::i32_store8(vm, 0, l246, 52u32, 118i32)?;
                            ops::i32_store8(vm, 0, l246, 53u32, 101i32)?;
                            l247 = l246;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l247, host)?;
                            l248 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                            l249 = s_i32_0;
                            ops::i32_store(vm, 0, l249, 0u32, l244)?;
                            ops::i32_store8(vm, 0, l249, 4u32, l245)?;
                            ops::i32_store(vm, 0, l249, 8u32, l248)?;
                            l250 = l249;
                            return Ok(l250);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l234, 8u32)?;
                    l251 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l251, host)?;
                    l252 = s_i64_0;
                    l253 = 3i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 29usize, l252, l253, host)?;
                    'blk_40: {
                        if s_i32_0 != 0 {
                            l254 = l251;
                            l255 = 0i64;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l256 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l254, l255, l256, host)?;
                            l257 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l257, host)?;
                            l258 = s_i32_0;
                            l259 = 586i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l258, l259, host)?;
                            'blk_41: {
                                if s_i32_0 != 0 {
                                    l260 = l251;
                                    l261 = 1i64;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l262 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l260, l261, l262, host)?;
                                    l263 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l263, host)?;
                                    l264 = s_i32_0;
                                    l265 = 615i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l264, l265, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    vm.deduct_1(host)?;
                    l266 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 16i32, host)?;
                    l268 = s_i32_0;
                    ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
                    ops::i32_store(vm, 0, l268, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l268, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
                    l267 = l268;
                    l270 = l3;
                    l271 = l221;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l270, l271, host)?;
                    l269 = s_i32_0;
                    l272 = l4;
                    'blk_42: {
                        if l266 != 0 {
                            l273 = l4;
                            l274 = l221;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l273, l274, host)?;
                            'blk_43: {
                                if s_i32_0 != 0 {
                                    l275 = l5;
                                    l276 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 59i32, host)?;
                                    l277 = s_i32_0;
                                    ops::i32_store(vm, 0, l277, 0u32, ops::i32_add(l277, 16i32))?;
                                    ops::i32_store(vm, 0, l277, 4u32, 43i32)?;
                                    ops::i32_store(vm, 0, l277, 8u32, 43i32)?;
                                    ops::i32_store(vm, 0, l277, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l277, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l277, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l277, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l277, 40u32, 8388363798446099795i64)?;
                                    ops::i64_store(vm, 0, l277, 48u32, 7526766700062253177i64)?;
                                    ops::i32_store8(vm, 0, l277, 56u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l277, 57u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l277, 58u32, 100i32)?;
                                    l278 = l277;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l278, host)?;
                                    l279 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l280 = s_i32_0;
                                    ops::i32_store(vm, 0, l280, 0u32, l275)?;
                                    ops::i32_store8(vm, 0, l280, 4u32, l276)?;
                                    ops::i32_store(vm, 0, l280, 8u32, l279)?;
                                    l281 = l280;
                                    return Ok(l281);
                                } else {
                                }
                            }
                            l282 = l4;
                            l283 = l221;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l282, l283, host)?;
                            l272 = s_i32_0;
                            l284 = l5;
                            l285 = l15;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l284, l285, host)?;
                            l286 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l286, host)?;
                            l287 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l287, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l287, 4u32)?;
                            l288 = s_i32_0;
                            l289 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l288, l289, host)?;
                            'blk_44: {
                                if s_i32_0 != 0 {
                                    l290 = l5;
                                    l291 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l287, 8u32)?;
                                    l292 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l293 = s_i32_0;
                                    ops::i32_store(vm, 0, l293, 0u32, l290)?;
                                    ops::i32_store8(vm, 0, l293, 4u32, l291)?;
                                    ops::i32_store(vm, 0, l293, 8u32, l292)?;
                                    l294 = l293;
                                    return Ok(l294);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l287, 4u32)?;
                            l295 = s_i32_0;
                            l296 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l295, l296, host)?;
                            'blk_45: {
                                if s_i32_0 != 0 {
                                    l297 = l5;
                                    l298 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 61i32, host)?;
                                    l299 = s_i32_0;
                                    ops::i32_store(vm, 0, l299, 0u32, ops::i32_add(l299, 16i32))?;
                                    ops::i32_store(vm, 0, l299, 4u32, 45i32)?;
                                    ops::i32_store(vm, 0, l299, 8u32, 45i32)?;
                                    ops::i32_store(vm, 0, l299, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l299, 16u32, 7954799949753971271i64)?;
                                    ops::i64_store(vm, 0, l299, 24u32, 8314040875788560756i64)?;
                                    ops::i64_store(vm, 0, l299, 32u32, 7598807740088020512i64)?;
                                    ops::i64_store(vm, 0, l299, 40u32, 2327608122520135030i64)?;
                                    ops::i64_store(vm, 0, l299, 48u32, 8317990652099126628i64)?;
                                    ops::i32_store8(vm, 0, l299, 56u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l299, 57u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l299, 58u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l299, 59u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l299, 60u32, 110i32)?;
                                    l300 = l299;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l300, host)?;
                                    l301 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l302 = s_i32_0;
                                    ops::i32_store(vm, 0, l302, 0u32, l297)?;
                                    ops::i32_store8(vm, 0, l302, 4u32, l298)?;
                                    ops::i32_store(vm, 0, l302, 8u32, l301)?;
                                    l303 = l302;
                                    return Ok(l303);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l287, 8u32)?;
                            l267 = s_i32_0;
                        } else {
                            l304 = l5;
                            l305 = l251;
                            l306 = l221;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 20i32, host)?;
                            l307 = s_i32_0;
                            ops::i32_store(vm, 0, l307, 0u32, ops::i32_add(l307, 16i32))?;
                            ops::i32_store(vm, 0, l307, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l307, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l307, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l307, 16u32, l306)?;
                            l308 = l307;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 30usize, l304, l305, l308, host)?;
                            l309 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l309, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l309, 4u32)?;
                            l310 = s_i32_0;
                            l311 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l310, l311, host)?;
                            'blk_46: {
                                if s_i32_0 != 0 {
                                    l312 = l5;
                                    l313 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l309, 8u32)?;
                                    l314 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                                    l315 = s_i32_0;
                                    ops::i32_store(vm, 0, l315, 0u32, l312)?;
                                    ops::i32_store8(vm, 0, l315, 4u32, l313)?;
                                    ops::i32_store(vm, 0, l315, 8u32, l314)?;
                                    l316 = l315;
                                    return Ok(l316);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l309, 8u32)?;
                            l267 = s_i32_0;
                        }
                    }
                    l317 = l267;
                    l318 = l6;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l317, l318, host)?;
                    l319 = s_i32_0;
                    l320 = l5;
                    l321 = l319;
                    vm.deduct_1(host)?;
                    l322 = l6;
                    l323 = l269;
                    l324 = l272;
                    vm.enter_call()?;
                    let __call_res = Self::f_9c76a2592ad1(vm, dispatch, g_map, c_map, l320, l321, l322, l323, l324, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l325 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l325, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l325, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            l326 = l325;
                            return Ok(l326);
                        } else {
                        }
                    }
                    l327 = l7;
                    s_i32_0 = ops::i32_load(vm, 0, l325, 8u32)?;
                    l328 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l327, l328, host)?;
                    l329 = l9;
                    l330 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l329, l330, host)?;
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l331 = l221;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l332 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l331, l332, host)?;
            'blk_48: {
                if s_i32_0 != 0 {
                    l333 = l221;
                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                    l334 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l333, l334, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_49: {
                if s_i32_0 != 0 {
                    l335 = l4;
                    l336 = l221;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l335, l336, host)?;
                    'blk_50: {
                        if s_i32_0 != 0 {
                            l337 = l5;
                            l338 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 52i32, host)?;
                            l339 = s_i32_0;
                            ops::i32_store(vm, 0, l339, 0u32, ops::i32_add(l339, 16i32))?;
                            ops::i32_store(vm, 0, l339, 4u32, 36i32)?;
                            ops::i32_store(vm, 0, l339, 8u32, 36i32)?;
                            ops::i32_store(vm, 0, l339, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l339, 16u32, 8675375877181372739i64)?;
                            ops::i64_store(vm, 0, l339, 24u32, 2334956330750468464i64)?;
                            ops::i64_store(vm, 0, l339, 32u32, 4708267568373264999i64)?;
                            ops::i64_store(vm, 0, l339, 40u32, 8390891550143434067i64)?;
                            ops::i32_store8(vm, 0, l339, 48u32, 104i32)?;
                            ops::i32_store8(vm, 0, l339, 49u32, 97i32)?;
                            ops::i32_store8(vm, 0, l339, 50u32, 110i32)?;
                            ops::i32_store8(vm, 0, l339, 51u32, 100i32)?;
                            l340 = l339;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l340, host)?;
                            l341 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                            l342 = s_i32_0;
                            ops::i32_store(vm, 0, l342, 0u32, l337)?;
                            ops::i32_store8(vm, 0, l342, 4u32, l338)?;
                            ops::i32_store(vm, 0, l342, 8u32, l341)?;
                            l343 = l342;
                            return Ok(l343);
                        } else {
                        }
                    }
                    l344 = l5;
                    l345 = l15;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l344, l345, host)?;
                    l346 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l346, host)?;
                    l347 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l347, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l347, 4u32)?;
                    l348 = s_i32_0;
                    l349 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l348, l349, host)?;
                    'blk_51: {
                        if s_i32_0 != 0 {
                            l350 = l5;
                            l351 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l347, 8u32)?;
                            l352 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
                            l353 = s_i32_0;
                            ops::i32_store(vm, 0, l353, 0u32, l350)?;
                            ops::i32_store8(vm, 0, l353, 4u32, l351)?;
                            ops::i32_store(vm, 0, l353, 8u32, l352)?;
                            l354 = l353;
                            return Ok(l354);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l347, 4u32)?;
                    l355 = s_i32_0;
                    l356 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l355, l356, host)?;
                    'blk_52: {
                        if s_i32_0 != 0 {
                            l357 = l4;
                            l358 = l221;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l357, l358, host)?;
                            l359 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l347, 8u32)?;
                            l360 = s_i32_0;
                            l361 = l6;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l360, l361, host)?;
                            l362 = s_i32_0;
                            l363 = l5;
                            l364 = l362;
                            l365 = l6;
                            l366 = l3;
                            l367 = l359;
                            vm.enter_call()?;
                            let __call_res = Self::f_9c76a2592ad1(vm, dispatch, g_map, c_map, l363, l364, l365, l366, l367, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l368 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l368, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l368, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                            'blk_53: {
                                if s_i32_0 != 0 {
                                    l369 = l368;
                                    return Ok(l369);
                                } else {
                                }
                            }
                            l370 = l7;
                            s_i32_0 = ops::i32_load(vm, 0, l368, 8u32)?;
                            l371 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l370, l371, host)?;
                            l372 = l9;
                            l373 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l372, l373, host)?;
                            l9 = s_i64_0;
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            l374 = l7;
            l375 = l15;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l374, l375, host)?;
            vm.deduct_1(host)?;
            l376 = l9;
            l377 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l376, l377, host)?;
            l9 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l378 = l5;
    l379 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, l7, host)?;
    l380 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 12i32, host)?;
    l381 = s_i32_0;
    ops::i32_store(vm, 0, l381, 0u32, l378)?;
    ops::i32_store8(vm, 0, l381, 4u32, l379)?;
    ops::i32_store(vm, 0, l381, 8u32, l380)?;
    l382 = l381;
    return Ok(l382);
    }

    #[inline(never)]
    pub fn f_fd3cdc8a2687(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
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
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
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
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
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
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l1, host)?;
    l5 = s_i32_0;
    l6 = l5;
    l7 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l7, host)?;
    l8 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l9 = l8;
            l10 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l11 = l8;
            l12 = l11;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l14 = 1i32;
                    l15 = l5;
                    l16 = l11;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, l16, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l14)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i32;
                    l20 = 0i64;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = 0i64;
                    l25 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    l28 = 0i64;
                    l29 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    l32 = 0i64;
                    l33 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    l35 = l34;
                    l36 = 0i32;
                    l37 = 0i32;
                    l38 = 0i32;
                    l39 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    l43 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 28i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l23)?;
                    ops::i32_store(vm, 0, l44, 4u32, l27)?;
                    ops::i32_store(vm, 0, l44, 8u32, l31)?;
                    ops::i32_store(vm, 0, l44, 12u32, l35)?;
                    ops::i32_store8(vm, 0, l44, 16u32, l36)?;
                    ops::i32_store8(vm, 0, l44, 17u32, l37)?;
                    ops::i32_store8(vm, 0, l44, 18u32, l38)?;
                    ops::i32_store8(vm, 0, l44, 19u32, l39)?;
                    ops::i32_store(vm, 0, l44, 20u32, l41)?;
                    ops::i32_store(vm, 0, l44, 24u32, l43)?;
                    l45 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store8(vm, 0, l46, 0u32, l19)?;
                    ops::i32_store(vm, 0, l46, 4u32, l45)?;
                    s_i32_0 = l46;
                }
            }
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                    l48 = s_i32_0;
                    s_i32_0 = l48;
                } else {
                    break 'blk_2;
                }
            }
            l49 = s_i32_0;
            l50 = l8;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    l51 = l50;
                    l52 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l51, l52, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_6;
                    }
                    l53 = l50;
                    l54 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l53, l54, host)?;
                    l55 = s_i64_0;
                    l56 = l55;
                    l57 = l56;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
                    l58 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l57, l58, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l59 = 1i32;
                            l60 = l5;
                            l61 = l56;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l60, l61, host)?;
                            l62 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store8(vm, 0, l63, 0u32, l59)?;
                            ops::i32_store(vm, 0, l63, 4u32, l62)?;
                            s_i32_0 = l63;
                        } else {
                            l64 = 0i32;
                            l65 = 0i64;
                            l66 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l67 = s_i32_0;
                            ops::i64_store(vm, 0, l67, 0u32, l65)?;
                            ops::i64_store(vm, 0, l67, 8u32, l66)?;
                            l68 = l67;
                            l69 = 0i64;
                            l70 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l71 = s_i32_0;
                            ops::i64_store(vm, 0, l71, 0u32, l69)?;
                            ops::i64_store(vm, 0, l71, 8u32, l70)?;
                            l72 = l71;
                            l73 = 0i64;
                            l74 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l75 = s_i32_0;
                            ops::i64_store(vm, 0, l75, 0u32, l73)?;
                            ops::i64_store(vm, 0, l75, 8u32, l74)?;
                            l76 = l75;
                            l77 = 0i64;
                            l78 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l79 = s_i32_0;
                            ops::i64_store(vm, 0, l79, 0u32, l77)?;
                            ops::i64_store(vm, 0, l79, 8u32, l78)?;
                            l80 = l79;
                            l81 = 0i32;
                            l82 = 0i32;
                            l83 = 0i32;
                            l84 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l85 = s_i32_0;
                            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                            l86 = l85;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                            l88 = l87;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 28i32, host)?;
                            l89 = s_i32_0;
                            ops::i32_store(vm, 0, l89, 0u32, l68)?;
                            ops::i32_store(vm, 0, l89, 4u32, l72)?;
                            ops::i32_store(vm, 0, l89, 8u32, l76)?;
                            ops::i32_store(vm, 0, l89, 12u32, l80)?;
                            ops::i32_store8(vm, 0, l89, 16u32, l81)?;
                            ops::i32_store8(vm, 0, l89, 17u32, l82)?;
                            ops::i32_store8(vm, 0, l89, 18u32, l83)?;
                            ops::i32_store8(vm, 0, l89, 19u32, l84)?;
                            ops::i32_store(vm, 0, l89, 20u32, l86)?;
                            ops::i32_store(vm, 0, l89, 24u32, l88)?;
                            l90 = l89;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l91 = s_i32_0;
                            ops::i32_store8(vm, 0, l91, 0u32, l64)?;
                            ops::i32_store(vm, 0, l91, 4u32, l90)?;
                            s_i32_0 = l91;
                        }
                    }
                    l92 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l92, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l92, 4u32)?;
                            l93 = s_i32_0;
                            s_i32_0 = l93;
                        } else {
                            break 'blk_6;
                        }
                    }
                    l94 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 16u32)?;
                    l95 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l94, 16u32)?;
                    l96 = s_i32_0;
                    'blk_10: {
                        if l95 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l96, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l97 = l95;
                            l98 = l96;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l97, l98, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                    l99 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
                                    l100 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l99, l100, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l101 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l101, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                    l102 = l50;
                    l103 = l94;
                    l104 = l102;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
                    l105 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l104, l105, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l106 = l5;
                            l107 = l102;
                            l108 = l103;
                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 14usize, l106, l107, l108, host)?;
                            l109 = 1i32;
                            l110 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                            l111 = s_i32_0;
                            ops::i32_store8(vm, 0, l111, 0u32, l109)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l111, 1u32, l110)?;
                            s_i32_0 = l111;
                        } else {
                            l112 = 0i32;
                            l113 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store8(vm, 0, l114, 0u32, l112)?;
                            ops::i32_store8(vm, 0, l114, 1u32, l113)?;
                            s_i32_0 = l114;
                        }
                    }
                    l115 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l115, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l115, 1u32)?;
                            vm.deduct_1(host)?;
                            l116 = s_i32_0;
                            break 'blk_6;
                        }
                    }
                    l50 = l55;
                    vm.deduct_1(host)?;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l117 = l50;
            l118 = l49;
            l119 = l117;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
            l120 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l119, l120, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l121 = l5;
                    l122 = l117;
                    l123 = l118;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 14usize, l121, l122, l123, host)?;
                    l124 = 1i32;
                    l125 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store8(vm, 0, l126, 0u32, l124)?;
                    ops::i32_store8(vm, 0, l126, 1u32, l125)?;
                    s_i32_0 = l126;
                } else {
                    l127 = 0i32;
                    l128 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                    l129 = s_i32_0;
                    ops::i32_store8(vm, 0, l129, 0u32, l127)?;
                    ops::i32_store8(vm, 0, l129, 1u32, l128)?;
                    s_i32_0 = l129;
                }
            }
            l130 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l130, 0u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l130, 1u32)?;
                    l131 = s_i32_0;
                    break 'blk_2;
                }
            }
            l132 = l8;
            l133 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l132, l133, host)?;
            l8 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l5, host)?;
    l134 = s_i32_0;
    return Ok(l134);
    }

    #[inline(never)]
    pub fn f_643beb7260b2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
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
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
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
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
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
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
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
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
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
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 1i32;
    l3 = 1114696i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    l7 = 0i32;
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    l12 = 1i32;
    l13 = 1114707i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l1, l2, l6, l7, l11, l12, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l19 = l18;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l19)?;
            ops::i32_store8(vm, 0, l24, 4u32, l20)?;
            ops::i32_store(vm, 0, l24, 8u32, l22)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    l30 = s_i32_0;
    l31 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l31, l30) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
            l32 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                l33 = s_i32_0;
                l34 = l33;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l34, host)?;
                l35 = s_i32_0;
                l36 = 0i32;
                l37 = 0i64;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        l38 = l37;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l27, host)?;
                        l39 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l38, l39, host)?;
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_5;
                        }
                        l40 = l37;
                        l41 = l40;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l27, host)?;
                        l42 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l41, l42, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l43 = 1i32;
                                l44 = l27;
                                l45 = l40;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l44, l45, host)?;
                                l46 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l47 = s_i32_0;
                                ops::i32_store8(vm, 0, l47, 0u32, l43)?;
                                ops::i32_store(vm, 0, l47, 4u32, l46)?;
                                s_i32_0 = l47;
                            } else {
                                l48 = 0i32;
                                l49 = 0i64;
                                l50 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l51 = s_i32_0;
                                ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                l52 = l51;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l53 = s_i32_0;
                                ops::i32_store8(vm, 0, l53, 0u32, l48)?;
                                ops::i32_store(vm, 0, l53, 4u32, l52)?;
                                s_i32_0 = l53;
                            }
                        }
                        l54 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l54, 0u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                                l55 = s_i32_0;
                                s_i32_0 = l55;
                            } else {
                                break 'blk_5;
                            }
                        }
                        l56 = s_i32_0;
                        l57 = l56;
                        l58 = l35;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l57, l58, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                l36 = 1i32;
                                break 'blk_5;
                            } else {
                            }
                        }
                        l59 = l37;
                        l60 = 1i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l59, l60, host)?;
                        l37 = s_i64_0;
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                'blk_10: {
                    if l36 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l61 = l27;
                l62 = l35;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l61, l62, host)?;
                l63 = l18;
                l64 = 1i32;
                l65 = 1114722i64;
                l66 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l67 = s_i32_0;
                ops::i64_store(vm, 0, l67, 0u32, l65)?;
                ops::i64_store(vm, 0, l67, 8u32, l66)?;
                l68 = l67;
                l69 = 1i32;
                s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                l70 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l70, host)?;
                l71 = s_i32_0;
                l72 = 0i32;
                l73 = 1114112i64;
                l74 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l75 = s_i32_0;
                ops::i64_store(vm, 0, l75, 0u32, l73)?;
                ops::i64_store(vm, 0, l75, 8u32, l74)?;
                l76 = l75;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l63, l64, l68, l69, l71, l72, l76, host)?;
                l77 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_11: {
                    if s_i32_0 != 0 {
                        l78 = l18;
                        l79 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l80 = s_i32_0;
                        ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                        ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                        l81 = l80;
                        s_i32_0 = ops::i32_load(vm, 0, l77, 12u32)?;
                        l82 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l83 = s_i32_0;
                        ops::i32_store(vm, 0, l83, 0u32, l78)?;
                        ops::i32_store8(vm, 0, l83, 4u32, l79)?;
                        ops::i32_store(vm, 0, l83, 8u32, l81)?;
                        ops::i32_store(vm, 0, l83, 12u32, l82)?;
                        l84 = l83;
                        return Ok(l84);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, s_i32_0, host)?;
                l85 = s_i64_0;
                l86 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l85, l86, host)?;
                'blk_12: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                l87 = s_i32_0;
                l88 = 0i64;
                l89 = l88;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, l87, host)?;
                l90 = s_i64_0;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l89, l90, host)?;
                'blk_13: {
                    if s_i32_0 != 0 {
                        l91 = 1i32;
                        l92 = l87;
                        l93 = l88;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l92, l93, host)?;
                        l94 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l95 = s_i32_0;
                        ops::i32_store8(vm, 0, l95, 0u32, l91)?;
                        ops::i32_store(vm, 0, l95, 4u32, l94)?;
                        s_i32_0 = l95;
                    } else {
                        l96 = 0i32;
                        l97 = 0i64;
                        l98 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l99 = s_i32_0;
                        ops::i64_store(vm, 0, l99, 0u32, l97)?;
                        ops::i64_store(vm, 0, l99, 8u32, l98)?;
                        l100 = l99;
                        l101 = 0i64;
                        l102 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l103 = s_i32_0;
                        ops::i64_store(vm, 0, l103, 0u32, l101)?;
                        ops::i64_store(vm, 0, l103, 8u32, l102)?;
                        l104 = l103;
                        l105 = 0i64;
                        l106 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l107 = s_i32_0;
                        ops::i64_store(vm, 0, l107, 0u32, l105)?;
                        ops::i64_store(vm, 0, l107, 8u32, l106)?;
                        l108 = l107;
                        l109 = 0i64;
                        l110 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l111 = s_i32_0;
                        ops::i64_store(vm, 0, l111, 0u32, l109)?;
                        ops::i64_store(vm, 0, l111, 8u32, l110)?;
                        l112 = l111;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l113 = s_i32_0;
                        ops::i32_store(vm, 0, l113, 0u32, l100)?;
                        ops::i32_store(vm, 0, l113, 4u32, l104)?;
                        ops::i32_store(vm, 0, l113, 8u32, l108)?;
                        ops::i32_store(vm, 0, l113, 12u32, l112)?;
                        l114 = l113;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l115 = s_i32_0;
                        ops::i32_store8(vm, 0, l115, 0u32, l96)?;
                        ops::i32_store(vm, 0, l115, 4u32, l114)?;
                        s_i32_0 = l115;
                    }
                }
                l116 = s_i32_0;
                vm.deduct_1(host)?;
                s_i32_0 = ops::i32_load8_u(vm, 0, l116, 0u32)?;
                'blk_14: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
                        l117 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l117, 12u32)?;
                    } else {
                        break 'blk_4;
                    }
                }
                l118 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l118, host)?;
                l119 = s_i32_0;
                l120 = l119;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l120, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_15: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l121 = l18;
                l122 = l119;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l121, l122, host)?;
                l123 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l123, 4u32)?;
                l124 = s_i32_0;
                l125 = 2i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l124, l125, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        l126 = l18;
                        l127 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l128 = s_i32_0;
                        ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                        ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                        l129 = l128;
                        s_i32_0 = ops::i32_load(vm, 0, l123, 8u32)?;
                        l130 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l131 = s_i32_0;
                        ops::i32_store(vm, 0, l131, 0u32, l126)?;
                        ops::i32_store8(vm, 0, l131, 4u32, l127)?;
                        ops::i32_store(vm, 0, l131, 8u32, l129)?;
                        ops::i32_store(vm, 0, l131, 12u32, l130)?;
                        l132 = l131;
                        return Ok(l132);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l123, 4u32)?;
                l133 = s_i32_0;
                l134 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l133, l134, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l123, 8u32)?;
                l135 = s_i32_0;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, l135, host)?;
                l136 = s_i64_0;
                l137 = 3i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 20usize, l136, l137, host)?;
                'blk_18: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l138 = l135;
                        l139 = 0i64;
                        l140 = 1114112i64;
                        l141 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l142 = s_i32_0;
                        ops::i64_store(vm, 0, l142, 0u32, l140)?;
                        ops::i64_store(vm, 0, l142, 8u32, l141)?;
                        l143 = l142;
                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l138, l139, l143, host)?;
                        l144 = s_i32_0;
                        l145 = 1114414i64;
                        l146 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l147 = s_i32_0;
                        ops::i64_store(vm, 0, l147, 0u32, l145)?;
                        ops::i64_store(vm, 0, l147, 8u32, l146)?;
                        l148 = l147;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l144, l148, host)?;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                    }
                }
                'blk_19: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l149 = l135;
                l150 = 1i64;
                l151 = 1114112i64;
                l152 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l153 = s_i32_0;
                ops::i64_store(vm, 0, l153, 0u32, l151)?;
                ops::i64_store(vm, 0, l153, 8u32, l152)?;
                l154 = l153;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l149, l150, l154, host)?;
                l155 = s_i32_0;
                l156 = l135;
                l157 = 2i64;
                l158 = 1114112i64;
                l159 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l160 = s_i32_0;
                ops::i64_store(vm, 0, l160, 0u32, l158)?;
                ops::i64_store(vm, 0, l160, 8u32, l159)?;
                l161 = l160;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l156, l157, l161, host)?;
                l162 = s_i32_0;
                l163 = l26;
                l164 = l33;
                l165 = l35;
                l166 = l155;
                l167 = l162;
                l168 = 0i32;
                l169 = 0i32;
                l170 = 0i32;
                l171 = 0i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l172 = s_i32_0;
                ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                l173 = l172;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l174 = s_i32_0;
                ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                l175 = l174;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                vm.deduct_1(host)?;
                l176 = s_i32_0;
                ops::i32_store(vm, 0, l176, 0u32, l164)?;
                ops::i32_store(vm, 0, l176, 4u32, l165)?;
                ops::i32_store(vm, 0, l176, 8u32, l166)?;
                ops::i32_store(vm, 0, l176, 12u32, l167)?;
                ops::i32_store8(vm, 0, l176, 16u32, l168)?;
                ops::i32_store8(vm, 0, l176, 17u32, l169)?;
                ops::i32_store8(vm, 0, l176, 18u32, l170)?;
                ops::i32_store8(vm, 0, l176, 19u32, l171)?;
                ops::i32_store(vm, 0, l176, 20u32, l173)?;
                ops::i32_store(vm, 0, l176, 24u32, l175)?;
                l177 = l176;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l163, l177, host)?;
            }
            l31 = ops::i32_add(l31, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l178 = l18;
    l179 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l26, host)?;
    l180 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l181 = s_i32_0;
    ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
    ops::i32_store(vm, 0, l181, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l181, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
    l182 = l181;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l183 = s_i32_0;
    ops::i32_store(vm, 0, l183, 0u32, l178)?;
    ops::i32_store8(vm, 0, l183, 4u32, l179)?;
    ops::i32_store(vm, 0, l183, 8u32, l180)?;
    ops::i32_store(vm, 0, l183, 12u32, l182)?;
    l184 = l183;
    return Ok(l184);
    }

    #[inline(never)]
    pub fn f_55a5ea01de85(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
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
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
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
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i64 = 0i64;
    let mut l193: i64 = 0i64;
    let mut l194: i64 = 0i64;
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i64 = 0i64;
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i64 = 0i64;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i64 = 0i64;
    let mut l223: i64 = 0i64;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i64 = 0i64;
    let mut l227: i64 = 0i64;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i64 = 0i64;
    let mut l231: i64 = 0i64;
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
    let mut l249: i64 = 0i64;
    let mut l250: i64 = 0i64;
    let mut l251: i64 = 0i64;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i64 = 0i64;
    let mut l255: i64 = 0i64;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i64 = 0i64;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i64 = 0i64;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
    let mut l266: i64 = 0i64;
    let mut l267: i64 = 0i64;
    let mut l268: i64 = 0i64;
    let mut l269: i32 = 0i32;
    let mut l270: i64 = 0i64;
    let mut l271: i64 = 0i64;
    let mut l272: i64 = 0i64;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i64 = 0i64;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i64 = 0i64;
    let mut l280: i64 = 0i64;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i64 = 0i64;
    let mut l284: i64 = 0i64;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i64 = 0i64;
    let mut l288: i64 = 0i64;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i64 = 0i64;
    let mut l292: i64 = 0i64;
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
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i64 = 0i64;
    let mut l334: i64 = 0i64;
    let mut l335: i64 = 0i64;
    let mut l336: i64 = 0i64;
    let mut l337: i64 = 0i64;
    let mut l338: i64 = 0i64;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i64 = 0i64;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i64 = 0i64;
    let mut l346: i64 = 0i64;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i64 = 0i64;
    let mut l356: i64 = 0i64;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i64 = 0i64;
    let mut l363: i32 = 0i32;
    let mut l364: i64 = 0i64;
    let mut l365: i64 = 0i64;
    let mut l366: i64 = 0i64;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l4 = s_i64_0;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l6)?;
            ops::i32_store8(vm, 0, l12, 4u32, l7)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    l14 = l0;
    l15 = l14;
    l16 = l3;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l18 = l14;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l18)?;
            ops::i32_store8(vm, 0, l23, 4u32, l19)?;
            ops::i32_store(vm, 0, l23, 8u32, l21)?;
            ops::i32_store(vm, 0, l23, 12u32, l22)?;
            l24 = l23;
            return Ok(l24);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 8i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l27 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l28 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l30 = s_i32_0;
    l31 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l33 = s_i32_0;
    l34 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l34, l33) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
            l35 = s_i32_0;
            'blk_5: {
                l36 = l27;
                l37 = l35;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l36, l37, host)?;
                l38 = l28;
                l39 = -1i64;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l38, l39, host)?;
                l40 = l29;
                l41 = -1i64;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l40, l41, host)?;
                l42 = 0i32;
                l43 = 0i64;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        l44 = l43;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l30, host)?;
                        l45 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l44, l45, host)?;
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_6;
                        }
                        l46 = l43;
                        l47 = l46;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l30, host)?;
                        l48 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l47, l48, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l49 = 1i32;
                                l50 = l30;
                                l51 = l46;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l50, l51, host)?;
                                l52 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l53 = s_i32_0;
                                ops::i32_store8(vm, 0, l53, 0u32, l49)?;
                                ops::i32_store(vm, 0, l53, 4u32, l52)?;
                                s_i32_0 = l53;
                            } else {
                                l54 = 0i32;
                                l55 = 0i64;
                                l56 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l57 = s_i32_0;
                                ops::i64_store(vm, 0, l57, 0u32, l55)?;
                                ops::i64_store(vm, 0, l57, 8u32, l56)?;
                                l58 = l57;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l59 = s_i32_0;
                                ops::i32_store8(vm, 0, l59, 0u32, l54)?;
                                ops::i32_store(vm, 0, l59, 4u32, l58)?;
                                s_i32_0 = l59;
                            }
                        }
                        l60 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                                l61 = s_i32_0;
                                s_i32_0 = l61;
                            } else {
                                break 'blk_6;
                            }
                        }
                        l62 = s_i32_0;
                        l63 = l62;
                        l64 = l35;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l63, l64, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l42 = 1i32;
                                break 'blk_6;
                            } else {
                            }
                        }
                        l65 = l43;
                        l66 = 1i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l65, l66, host)?;
                        l43 = s_i64_0;
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l42, host)?;
                'blk_11: {
                    if s_i32_0 != 0 {
                        l67 = l30;
                        l68 = l35;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l67, l68, host)?;
                    } else {
                    }
                }
            }
            l34 = ops::i32_add(l34, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l69 = 0i64;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            l70 = l69;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l27, host)?;
            l71 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l70, l71, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_12;
            }
            l72 = l69;
            l73 = l72;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l27, host)?;
            l74 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l73, l74, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l75 = 1i32;
                    l76 = l27;
                    l77 = l72;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l76, l77, host)?;
                    l78 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store8(vm, 0, l79, 0u32, l75)?;
                    ops::i32_store(vm, 0, l79, 4u32, l78)?;
                    s_i32_0 = l79;
                } else {
                    l80 = 0i32;
                    l81 = 0i64;
                    l82 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                    l84 = l83;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store8(vm, 0, l85, 0u32, l80)?;
                    ops::i32_store(vm, 0, l85, 4u32, l84)?;
                    s_i32_0 = l85;
                }
            }
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                    l87 = s_i32_0;
                    s_i32_0 = l87;
                } else {
                    break 'blk_12;
                }
            }
            l88 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
            l89 = s_i32_0;
            l90 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
            l91 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l90, 4u32)?;
            l92 = s_i32_0;
            l93 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l93, l92) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l91, ops::i32_mul(l93, 4i32)), 0u32)?;
                    l94 = s_i32_0;
                    'blk_18: {
                        s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                        l95 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l95, host)?;
                        l96 = s_i32_0;
                        l97 = l88;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l96, l97, host)?;
                        'blk_19: {
                            if s_i32_0 != 0 {
                                l98 = l89;
                                l99 = l94;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l98, l99, host)?;
                            } else {
                            }
                        }
                    }
                    l93 = ops::i32_add(l93, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l89, host)?;
            l100 = s_i64_0;
            l101 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l100, l101, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l89, host)?;
                    l102 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l102, host)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
                    l103 = s_i32_0;
                    l104 = l102;
                    s_i32_0 = ops::i32_load(vm, 0, l104, 0u32)?;
                    l105 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l104, 4u32)?;
                    l106 = s_i32_0;
                    l107 = 0i32;
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l107, l106) != 0 {
                                break 'blk_21;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l105, ops::i32_mul(l107, 4i32)), 0u32)?;
                            l108 = s_i32_0;
                            'blk_23: {
                                l109 = l14;
                                s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
                                l110 = s_i32_0;
                                l111 = 1114392i64;
                                l112 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l113 = s_i32_0;
                                ops::i64_store(vm, 0, l113, 0u32, l111)?;
                                ops::i64_store(vm, 0, l113, 8u32, l112)?;
                                l114 = l113;
                                l115 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, l109, l110, l114, l115, host)?;
                                l116 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l116, 0u32)?;
                                l14 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l116, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                'blk_24: {
                                    if s_i32_0 != 0 {
                                        l117 = l14;
                                        l118 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l119 = s_i32_0;
                                        ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                                        ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                                        l120 = l119;
                                        s_i32_0 = ops::i32_load(vm, 0, l116, 8u32)?;
                                        l121 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l122 = s_i32_0;
                                        ops::i32_store(vm, 0, l122, 0u32, l117)?;
                                        ops::i32_store8(vm, 0, l122, 4u32, l118)?;
                                        ops::i32_store(vm, 0, l122, 8u32, l120)?;
                                        ops::i32_store(vm, 0, l122, 12u32, l121)?;
                                        l123 = l122;
                                        return Ok(l123);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l116, 5u32)?;
                                l124 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l124, host)?;
                                'blk_25: {
                                    if s_i32_0 != 0 {
                                        l125 = l14;
                                        s_i32_0 = ops::i32_load(vm, 0, l108, 0u32)?;
                                        l126 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l125, l126, host)?;
                                        l127 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l127, 0u32)?;
                                        l14 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l127, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                        'blk_26: {
                                            if s_i32_0 != 0 {
                                                l128 = l14;
                                                l129 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l130 = s_i32_0;
                                                ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                                                ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                                                l131 = l130;
                                                s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
                                                l132 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l133 = s_i32_0;
                                                ops::i32_store(vm, 0, l133, 0u32, l128)?;
                                                ops::i32_store8(vm, 0, l133, 4u32, l129)?;
                                                ops::i32_store(vm, 0, l133, 8u32, l131)?;
                                                ops::i32_store(vm, 0, l133, 12u32, l132)?;
                                                l134 = l133;
                                                return Ok(l134);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l127, 5u32)?;
                                        l124 = s_i32_0;
                                    } else {
                                    }
                                }
                                'blk_27: {
                                    if l124 != 0 {
                                        l135 = l103;
                                        l136 = l108;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l135, l136, host)?;
                                    } else {
                                    }
                                }
                            }
                            l107 = ops::i32_add(l107, 1i32);
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l103, host)?;
                    l137 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l137, host)?;
                    l138 = s_i64_0;
                    l139 = 1i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l138, l139, host)?;
                    'blk_28: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l137, host)?;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
                            l140 = s_i32_0;
                            l141 = l137;
                            s_i32_0 = ops::i32_load(vm, 0, l141, 0u32)?;
                            l142 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l141, 4u32)?;
                            l143 = s_i32_0;
                            l144 = 0i32;
                            'blk_29: {
                                'blk_30: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l144, l143) != 0 {
                                        break 'blk_29;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l142, ops::i32_mul(l144, 4i32)), 0u32)?;
                                    l145 = s_i32_0;
                                    'blk_31: {
                                        l146 = l14;
                                        s_i32_0 = ops::i32_load(vm, 0, l145, 0u32)?;
                                        l147 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l146, l147, host)?;
                                        l148 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l148, 0u32)?;
                                        l14 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l148, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                        'blk_32: {
                                            if s_i32_0 != 0 {
                                                l149 = l14;
                                                l150 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l151 = s_i32_0;
                                                ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
                                                ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
                                                l152 = l151;
                                                s_i32_0 = ops::i32_load(vm, 0, l148, 8u32)?;
                                                l153 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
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
                                        l156 = l140;
                                        l157 = l145;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l148, 5u32)?;
                                        l158 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                                        l159 = s_i32_0;
                                        vm.memory_copy(0, 0, l159, l157, 28i32, host)?;
                                        ops::i32_store8(vm, 0, l159, 16u32, l158)?;
                                        l160 = l159;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l156, l160, host)?;
                                    }
                                    l144 = ops::i32_add(l144, 1i32);
                                    continue 'blk_30;
                                    break 'blk_30;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l140, host)?;
                            l161 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l161, host)?;
                            l137 = s_i32_0;
                        } else {
                        }
                    }
                    l162 = l137;
                    s_i32_0 = ops::i32_load(vm, 0, l162, 0u32)?;
                    l163 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l162, 4u32)?;
                    l164 = s_i32_0;
                    l165 = 0i32;
                    'blk_33: {
                        'blk_34: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l165, l164) != 0 {
                                break 'blk_33;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l163, ops::i32_mul(l165, 4i32)), 0u32)?;
                            l166 = s_i32_0;
                            'blk_35: {
                                l167 = l14;
                                l168 = l166;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l167, l168, host)?;
                                l169 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l169, 0u32)?;
                                l14 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l169, 4u32)?;
                                l170 = s_i32_0;
                                l171 = 2i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l170, l171, host)?;
                                'blk_36: {
                                    if s_i32_0 != 0 {
                                        l172 = l14;
                                        l173 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l174 = s_i32_0;
                                        ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                                        ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                                        l175 = l174;
                                        s_i32_0 = ops::i32_load(vm, 0, l169, 12u32)?;
                                        l176 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l177 = s_i32_0;
                                        ops::i32_store(vm, 0, l177, 0u32, l172)?;
                                        ops::i32_store8(vm, 0, l177, 4u32, l173)?;
                                        ops::i32_store(vm, 0, l177, 8u32, l175)?;
                                        ops::i32_store(vm, 0, l177, 12u32, l176)?;
                                        l178 = l177;
                                        return Ok(l178);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l169, 4u32)?;
                                l179 = s_i32_0;
                                l180 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l179, l180, host)?;
                                'blk_37: {
                                    if s_i32_0 != 0 {
                                        break 'blk_35;
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l169, 8u32)?;
                                l181 = s_i32_0;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l26, host)?;
                                l182 = s_i64_0;
                                l183 = l26;
                                l184 = l181;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l183, l184, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l181, 12u32)?;
                                l185 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l185, host)?;
                                l186 = s_i32_0;
                                l187 = l25;
                                l188 = l186;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l187, l188, host)?;
                                'blk_38: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
                                        l189 = s_i32_0;
                                        l190 = l189;
                                        l191 = l181;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l190, l191, host)?;
                                        l192 = l69;
                                        'blk_39: {
                                            'blk_40: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_eqz(1i32) != 0 {
                                                    break 'blk_39;
                                                }
                                                l193 = l192;
                                                l194 = l193;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l29, host)?;
                                                l195 = s_i64_0;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l194, l195, host)?;
                                                'blk_41: {
                                                    if s_i32_0 != 0 {
                                                        l196 = 1i32;
                                                        l197 = l29;
                                                        l198 = l193;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 25usize, l197, l198, host)?;
                                                        l199 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l200 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l200, 0u32, l196)?;
                                                        ops::i64_store(vm, 0, l200, 8u32, l199)?;
                                                        s_i32_0 = l200;
                                                    } else {
                                                        l201 = 0i32;
                                                        l202 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l203 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l203, 0u32, l201)?;
                                                        ops::i64_store(vm, 0, l203, 8u32, l202)?;
                                                        s_i32_0 = l203;
                                                    }
                                                }
                                                l204 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l204, 0u32)?;
                                                'blk_42: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l204, 8u32)?;
                                                        l205 = s_i64_0;
                                                        s_i64_0 = l205;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l206 = s_i64_0;
                                                l207 = l206;
                                                l208 = -1i64;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l207, l208, host)?;
                                                'blk_43: {
                                                    if s_i32_0 != 0 {
                                                        break 'blk_39;
                                                    } else {
                                                    }
                                                }
                                                l209 = l206;
                                                l210 = l209;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l26, host)?;
                                                l211 = s_i64_0;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l210, l211, host)?;
                                                'blk_44: {
                                                    if s_i32_0 != 0 {
                                                        l212 = 1i32;
                                                        l213 = l26;
                                                        l214 = l209;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l213, l214, host)?;
                                                        l215 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l216 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l216, 0u32, l212)?;
                                                        ops::i32_store(vm, 0, l216, 4u32, l215)?;
                                                        s_i32_0 = l216;
                                                    } else {
                                                        l217 = 0i32;
                                                        l218 = 0i64;
                                                        l219 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l220 = s_i32_0;
                                                        ops::i64_store(vm, 0, l220, 0u32, l218)?;
                                                        ops::i64_store(vm, 0, l220, 8u32, l219)?;
                                                        l221 = l220;
                                                        l222 = 0i64;
                                                        l223 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l224 = s_i32_0;
                                                        ops::i64_store(vm, 0, l224, 0u32, l222)?;
                                                        ops::i64_store(vm, 0, l224, 8u32, l223)?;
                                                        l225 = l224;
                                                        l226 = 0i64;
                                                        l227 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l228 = s_i32_0;
                                                        ops::i64_store(vm, 0, l228, 0u32, l226)?;
                                                        ops::i64_store(vm, 0, l228, 8u32, l227)?;
                                                        l229 = l228;
                                                        l230 = 0i64;
                                                        l231 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l232 = s_i32_0;
                                                        ops::i64_store(vm, 0, l232, 0u32, l230)?;
                                                        ops::i64_store(vm, 0, l232, 8u32, l231)?;
                                                        l233 = l232;
                                                        l234 = 0i32;
                                                        l235 = 0i32;
                                                        l236 = 0i32;
                                                        l237 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l238 = s_i32_0;
                                                        ops::i32_store(vm, 0, l238, 0u32, ops::i32_add(l238, 16i32))?;
                                                        ops::i32_store(vm, 0, l238, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l238, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l238, 12u32, 1i32)?;
                                                        l239 = l238;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l240 = s_i32_0;
                                                        ops::i32_store(vm, 0, l240, 0u32, ops::i32_add(l240, 16i32))?;
                                                        ops::i32_store(vm, 0, l240, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l240, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l240, 12u32, 1i32)?;
                                                        l241 = l240;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                                                        l242 = s_i32_0;
                                                        ops::i32_store(vm, 0, l242, 0u32, l221)?;
                                                        ops::i32_store(vm, 0, l242, 4u32, l225)?;
                                                        ops::i32_store(vm, 0, l242, 8u32, l229)?;
                                                        ops::i32_store(vm, 0, l242, 12u32, l233)?;
                                                        ops::i32_store8(vm, 0, l242, 16u32, l234)?;
                                                        ops::i32_store8(vm, 0, l242, 17u32, l235)?;
                                                        ops::i32_store8(vm, 0, l242, 18u32, l236)?;
                                                        ops::i32_store8(vm, 0, l242, 19u32, l237)?;
                                                        ops::i32_store(vm, 0, l242, 20u32, l239)?;
                                                        ops::i32_store(vm, 0, l242, 24u32, l241)?;
                                                        l243 = l242;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l244 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l244, 0u32, l217)?;
                                                        ops::i32_store(vm, 0, l244, 4u32, l243)?;
                                                        s_i32_0 = l244;
                                                    }
                                                }
                                                l245 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l245, 0u32)?;
                                                'blk_45: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l245, 4u32)?;
                                                        l246 = s_i32_0;
                                                        l247 = l189;
                                                        l248 = l246;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l247, l248, host)?;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l249 = l192;
                                                l250 = l249;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l28, host)?;
                                                l251 = s_i64_0;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l250, l251, host)?;
                                                'blk_46: {
                                                    if s_i32_0 != 0 {
                                                        l252 = 1i32;
                                                        l253 = l28;
                                                        l254 = l249;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 25usize, l253, l254, host)?;
                                                        l255 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l256 = s_i32_0;
                                                        vm.deduct_1(host)?;
                                                        ops::i32_store8(vm, 0, l256, 0u32, l252)?;
                                                        ops::i64_store(vm, 0, l256, 8u32, l255)?;
                                                        s_i32_0 = l256;
                                                    } else {
                                                        l257 = 0i32;
                                                        l258 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l259 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l259, 0u32, l257)?;
                                                        ops::i64_store(vm, 0, l259, 8u32, l258)?;
                                                        s_i32_0 = l259;
                                                    }
                                                }
                                                l260 = s_i32_0;
                                                vm.deduct_1(host)?;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l260, 0u32)?;
                                                'blk_47: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l260, 8u32)?;
                                                        l261 = s_i64_0;
                                                        s_i64_0 = l261;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l192 = s_i64_0;
                                                continue 'blk_40;
                                                break 'blk_40;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l189, host)?;
                                        l262 = s_i32_0;
                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l262, host)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
                                        l263 = s_i32_0;
                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l262, host)?;
                                        l264 = s_i64_0;
                                        'blk_48: {
                                            'blk_49: loop {
                                                vm.deduct_1(host)?;
                                                l265 = l264;
                                                l266 = 0i64;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l265, l266, host)?;
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    break 'blk_48;
                                                }
                                                l267 = l264;
                                                l268 = 1i64;
                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 26usize, l267, l268, host)?;
                                                l264 = s_i64_0;
                                                l269 = l262;
                                                l270 = l264;
                                                l271 = l270;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l269, host)?;
                                                l272 = s_i64_0;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l271, l272, host)?;
                                                'blk_50: {
                                                    if s_i32_0 != 0 {
                                                        l273 = 1i32;
                                                        l274 = l269;
                                                        l275 = l270;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l274, l275, host)?;
                                                        l276 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l277 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l277, 0u32, l273)?;
                                                        ops::i32_store(vm, 0, l277, 4u32, l276)?;
                                                        s_i32_0 = l277;
                                                    } else {
                                                        l278 = 0i32;
                                                        l279 = 0i64;
                                                        l280 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l281 = s_i32_0;
                                                        ops::i64_store(vm, 0, l281, 0u32, l279)?;
                                                        ops::i64_store(vm, 0, l281, 8u32, l280)?;
                                                        l282 = l281;
                                                        l283 = 0i64;
                                                        l284 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l285 = s_i32_0;
                                                        ops::i64_store(vm, 0, l285, 0u32, l283)?;
                                                        ops::i64_store(vm, 0, l285, 8u32, l284)?;
                                                        l286 = l285;
                                                        l287 = 0i64;
                                                        l288 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l289 = s_i32_0;
                                                        ops::i64_store(vm, 0, l289, 0u32, l287)?;
                                                        ops::i64_store(vm, 0, l289, 8u32, l288)?;
                                                        l290 = l289;
                                                        l291 = 0i64;
                                                        l292 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l293 = s_i32_0;
                                                        ops::i64_store(vm, 0, l293, 0u32, l291)?;
                                                        ops::i64_store(vm, 0, l293, 8u32, l292)?;
                                                        l294 = l293;
                                                        l295 = 0i32;
                                                        l296 = 0i32;
                                                        l297 = 0i32;
                                                        l298 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l299 = s_i32_0;
                                                        ops::i32_store(vm, 0, l299, 0u32, ops::i32_add(l299, 16i32))?;
                                                        ops::i32_store(vm, 0, l299, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l299, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l299, 12u32, 1i32)?;
                                                        l300 = l299;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l301 = s_i32_0;
                                                        ops::i32_store(vm, 0, l301, 0u32, ops::i32_add(l301, 16i32))?;
                                                        ops::i32_store(vm, 0, l301, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l301, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l301, 12u32, 1i32)?;
                                                        l302 = l301;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                                                        l303 = s_i32_0;
                                                        ops::i32_store(vm, 0, l303, 0u32, l282)?;
                                                        ops::i32_store(vm, 0, l303, 4u32, l286)?;
                                                        ops::i32_store(vm, 0, l303, 8u32, l290)?;
                                                        ops::i32_store(vm, 0, l303, 12u32, l294)?;
                                                        ops::i32_store8(vm, 0, l303, 16u32, l295)?;
                                                        ops::i32_store8(vm, 0, l303, 17u32, l296)?;
                                                        ops::i32_store8(vm, 0, l303, 18u32, l297)?;
                                                        ops::i32_store8(vm, 0, l303, 19u32, l298)?;
                                                        ops::i32_store(vm, 0, l303, 20u32, l300)?;
                                                        ops::i32_store(vm, 0, l303, 24u32, l302)?;
                                                        l304 = l303;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l305 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l305, 0u32, l278)?;
                                                        ops::i32_store(vm, 0, l305, 4u32, l304)?;
                                                        s_i32_0 = l305;
                                                    }
                                                }
                                                l306 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l306, 0u32)?;
                                                'blk_51: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l306, 4u32)?;
                                                        l307 = s_i32_0;
                                                        l308 = l263;
                                                        l309 = l307;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l308, l309, host)?;
                                                    } else {
                                                    }
                                                }
                                                continue 'blk_49;
                                                break 'blk_49;
                                            }
                                        }
                                        l310 = l14;
                                        l311 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l263, host)?;
                                        l312 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l313 = s_i32_0;
                                        ops::i32_store(vm, 0, l313, 0u32, ops::i32_add(l313, 16i32))?;
                                        ops::i32_store(vm, 0, l313, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l313, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l313, 12u32, 1i32)?;
                                        l314 = l313;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l315 = s_i32_0;
                                        ops::i32_store(vm, 0, l315, 0u32, l310)?;
                                        ops::i32_store8(vm, 0, l315, 4u32, l311)?;
                                        ops::i32_store(vm, 0, l315, 8u32, l312)?;
                                        ops::i32_store(vm, 0, l315, 12u32, l314)?;
                                        l316 = l315;
                                        return Ok(l316);
                                    } else {
                                    }
                                }
                                l317 = l14;
                                s_i32_0 = ops::i32_load(vm, 0, l181, 12u32)?;
                                l318 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l317, l318, host)?;
                                l319 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l319, 0u32)?;
                                l14 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l319, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                'blk_52: {
                                    if s_i32_0 != 0 {
                                        l320 = l14;
                                        l321 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l322 = s_i32_0;
                                        ops::i32_store(vm, 0, l322, 0u32, ops::i32_add(l322, 16i32))?;
                                        ops::i32_store(vm, 0, l322, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l322, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l322, 12u32, 1i32)?;
                                        l323 = l322;
                                        s_i32_0 = ops::i32_load(vm, 0, l319, 12u32)?;
                                        l324 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l325 = s_i32_0;
                                        ops::i32_store(vm, 0, l325, 0u32, l320)?;
                                        ops::i32_store8(vm, 0, l325, 4u32, l321)?;
                                        ops::i32_store(vm, 0, l325, 8u32, l323)?;
                                        ops::i32_store(vm, 0, l325, 12u32, l324)?;
                                        l326 = l325;
                                        return Ok(l326);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l319, 8u32)?;
                                l327 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l327, 0u32)?;
                                l328 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l327, 4u32)?;
                                l329 = s_i32_0;
                                l330 = 0i32;
                                'blk_53: {
                                    'blk_54: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l330, l329) != 0 {
                                            break 'blk_53;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l328, ops::i32_mul(l330, 4i32)), 0u32)?;
                                        l331 = s_i32_0;
                                        'blk_55: {
                                            l332 = 0i32;
                                            l333 = 0i64;
                                            'blk_56: {
                                                'blk_57: loop {
                                                    vm.deduct_1(host)?;
                                                    l334 = l333;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l30, host)?;
                                                    l335 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l334, l335, host)?;
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        break 'blk_56;
                                                    }
                                                    l336 = l333;
                                                    l337 = l336;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l30, host)?;
                                                    l338 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l337, l338, host)?;
                                                    'blk_58: {
                                                        if s_i32_0 != 0 {
                                                            l339 = 1i32;
                                                            l340 = l30;
                                                            l341 = l336;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l340, l341, host)?;
                                                            l342 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l343 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l343, 0u32, l339)?;
                                                            ops::i32_store(vm, 0, l343, 4u32, l342)?;
                                                            s_i32_0 = l343;
                                                        } else {
                                                            l344 = 0i32;
                                                            l345 = 0i64;
                                                            l346 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l347 = s_i32_0;
                                                            ops::i64_store(vm, 0, l347, 0u32, l345)?;
                                                            ops::i64_store(vm, 0, l347, 8u32, l346)?;
                                                            l348 = l347;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l349 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l349, 0u32, l344)?;
                                                            ops::i32_store(vm, 0, l349, 4u32, l348)?;
                                                            s_i32_0 = l349;
                                                        }
                                                    }
                                                    l350 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l350, 0u32)?;
                                                    'blk_59: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l350, 4u32)?;
                                                            l351 = s_i32_0;
                                                            s_i32_0 = l351;
                                                        } else {
                                                            break 'blk_56;
                                                        }
                                                    }
                                                    l352 = s_i32_0;
                                                    l353 = l352;
                                                    l354 = l331;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l353, l354, host)?;
                                                    'blk_60: {
                                                        if s_i32_0 != 0 {
                                                            l332 = 1i32;
                                                            break 'blk_56;
                                                        } else {
                                                        }
                                                    }
                                                    l355 = l333;
                                                    l356 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l355, l356, host)?;
                                                    l333 = s_i64_0;
                                                    continue 'blk_57;
                                                    break 'blk_57;
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l332, host)?;
                                            'blk_61: {
                                                if s_i32_0 != 0 {
                                                    l357 = l30;
                                                    l358 = l331;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l357, l358, host)?;
                                                    l359 = l27;
                                                    l360 = l331;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l359, l360, host)?;
                                                    l361 = l28;
                                                    l362 = l69;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l361, l362, host)?;
                                                    l363 = l29;
                                                    l364 = l182;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l363, l364, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l330 = ops::i32_add(l330, 1i32);
                                        continue 'blk_54;
                                        break 'blk_54;
                                    }
                                }
                            }
                            vm.deduct_1(host)?;
                            l165 = ops::i32_add(l165, 1i32);
                            continue 'blk_34;
                            break 'blk_34;
                        }
                    }
                } else {
                }
            }
            l365 = l69;
            l366 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l365, l366, host)?;
            l69 = s_i64_0;
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l367 = l14;
    l368 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l369 = s_i32_0;
    ops::i32_store(vm, 0, l369, 0u32, ops::i32_add(l369, 16i32))?;
    ops::i32_store(vm, 0, l369, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l369, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l369, 12u32, 1i32)?;
    l370 = l369;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l371 = s_i32_0;
    ops::i32_store(vm, 0, l371, 0u32, ops::i32_add(l371, 16i32))?;
    ops::i32_store(vm, 0, l371, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l371, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l371, 12u32, 1i32)?;
    l372 = l371;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l373 = s_i32_0;
    ops::i32_store(vm, 0, l373, 0u32, l367)?;
    ops::i32_store8(vm, 0, l373, 4u32, l368)?;
    ops::i32_store(vm, 0, l373, 8u32, l370)?;
    ops::i32_store(vm, 0, l373, 12u32, l372)?;
    l374 = l373;
    return Ok(l374);
    }

    #[inline(never)]
    pub fn f_a2441953b607(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                                    'blk_21: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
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
                                                    'blk_23: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l86 = l12;
                                                            l87 = 2197i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l86, l87, host)?;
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
            vm.deduct_1(host)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    l88 = l4;
                    l89 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l88, l89, host)?;
                    l4 = s_i64_0;
                    l90 = l4;
                    l91 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l90, l91, host)?;
                    'blk_25: {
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
                    'blk_26: {
                        if s_i32_0 != 0 {
                            l98 = l0;
                            l99 = l4;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l98, l99, host)?;
                            l100 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 0u32)?;
                            'blk_27: {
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
                } else {
                }
            }
            l104 = l12;
            l105 = 2202i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l104, l105, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    l106 = l4;
                    l107 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l106, l107, host)?;
                    l4 = s_i64_0;
                    l108 = l4;
                    l109 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l108, l109, host)?;
                    'blk_29: {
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
                            'blk_30: {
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
                                    let __call_res = Self::f_a2441953b607(vm, dispatch, g_map, c_map, l122, l123, l124, host);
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
                            'blk_31: {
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
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    l136 = l0;
                                    l137 = l4;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l136, l137, host)?;
                                    l138 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
                                    'blk_33: {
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
    pub fn f_9bd4b842f08b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    l5 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l9 = l8;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l4 = s_i32_0;
        } else {
        }
    }
    l10 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l10, host)?;
    l11 = s_i32_0;
    l12 = l3;
    l13 = l11;
    l14 = l2;
    let __t0 = l12;
    let __t1 = l13;
    let __t2 = l14;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_9bd4b842f08b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9bd4b842f08b_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
