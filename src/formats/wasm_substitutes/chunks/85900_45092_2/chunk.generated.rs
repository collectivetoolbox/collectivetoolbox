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

//! Generated native Rust WebAssembly substitute chunk `85900_45092_2`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_9fe4caba7bbc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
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
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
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
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i64 = 0i64;
    let mut l184: i64 = 0i64;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i64 = 0i64;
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
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut l207: i64 = 0i64;
    let mut l208: i64 = 0i64;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i64 = 0i64;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
    let mut l220: i64 = 0i64;
    let mut l221: i32 = 0i32;
    let mut l222: i64 = 0i64;
    let mut l223: i64 = 0i64;
    let mut l224: i32 = 0i32;
    let mut l225: i64 = 0i64;
    let mut l226: i64 = 0i64;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i32 = 0i32;
    let mut l231: i64 = 0i64;
    let mut l232: i64 = 0i64;
    let mut l233: i32 = 0i32;
    let mut l234: i64 = 0i64;
    let mut l235: i64 = 0i64;
    let mut l236: i32 = 0i32;
    let mut l237: i64 = 0i64;
    let mut l238: i64 = 0i64;
    let mut l239: i32 = 0i32;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut l243: i64 = 0i64;
    let mut l244: i64 = 0i64;
    let mut l245: i32 = 0i32;
    let mut l246: i64 = 0i64;
    let mut l247: i64 = 0i64;
    let mut l248: i32 = 0i32;
    let mut l249: i64 = 0i64;
    let mut l250: i64 = 0i64;
    let mut l251: i32 = 0i32;
    let mut l252: i64 = 0i64;
    let mut l253: i64 = 0i64;
    let mut l254: i32 = 0i32;
    let mut l255: i64 = 0i64;
    let mut l256: i64 = 0i64;
    let mut l257: i32 = 0i32;
    let mut l258: i64 = 0i64;
    let mut l259: i64 = 0i64;
    let mut l260: i32 = 0i32;
    let mut l261: i64 = 0i64;
    let mut l262: i64 = 0i64;
    let mut l263: i32 = 0i32;
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
    let mut l266: i32 = 0i32;
    let mut l267: i64 = 0i64;
    let mut l268: i64 = 0i64;
    let mut l269: i32 = 0i32;
    let mut l270: i64 = 0i64;
    let mut l271: i64 = 0i64;
    let mut l272: i32 = 0i32;
    let mut l273: i64 = 0i64;
    let mut l274: i64 = 0i64;
    let mut l275: i32 = 0i32;
    let mut l276: i64 = 0i64;
    let mut l277: i64 = 0i64;
    let mut l278: i32 = 0i32;
    let mut l279: i64 = 0i64;
    let mut l280: i64 = 0i64;
    let mut l281: i32 = 0i32;
    let mut l282: i64 = 0i64;
    let mut l283: i64 = 0i64;
    let mut l284: i32 = 0i32;
    let mut l285: i64 = 0i64;
    let mut l286: i64 = 0i64;
    let mut l287: i32 = 0i32;
    let mut l288: i64 = 0i64;
    let mut l289: i64 = 0i64;
    let mut l290: i32 = 0i32;
    let mut l291: i64 = 0i64;
    let mut l292: i64 = 0i64;
    let mut l293: i32 = 0i32;
    let mut l294: i64 = 0i64;
    let mut l295: i64 = 0i64;
    let mut l296: i32 = 0i32;
    let mut l297: i64 = 0i64;
    let mut l298: i64 = 0i64;
    let mut l299: i32 = 0i32;
    let mut l300: i64 = 0i64;
    let mut l301: i64 = 0i64;
    let mut l302: i32 = 0i32;
    let mut l303: i64 = 0i64;
    let mut l304: i64 = 0i64;
    let mut l305: i32 = 0i32;
    let mut l306: i64 = 0i64;
    let mut l307: i64 = 0i64;
    let mut l308: i32 = 0i32;
    let mut l309: i64 = 0i64;
    let mut l310: i64 = 0i64;
    let mut l311: i32 = 0i32;
    let mut l312: i64 = 0i64;
    let mut l313: i64 = 0i64;
    let mut l314: i32 = 0i32;
    let mut l315: i64 = 0i64;
    let mut l316: i64 = 0i64;
    let mut l317: i32 = 0i32;
    let mut l318: i64 = 0i64;
    let mut l319: i64 = 0i64;
    let mut l320: i32 = 0i32;
    let mut l321: i64 = 0i64;
    let mut l322: i64 = 0i64;
    let mut l323: i32 = 0i32;
    let mut l324: i64 = 0i64;
    let mut l325: i64 = 0i64;
    let mut l326: i32 = 0i32;
    let mut l327: i64 = 0i64;
    let mut l328: i64 = 0i64;
    let mut l329: i32 = 0i32;
    let mut l330: i64 = 0i64;
    let mut l331: i64 = 0i64;
    let mut l332: i32 = 0i32;
    let mut l333: i64 = 0i64;
    let mut l334: i64 = 0i64;
    let mut l335: i32 = 0i32;
    let mut l336: i64 = 0i64;
    let mut l337: i64 = 0i64;
    let mut l338: i32 = 0i32;
    let mut l339: i64 = 0i64;
    let mut l340: i64 = 0i64;
    let mut l341: i32 = 0i32;
    let mut l342: i64 = 0i64;
    let mut l343: i64 = 0i64;
    let mut l344: i32 = 0i32;
    let mut l345: i64 = 0i64;
    let mut l346: i64 = 0i64;
    let mut l347: i32 = 0i32;
    let mut l348: i64 = 0i64;
    let mut l349: i64 = 0i64;
    let mut l350: i32 = 0i32;
    let mut l351: i64 = 0i64;
    let mut l352: i64 = 0i64;
    let mut l353: i32 = 0i32;
    let mut l354: i64 = 0i64;
    let mut l355: i64 = 0i64;
    let mut l356: i32 = 0i32;
    let mut l357: i64 = 0i64;
    let mut l358: i64 = 0i64;
    let mut l359: i32 = 0i32;
    let mut l360: i64 = 0i64;
    let mut l361: i64 = 0i64;
    let mut l362: i32 = 0i32;
    let mut l363: i64 = 0i64;
    let mut l364: i64 = 0i64;
    let mut l365: i32 = 0i32;
    let mut l366: i64 = 0i64;
    let mut l367: i64 = 0i64;
    let mut l368: i32 = 0i32;
    let mut l369: i64 = 0i64;
    let mut l370: i64 = 0i64;
    let mut l371: i32 = 0i32;
    let mut l372: i64 = 0i64;
    let mut l373: i64 = 0i64;
    let mut l374: i32 = 0i32;
    let mut l375: i64 = 0i64;
    let mut l376: i64 = 0i64;
    let mut l377: i32 = 0i32;
    let mut l378: i64 = 0i64;
    let mut l379: i64 = 0i64;
    let mut l380: i32 = 0i32;
    let mut l381: i64 = 0i64;
    let mut l382: i64 = 0i64;
    let mut l383: i32 = 0i32;
    let mut l384: i64 = 0i64;
    let mut l385: i64 = 0i64;
    let mut l386: i32 = 0i32;
    let mut l387: i64 = 0i64;
    let mut l388: i64 = 0i64;
    let mut l389: i32 = 0i32;
    let mut l390: i64 = 0i64;
    let mut l391: i64 = 0i64;
    let mut l392: i32 = 0i32;
    let mut l393: i64 = 0i64;
    let mut l394: i64 = 0i64;
    let mut l395: i32 = 0i32;
    let mut l396: i64 = 0i64;
    let mut l397: i64 = 0i64;
    let mut l398: i32 = 0i32;
    let mut l399: i64 = 0i64;
    let mut l400: i64 = 0i64;
    let mut l401: i32 = 0i32;
    let mut l402: i64 = 0i64;
    let mut l403: i64 = 0i64;
    let mut l404: i32 = 0i32;
    let mut l405: i64 = 0i64;
    let mut l406: i64 = 0i64;
    let mut l407: i32 = 0i32;
    let mut l408: i64 = 0i64;
    let mut l409: i64 = 0i64;
    let mut l410: i32 = 0i32;
    let mut l411: i64 = 0i64;
    let mut l412: i64 = 0i64;
    let mut l413: i32 = 0i32;
    let mut l414: i64 = 0i64;
    let mut l415: i64 = 0i64;
    let mut l416: i32 = 0i32;
    let mut l417: i64 = 0i64;
    let mut l418: i64 = 0i64;
    let mut l419: i32 = 0i32;
    let mut l420: i64 = 0i64;
    let mut l421: i64 = 0i64;
    let mut l422: i32 = 0i32;
    let mut l423: i64 = 0i64;
    let mut l424: i64 = 0i64;
    let mut l425: i32 = 0i32;
    let mut l426: i64 = 0i64;
    let mut l427: i64 = 0i64;
    let mut l428: i32 = 0i32;
    let mut l429: i64 = 0i64;
    let mut l430: i64 = 0i64;
    let mut l431: i32 = 0i32;
    let mut l432: i64 = 0i64;
    let mut l433: i64 = 0i64;
    let mut l434: i32 = 0i32;
    let mut l435: i64 = 0i64;
    let mut l436: i64 = 0i64;
    let mut l437: i32 = 0i32;
    let mut l438: i64 = 0i64;
    let mut l439: i64 = 0i64;
    let mut l440: i32 = 0i32;
    let mut l441: i64 = 0i64;
    let mut l442: i64 = 0i64;
    let mut l443: i32 = 0i32;
    let mut l444: i64 = 0i64;
    let mut l445: i64 = 0i64;
    let mut l446: i32 = 0i32;
    let mut l447: i64 = 0i64;
    let mut l448: i64 = 0i64;
    let mut l449: i32 = 0i32;
    let mut l450: i64 = 0i64;
    let mut l451: i64 = 0i64;
    let mut l452: i32 = 0i32;
    let mut l453: i64 = 0i64;
    let mut l454: i64 = 0i64;
    let mut l455: i32 = 0i32;
    let mut l456: i64 = 0i64;
    let mut l457: i64 = 0i64;
    let mut l458: i32 = 0i32;
    let mut l459: i64 = 0i64;
    let mut l460: i64 = 0i64;
    let mut l461: i32 = 0i32;
    let mut l462: i64 = 0i64;
    let mut l463: i64 = 0i64;
    let mut l464: i32 = 0i32;
    let mut l465: i64 = 0i64;
    let mut l466: i64 = 0i64;
    let mut l467: i32 = 0i32;
    let mut l468: i64 = 0i64;
    let mut l469: i64 = 0i64;
    let mut l470: i32 = 0i32;
    let mut l471: i64 = 0i64;
    let mut l472: i64 = 0i64;
    let mut l473: i32 = 0i32;
    let mut l474: i64 = 0i64;
    let mut l475: i64 = 0i64;
    let mut l476: i32 = 0i32;
    let mut l477: i64 = 0i64;
    let mut l478: i64 = 0i64;
    let mut l479: i32 = 0i32;
    let mut l480: i64 = 0i64;
    let mut l481: i64 = 0i64;
    let mut l482: i32 = 0i32;
    let mut l483: i64 = 0i64;
    let mut l484: i64 = 0i64;
    let mut l485: i32 = 0i32;
    let mut l486: i64 = 0i64;
    let mut l487: i64 = 0i64;
    let mut l488: i32 = 0i32;
    let mut l489: i64 = 0i64;
    let mut l490: i64 = 0i64;
    let mut l491: i32 = 0i32;
    let mut l492: i64 = 0i64;
    let mut l493: i64 = 0i64;
    let mut l494: i32 = 0i32;
    let mut l495: i64 = 0i64;
    let mut l496: i64 = 0i64;
    let mut l497: i32 = 0i32;
    let mut l498: i64 = 0i64;
    let mut l499: i64 = 0i64;
    let mut l500: i32 = 0i32;
    let mut l501: i64 = 0i64;
    let mut l502: i64 = 0i64;
    let mut l503: i32 = 0i32;
    let mut l504: i64 = 0i64;
    let mut l505: i64 = 0i64;
    let mut l506: i32 = 0i32;
    let mut l507: i64 = 0i64;
    let mut l508: i64 = 0i64;
    let mut l509: i32 = 0i32;
    let mut l510: i64 = 0i64;
    let mut l511: i64 = 0i64;
    let mut l512: i32 = 0i32;
    let mut l513: i64 = 0i64;
    let mut l514: i64 = 0i64;
    let mut l515: i32 = 0i32;
    let mut l516: i64 = 0i64;
    let mut l517: i64 = 0i64;
    let mut l518: i32 = 0i32;
    let mut l519: i64 = 0i64;
    let mut l520: i64 = 0i64;
    let mut l521: i32 = 0i32;
    let mut l522: i64 = 0i64;
    let mut l523: i64 = 0i64;
    let mut l524: i32 = 0i32;
    let mut l525: i64 = 0i64;
    let mut l526: i64 = 0i64;
    let mut l527: i32 = 0i32;
    let mut l528: i64 = 0i64;
    let mut l529: i64 = 0i64;
    let mut l530: i32 = 0i32;
    let mut l531: i64 = 0i64;
    let mut l532: i64 = 0i64;
    let mut l533: i32 = 0i32;
    let mut l534: i64 = 0i64;
    let mut l535: i64 = 0i64;
    let mut l536: i32 = 0i32;
    let mut l537: i64 = 0i64;
    let mut l538: i64 = 0i64;
    let mut l539: i32 = 0i32;
    let mut l540: i64 = 0i64;
    let mut l541: i64 = 0i64;
    let mut l542: i32 = 0i32;
    let mut l543: i64 = 0i64;
    let mut l544: i64 = 0i64;
    let mut l545: i32 = 0i32;
    let mut l546: i64 = 0i64;
    let mut l547: i64 = 0i64;
    let mut l548: i32 = 0i32;
    let mut l549: i64 = 0i64;
    let mut l550: i64 = 0i64;
    let mut l551: i32 = 0i32;
    let mut l552: i64 = 0i64;
    let mut l553: i64 = 0i64;
    let mut l554: i32 = 0i32;
    let mut l555: i64 = 0i64;
    let mut l556: i64 = 0i64;
    let mut l557: i32 = 0i32;
    let mut l558: i64 = 0i64;
    let mut l559: i64 = 0i64;
    let mut l560: i32 = 0i32;
    let mut l561: i64 = 0i64;
    let mut l562: i64 = 0i64;
    let mut l563: i32 = 0i32;
    let mut l564: i64 = 0i64;
    let mut l565: i64 = 0i64;
    let mut l566: i32 = 0i32;
    let mut l567: i64 = 0i64;
    let mut l568: i64 = 0i64;
    let mut l569: i32 = 0i32;
    let mut l570: i64 = 0i64;
    let mut l571: i64 = 0i64;
    let mut l572: i32 = 0i32;
    let mut l573: i64 = 0i64;
    let mut l574: i64 = 0i64;
    let mut l575: i32 = 0i32;
    let mut l576: i64 = 0i64;
    let mut l577: i64 = 0i64;
    let mut l578: i32 = 0i32;
    let mut l579: i64 = 0i64;
    let mut l580: i64 = 0i64;
    let mut l581: i32 = 0i32;
    let mut l582: i64 = 0i64;
    let mut l583: i64 = 0i64;
    let mut l584: i32 = 0i32;
    let mut l585: i64 = 0i64;
    let mut l586: i64 = 0i64;
    let mut l587: i32 = 0i32;
    let mut l588: i64 = 0i64;
    let mut l589: i64 = 0i64;
    let mut l590: i32 = 0i32;
    let mut l591: i64 = 0i64;
    let mut l592: i64 = 0i64;
    let mut l593: i32 = 0i32;
    let mut l594: i64 = 0i64;
    let mut l595: i64 = 0i64;
    let mut l596: i32 = 0i32;
    let mut l597: i64 = 0i64;
    let mut l598: i64 = 0i64;
    let mut l599: i32 = 0i32;
    let mut l600: i64 = 0i64;
    let mut l601: i64 = 0i64;
    let mut l602: i32 = 0i32;
    let mut l603: i64 = 0i64;
    let mut l604: i64 = 0i64;
    let mut l605: i32 = 0i32;
    let mut l606: i64 = 0i64;
    let mut l607: i64 = 0i64;
    let mut l608: i32 = 0i32;
    let mut l609: i64 = 0i64;
    let mut l610: i64 = 0i64;
    let mut l611: i32 = 0i32;
    let mut l612: i64 = 0i64;
    let mut l613: i64 = 0i64;
    let mut l614: i32 = 0i32;
    let mut l615: i64 = 0i64;
    let mut l616: i64 = 0i64;
    let mut l617: i32 = 0i32;
    let mut l618: i64 = 0i64;
    let mut l619: i64 = 0i64;
    let mut l620: i32 = 0i32;
    let mut l621: i64 = 0i64;
    let mut l622: i64 = 0i64;
    let mut l623: i32 = 0i32;
    let mut l624: i64 = 0i64;
    let mut l625: i64 = 0i64;
    let mut l626: i32 = 0i32;
    let mut l627: i64 = 0i64;
    let mut l628: i64 = 0i64;
    let mut l629: i32 = 0i32;
    let mut l630: i64 = 0i64;
    let mut l631: i64 = 0i64;
    let mut l632: i32 = 0i32;
    let mut l633: i64 = 0i64;
    let mut l634: i64 = 0i64;
    let mut l635: i32 = 0i32;
    let mut l636: i64 = 0i64;
    let mut l637: i64 = 0i64;
    let mut l638: i32 = 0i32;
    let mut l639: i64 = 0i64;
    let mut l640: i64 = 0i64;
    let mut l641: i32 = 0i32;
    let mut l642: i64 = 0i64;
    let mut l643: i64 = 0i64;
    let mut l644: i32 = 0i32;
    let mut l645: i64 = 0i64;
    let mut l646: i64 = 0i64;
    let mut l647: i32 = 0i32;
    let mut l648: i64 = 0i64;
    let mut l649: i64 = 0i64;
    let mut l650: i32 = 0i32;
    let mut l651: i64 = 0i64;
    let mut l652: i64 = 0i64;
    let mut l653: i32 = 0i32;
    let mut l654: i64 = 0i64;
    let mut l655: i64 = 0i64;
    let mut l656: i32 = 0i32;
    let mut l657: i64 = 0i64;
    let mut l658: i64 = 0i64;
    let mut l659: i32 = 0i32;
    let mut l660: i64 = 0i64;
    let mut l661: i64 = 0i64;
    let mut l662: i32 = 0i32;
    let mut l663: i64 = 0i64;
    let mut l664: i64 = 0i64;
    let mut l665: i32 = 0i32;
    let mut l666: i64 = 0i64;
    let mut l667: i64 = 0i64;
    let mut l668: i32 = 0i32;
    let mut l669: i64 = 0i64;
    let mut l670: i64 = 0i64;
    let mut l671: i32 = 0i32;
    let mut l672: i64 = 0i64;
    let mut l673: i64 = 0i64;
    let mut l674: i32 = 0i32;
    let mut l675: i64 = 0i64;
    let mut l676: i64 = 0i64;
    let mut l677: i32 = 0i32;
    let mut l678: i64 = 0i64;
    let mut l679: i64 = 0i64;
    let mut l680: i32 = 0i32;
    let mut l681: i64 = 0i64;
    let mut l682: i64 = 0i64;
    let mut l683: i32 = 0i32;
    let mut l684: i64 = 0i64;
    let mut l685: i64 = 0i64;
    let mut l686: i32 = 0i32;
    let mut l687: i64 = 0i64;
    let mut l688: i64 = 0i64;
    let mut l689: i32 = 0i32;
    let mut l690: i64 = 0i64;
    let mut l691: i64 = 0i64;
    let mut l692: i32 = 0i32;
    let mut l693: i64 = 0i64;
    let mut l694: i64 = 0i64;
    let mut l695: i32 = 0i32;
    let mut l696: i64 = 0i64;
    let mut l697: i64 = 0i64;
    let mut l698: i32 = 0i32;
    let mut l699: i64 = 0i64;
    let mut l700: i64 = 0i64;
    let mut l701: i32 = 0i32;
    let mut l702: i64 = 0i64;
    let mut l703: i64 = 0i64;
    let mut l704: i32 = 0i32;
    let mut l705: i64 = 0i64;
    let mut l706: i64 = 0i64;
    let mut l707: i32 = 0i32;
    let mut l708: i64 = 0i64;
    let mut l709: i64 = 0i64;
    let mut l710: i32 = 0i32;
    let mut l711: i64 = 0i64;
    let mut l712: i64 = 0i64;
    let mut l713: i32 = 0i32;
    let mut l714: i64 = 0i64;
    let mut l715: i64 = 0i64;
    let mut l716: i32 = 0i32;
    let mut l717: i64 = 0i64;
    let mut l718: i64 = 0i64;
    let mut l719: i32 = 0i32;
    let mut l720: i64 = 0i64;
    let mut l721: i64 = 0i64;
    let mut l722: i32 = 0i32;
    let mut l723: i64 = 0i64;
    let mut l724: i64 = 0i64;
    let mut l725: i32 = 0i32;
    let mut l726: i64 = 0i64;
    let mut l727: i64 = 0i64;
    let mut l728: i32 = 0i32;
    let mut l729: i64 = 0i64;
    let mut l730: i64 = 0i64;
    let mut l731: i32 = 0i32;
    let mut l732: i64 = 0i64;
    let mut l733: i64 = 0i64;
    let mut l734: i32 = 0i32;
    let mut l735: i64 = 0i64;
    let mut l736: i64 = 0i64;
    let mut l737: i32 = 0i32;
    let mut l738: i64 = 0i64;
    let mut l739: i64 = 0i64;
    let mut l740: i32 = 0i32;
    let mut l741: i64 = 0i64;
    let mut l742: i64 = 0i64;
    let mut l743: i32 = 0i32;
    let mut l744: i64 = 0i64;
    let mut l745: i64 = 0i64;
    let mut l746: i32 = 0i32;
    let mut l747: i64 = 0i64;
    let mut l748: i64 = 0i64;
    let mut l749: i32 = 0i32;
    let mut l750: i64 = 0i64;
    let mut l751: i64 = 0i64;
    let mut l752: i32 = 0i32;
    let mut l753: i64 = 0i64;
    let mut l754: i64 = 0i64;
    let mut l755: i32 = 0i32;
    let mut l756: i64 = 0i64;
    let mut l757: i64 = 0i64;
    let mut l758: i32 = 0i32;
    let mut l759: i64 = 0i64;
    let mut l760: i64 = 0i64;
    let mut l761: i32 = 0i32;
    let mut l762: i64 = 0i64;
    let mut l763: i64 = 0i64;
    let mut l764: i32 = 0i32;
    let mut l765: i64 = 0i64;
    let mut l766: i64 = 0i64;
    let mut l767: i32 = 0i32;
    let mut l768: i64 = 0i64;
    let mut l769: i64 = 0i64;
    let mut l770: i32 = 0i32;
    let mut l771: i64 = 0i64;
    let mut l772: i64 = 0i64;
    let mut l773: i32 = 0i32;
    let mut l774: i64 = 0i64;
    let mut l775: i64 = 0i64;
    let mut l776: i32 = 0i32;
    let mut l777: i64 = 0i64;
    let mut l778: i64 = 0i64;
    let mut l779: i32 = 0i32;
    let mut l780: i64 = 0i64;
    let mut l781: i64 = 0i64;
    let mut l782: i32 = 0i32;
    let mut l783: i64 = 0i64;
    let mut l784: i64 = 0i64;
    let mut l785: i32 = 0i32;
    let mut l786: i64 = 0i64;
    let mut l787: i64 = 0i64;
    let mut l788: i32 = 0i32;
    let mut l789: i64 = 0i64;
    let mut l790: i64 = 0i64;
    let mut l791: i32 = 0i32;
    let mut l792: i64 = 0i64;
    let mut l793: i64 = 0i64;
    let mut l794: i32 = 0i32;
    let mut l795: i64 = 0i64;
    let mut l796: i64 = 0i64;
    let mut l797: i32 = 0i32;
    let mut l798: i64 = 0i64;
    let mut l799: i64 = 0i64;
    let mut l800: i32 = 0i32;
    let mut l801: i64 = 0i64;
    let mut l802: i64 = 0i64;
    let mut l803: i32 = 0i32;
    let mut l804: i64 = 0i64;
    let mut l805: i64 = 0i64;
    let mut l806: i32 = 0i32;
    let mut l807: i64 = 0i64;
    let mut l808: i64 = 0i64;
    let mut l809: i32 = 0i32;
    let mut l810: i64 = 0i64;
    let mut l811: i64 = 0i64;
    let mut l812: i32 = 0i32;
    let mut l813: i64 = 0i64;
    let mut l814: i64 = 0i64;
    let mut l815: i32 = 0i32;
    let mut l816: i64 = 0i64;
    let mut l817: i64 = 0i64;
    let mut l818: i32 = 0i32;
    let mut l819: i64 = 0i64;
    let mut l820: i64 = 0i64;
    let mut l821: i32 = 0i32;
    let mut l822: i64 = 0i64;
    let mut l823: i64 = 0i64;
    let mut l824: i32 = 0i32;
    let mut l825: i64 = 0i64;
    let mut l826: i64 = 0i64;
    let mut l827: i32 = 0i32;
    let mut l828: i64 = 0i64;
    let mut l829: i64 = 0i64;
    let mut l830: i32 = 0i32;
    let mut l831: i64 = 0i64;
    let mut l832: i64 = 0i64;
    let mut l833: i32 = 0i32;
    let mut l834: i64 = 0i64;
    let mut l835: i64 = 0i64;
    let mut l836: i32 = 0i32;
    let mut l837: i64 = 0i64;
    let mut l838: i64 = 0i64;
    let mut l839: i32 = 0i32;
    let mut l840: i64 = 0i64;
    let mut l841: i64 = 0i64;
    let mut l842: i32 = 0i32;
    let mut l843: i64 = 0i64;
    let mut l844: i64 = 0i64;
    let mut l845: i32 = 0i32;
    let mut l846: i64 = 0i64;
    let mut l847: i64 = 0i64;
    let mut l848: i32 = 0i32;
    let mut l849: i64 = 0i64;
    let mut l850: i64 = 0i64;
    let mut l851: i32 = 0i32;
    let mut l852: i64 = 0i64;
    let mut l853: i64 = 0i64;
    let mut l854: i32 = 0i32;
    let mut l855: i64 = 0i64;
    let mut l856: i64 = 0i64;
    let mut l857: i32 = 0i32;
    let mut l858: i64 = 0i64;
    let mut l859: i64 = 0i64;
    let mut l860: i32 = 0i32;
    let mut l861: i64 = 0i64;
    let mut l862: i64 = 0i64;
    let mut l863: i32 = 0i32;
    let mut l864: i64 = 0i64;
    let mut l865: i64 = 0i64;
    let mut l866: i32 = 0i32;
    let mut l867: i64 = 0i64;
    let mut l868: i64 = 0i64;
    let mut l869: i32 = 0i32;
    let mut l870: i64 = 0i64;
    let mut l871: i64 = 0i64;
    let mut l872: i32 = 0i32;
    let mut l873: i64 = 0i64;
    let mut l874: i64 = 0i64;
    let mut l875: i32 = 0i32;
    let mut l876: i64 = 0i64;
    let mut l877: i64 = 0i64;
    let mut l878: i32 = 0i32;
    let mut l879: i64 = 0i64;
    let mut l880: i64 = 0i64;
    let mut l881: i32 = 0i32;
    let mut l882: i64 = 0i64;
    let mut l883: i64 = 0i64;
    let mut l884: i32 = 0i32;
    let mut l885: i64 = 0i64;
    let mut l886: i64 = 0i64;
    let mut l887: i32 = 0i32;
    let mut l888: i64 = 0i64;
    let mut l889: i64 = 0i64;
    let mut l890: i32 = 0i32;
    let mut l891: i64 = 0i64;
    let mut l892: i64 = 0i64;
    let mut l893: i32 = 0i32;
    let mut l894: i64 = 0i64;
    let mut l895: i64 = 0i64;
    let mut l896: i32 = 0i32;
    let mut l897: i64 = 0i64;
    let mut l898: i64 = 0i64;
    let mut l899: i32 = 0i32;
    let mut l900: i64 = 0i64;
    let mut l901: i64 = 0i64;
    let mut l902: i32 = 0i32;
    let mut l903: i64 = 0i64;
    let mut l904: i64 = 0i64;
    let mut l905: i32 = 0i32;
    let mut l906: i64 = 0i64;
    let mut l907: i64 = 0i64;
    let mut l908: i32 = 0i32;
    let mut l909: i64 = 0i64;
    let mut l910: i64 = 0i64;
    let mut l911: i32 = 0i32;
    let mut l912: i64 = 0i64;
    let mut l913: i64 = 0i64;
    let mut l914: i32 = 0i32;
    let mut l915: i64 = 0i64;
    let mut l916: i64 = 0i64;
    let mut l917: i32 = 0i32;
    let mut l918: i64 = 0i64;
    let mut l919: i64 = 0i64;
    let mut l920: i32 = 0i32;
    let mut l921: i64 = 0i64;
    let mut l922: i64 = 0i64;
    let mut l923: i32 = 0i32;
    let mut l924: i64 = 0i64;
    let mut l925: i64 = 0i64;
    let mut l926: i32 = 0i32;
    let mut l927: i64 = 0i64;
    let mut l928: i64 = 0i64;
    let mut l929: i32 = 0i32;
    let mut l930: i64 = 0i64;
    let mut l931: i64 = 0i64;
    let mut l932: i32 = 0i32;
    let mut l933: i64 = 0i64;
    let mut l934: i64 = 0i64;
    let mut l935: i32 = 0i32;
    let mut l936: i64 = 0i64;
    let mut l937: i64 = 0i64;
    let mut l938: i32 = 0i32;
    let mut l939: i64 = 0i64;
    let mut l940: i64 = 0i64;
    let mut l941: i32 = 0i32;
    let mut l942: i64 = 0i64;
    let mut l943: i64 = 0i64;
    let mut l944: i32 = 0i32;
    let mut l945: i64 = 0i64;
    let mut l946: i64 = 0i64;
    let mut l947: i32 = 0i32;
    let mut l948: i64 = 0i64;
    let mut l949: i64 = 0i64;
    let mut l950: i32 = 0i32;
    let mut l951: i64 = 0i64;
    let mut l952: i64 = 0i64;
    let mut l953: i32 = 0i32;
    let mut l954: i64 = 0i64;
    let mut l955: i64 = 0i64;
    let mut l956: i32 = 0i32;
    let mut l957: i64 = 0i64;
    let mut l958: i64 = 0i64;
    let mut l959: i32 = 0i32;
    let mut l960: i64 = 0i64;
    let mut l961: i64 = 0i64;
    let mut l962: i32 = 0i32;
    let mut l963: i64 = 0i64;
    let mut l964: i64 = 0i64;
    let mut l965: i32 = 0i32;
    let mut l966: i64 = 0i64;
    let mut l967: i64 = 0i64;
    let mut l968: i32 = 0i32;
    let mut l969: i64 = 0i64;
    let mut l970: i64 = 0i64;
    let mut l971: i32 = 0i32;
    let mut l972: i64 = 0i64;
    let mut l973: i64 = 0i64;
    let mut l974: i32 = 0i32;
    let mut l975: i64 = 0i64;
    let mut l976: i64 = 0i64;
    let mut l977: i32 = 0i32;
    let mut l978: i64 = 0i64;
    let mut l979: i64 = 0i64;
    let mut l980: i32 = 0i32;
    let mut l981: i64 = 0i64;
    let mut l982: i64 = 0i64;
    let mut l983: i32 = 0i32;
    let mut l984: i64 = 0i64;
    let mut l985: i64 = 0i64;
    let mut l986: i32 = 0i32;
    let mut l987: i64 = 0i64;
    let mut l988: i64 = 0i64;
    let mut l989: i32 = 0i32;
    let mut l990: i64 = 0i64;
    let mut l991: i64 = 0i64;
    let mut l992: i32 = 0i32;
    let mut l993: i64 = 0i64;
    let mut l994: i64 = 0i64;
    let mut l995: i32 = 0i32;
    let mut l996: i64 = 0i64;
    let mut l997: i64 = 0i64;
    let mut l998: i32 = 0i32;
    let mut l999: i64 = 0i64;
    let mut l1000: i64 = 0i64;
    let mut l1001: i32 = 0i32;
    let mut l1002: i64 = 0i64;
    let mut l1003: i64 = 0i64;
    let mut l1004: i32 = 0i32;
    let mut l1005: i64 = 0i64;
    let mut l1006: i64 = 0i64;
    let mut l1007: i32 = 0i32;
    let mut l1008: i64 = 0i64;
    let mut l1009: i64 = 0i64;
    let mut l1010: i32 = 0i32;
    let mut l1011: i64 = 0i64;
    let mut l1012: i64 = 0i64;
    let mut l1013: i32 = 0i32;
    let mut l1014: i64 = 0i64;
    let mut l1015: i64 = 0i64;
    let mut l1016: i32 = 0i32;
    let mut l1017: i64 = 0i64;
    let mut l1018: i64 = 0i64;
    let mut l1019: i32 = 0i32;
    let mut l1020: i64 = 0i64;
    let mut l1021: i64 = 0i64;
    let mut l1022: i32 = 0i32;
    let mut l1023: i64 = 0i64;
    let mut l1024: i64 = 0i64;
    let mut l1025: i32 = 0i32;
    let mut l1026: i64 = 0i64;
    let mut l1027: i64 = 0i64;
    let mut l1028: i32 = 0i32;
    let mut l1029: i64 = 0i64;
    let mut l1030: i64 = 0i64;
    let mut l1031: i32 = 0i32;
    let mut l1032: i64 = 0i64;
    let mut l1033: i64 = 0i64;
    let mut l1034: i32 = 0i32;
    let mut l1035: i64 = 0i64;
    let mut l1036: i64 = 0i64;
    let mut l1037: i32 = 0i32;
    let mut l1038: i64 = 0i64;
    let mut l1039: i64 = 0i64;
    let mut l1040: i32 = 0i32;
    let mut l1041: i64 = 0i64;
    let mut l1042: i64 = 0i64;
    let mut l1043: i32 = 0i32;
    let mut l1044: i64 = 0i64;
    let mut l1045: i64 = 0i64;
    let mut l1046: i32 = 0i32;
    let mut l1047: i64 = 0i64;
    let mut l1048: i64 = 0i64;
    let mut l1049: i32 = 0i32;
    let mut l1050: i64 = 0i64;
    let mut l1051: i64 = 0i64;
    let mut l1052: i32 = 0i32;
    let mut l1053: i64 = 0i64;
    let mut l1054: i64 = 0i64;
    let mut l1055: i32 = 0i32;
    let mut l1056: i64 = 0i64;
    let mut l1057: i64 = 0i64;
    let mut l1058: i32 = 0i32;
    let mut l1059: i64 = 0i64;
    let mut l1060: i64 = 0i64;
    let mut l1061: i32 = 0i32;
    let mut l1062: i64 = 0i64;
    let mut l1063: i64 = 0i64;
    let mut l1064: i32 = 0i32;
    let mut l1065: i64 = 0i64;
    let mut l1066: i64 = 0i64;
    let mut l1067: i32 = 0i32;
    let mut l1068: i64 = 0i64;
    let mut l1069: i64 = 0i64;
    let mut l1070: i32 = 0i32;
    let mut l1071: i64 = 0i64;
    let mut l1072: i64 = 0i64;
    let mut l1073: i32 = 0i32;
    let mut l1074: i64 = 0i64;
    let mut l1075: i64 = 0i64;
    let mut l1076: i32 = 0i32;
    let mut l1077: i64 = 0i64;
    let mut l1078: i64 = 0i64;
    let mut l1079: i32 = 0i32;
    let mut l1080: i64 = 0i64;
    let mut l1081: i64 = 0i64;
    let mut l1082: i32 = 0i32;
    let mut l1083: i64 = 0i64;
    let mut l1084: i64 = 0i64;
    let mut l1085: i32 = 0i32;
    let mut l1086: i64 = 0i64;
    let mut l1087: i64 = 0i64;
    let mut l1088: i32 = 0i32;
    let mut l1089: i64 = 0i64;
    let mut l1090: i64 = 0i64;
    let mut l1091: i32 = 0i32;
    let mut l1092: i64 = 0i64;
    let mut l1093: i64 = 0i64;
    let mut l1094: i32 = 0i32;
    let mut l1095: i64 = 0i64;
    let mut l1096: i64 = 0i64;
    let mut l1097: i32 = 0i32;
    let mut l1098: i64 = 0i64;
    let mut l1099: i64 = 0i64;
    let mut l1100: i32 = 0i32;
    let mut l1101: i64 = 0i64;
    let mut l1102: i64 = 0i64;
    let mut l1103: i32 = 0i32;
    let mut l1104: i64 = 0i64;
    let mut l1105: i64 = 0i64;
    let mut l1106: i32 = 0i32;
    let mut l1107: i64 = 0i64;
    let mut l1108: i64 = 0i64;
    let mut l1109: i32 = 0i32;
    let mut l1110: i64 = 0i64;
    let mut l1111: i64 = 0i64;
    let mut l1112: i32 = 0i32;
    let mut l1113: i64 = 0i64;
    let mut l1114: i64 = 0i64;
    let mut l1115: i32 = 0i32;
    let mut l1116: i64 = 0i64;
    let mut l1117: i64 = 0i64;
    let mut l1118: i32 = 0i32;
    let mut l1119: i64 = 0i64;
    let mut l1120: i64 = 0i64;
    let mut l1121: i32 = 0i32;
    let mut l1122: i64 = 0i64;
    let mut l1123: i64 = 0i64;
    let mut l1124: i32 = 0i32;
    let mut l1125: i64 = 0i64;
    let mut l1126: i64 = 0i64;
    let mut l1127: i32 = 0i32;
    let mut l1128: i64 = 0i64;
    let mut l1129: i64 = 0i64;
    let mut l1130: i32 = 0i32;
    let mut l1131: i64 = 0i64;
    let mut l1132: i64 = 0i64;
    let mut l1133: i32 = 0i32;
    let mut l1134: i64 = 0i64;
    let mut l1135: i64 = 0i64;
    let mut l1136: i32 = 0i32;
    let mut l1137: i64 = 0i64;
    let mut l1138: i64 = 0i64;
    let mut l1139: i32 = 0i32;
    let mut l1140: i64 = 0i64;
    let mut l1141: i64 = 0i64;
    let mut l1142: i32 = 0i32;
    let mut l1143: i64 = 0i64;
    let mut l1144: i64 = 0i64;
    let mut l1145: i32 = 0i32;
    let mut l1146: i64 = 0i64;
    let mut l1147: i64 = 0i64;
    let mut l1148: i32 = 0i32;
    let mut l1149: i64 = 0i64;
    let mut l1150: i64 = 0i64;
    let mut l1151: i32 = 0i32;
    let mut l1152: i64 = 0i64;
    let mut l1153: i64 = 0i64;
    let mut l1154: i32 = 0i32;
    let mut l1155: i64 = 0i64;
    let mut l1156: i64 = 0i64;
    let mut l1157: i32 = 0i32;
    let mut l1158: i64 = 0i64;
    let mut l1159: i64 = 0i64;
    let mut l1160: i32 = 0i32;
    let mut l1161: i64 = 0i64;
    let mut l1162: i64 = 0i64;
    let mut l1163: i32 = 0i32;
    let mut l1164: i64 = 0i64;
    let mut l1165: i64 = 0i64;
    let mut l1166: i32 = 0i32;
    let mut l1167: i64 = 0i64;
    let mut l1168: i64 = 0i64;
    let mut l1169: i32 = 0i32;
    let mut l1170: i64 = 0i64;
    let mut l1171: i64 = 0i64;
    let mut l1172: i32 = 0i32;
    let mut l1173: i64 = 0i64;
    let mut l1174: i64 = 0i64;
    let mut l1175: i32 = 0i32;
    let mut l1176: i64 = 0i64;
    let mut l1177: i64 = 0i64;
    let mut l1178: i32 = 0i32;
    let mut l1179: i64 = 0i64;
    let mut l1180: i64 = 0i64;
    let mut l1181: i32 = 0i32;
    let mut l1182: i64 = 0i64;
    let mut l1183: i64 = 0i64;
    let mut l1184: i32 = 0i32;
    let mut l1185: i64 = 0i64;
    let mut l1186: i64 = 0i64;
    let mut l1187: i32 = 0i32;
    let mut l1188: i64 = 0i64;
    let mut l1189: i64 = 0i64;
    let mut l1190: i32 = 0i32;
    let mut l1191: i64 = 0i64;
    let mut l1192: i64 = 0i64;
    let mut l1193: i32 = 0i32;
    let mut l1194: i64 = 0i64;
    let mut l1195: i64 = 0i64;
    let mut l1196: i32 = 0i32;
    let mut l1197: i64 = 0i64;
    let mut l1198: i64 = 0i64;
    let mut l1199: i32 = 0i32;
    let mut l1200: i64 = 0i64;
    let mut l1201: i64 = 0i64;
    let mut l1202: i32 = 0i32;
    let mut l1203: i64 = 0i64;
    let mut l1204: i64 = 0i64;
    let mut l1205: i32 = 0i32;
    let mut l1206: i64 = 0i64;
    let mut l1207: i64 = 0i64;
    let mut l1208: i32 = 0i32;
    let mut l1209: i64 = 0i64;
    let mut l1210: i64 = 0i64;
    let mut l1211: i32 = 0i32;
    let mut l1212: i64 = 0i64;
    let mut l1213: i64 = 0i64;
    let mut l1214: i32 = 0i32;
    let mut l1215: i64 = 0i64;
    let mut l1216: i64 = 0i64;
    let mut l1217: i32 = 0i32;
    let mut l1218: i64 = 0i64;
    let mut l1219: i64 = 0i64;
    let mut l1220: i32 = 0i32;
    let mut l1221: i64 = 0i64;
    let mut l1222: i64 = 0i64;
    let mut l1223: i32 = 0i32;
    let mut l1224: i64 = 0i64;
    let mut l1225: i64 = 0i64;
    let mut l1226: i32 = 0i32;
    let mut l1227: i64 = 0i64;
    let mut l1228: i64 = 0i64;
    let mut l1229: i32 = 0i32;
    let mut l1230: i64 = 0i64;
    let mut l1231: i64 = 0i64;
    let mut l1232: i32 = 0i32;
    let mut l1233: i64 = 0i64;
    let mut l1234: i64 = 0i64;
    let mut l1235: i32 = 0i32;
    let mut l1236: i64 = 0i64;
    let mut l1237: i64 = 0i64;
    let mut l1238: i32 = 0i32;
    let mut l1239: i64 = 0i64;
    let mut l1240: i64 = 0i64;
    let mut l1241: i32 = 0i32;
    let mut l1242: i64 = 0i64;
    let mut l1243: i64 = 0i64;
    let mut l1244: i32 = 0i32;
    let mut l1245: i64 = 0i64;
    let mut l1246: i64 = 0i64;
    let mut l1247: i32 = 0i32;
    let mut l1248: i64 = 0i64;
    let mut l1249: i64 = 0i64;
    let mut l1250: i32 = 0i32;
    let mut l1251: i64 = 0i64;
    let mut l1252: i64 = 0i64;
    let mut l1253: i32 = 0i32;
    let mut l1254: i64 = 0i64;
    let mut l1255: i64 = 0i64;
    let mut l1256: i32 = 0i32;
    let mut l1257: i64 = 0i64;
    let mut l1258: i64 = 0i64;
    let mut l1259: i32 = 0i32;
    let mut l1260: i64 = 0i64;
    let mut l1261: i64 = 0i64;
    let mut l1262: i32 = 0i32;
    let mut l1263: i64 = 0i64;
    let mut l1264: i64 = 0i64;
    let mut l1265: i32 = 0i32;
    let mut l1266: i64 = 0i64;
    let mut l1267: i64 = 0i64;
    let mut l1268: i32 = 0i32;
    let mut l1269: i64 = 0i64;
    let mut l1270: i64 = 0i64;
    let mut l1271: i32 = 0i32;
    let mut l1272: i64 = 0i64;
    let mut l1273: i64 = 0i64;
    let mut l1274: i32 = 0i32;
    let mut l1275: i64 = 0i64;
    let mut l1276: i64 = 0i64;
    let mut l1277: i32 = 0i32;
    let mut l1278: i64 = 0i64;
    let mut l1279: i64 = 0i64;
    let mut l1280: i32 = 0i32;
    let mut l1281: i64 = 0i64;
    let mut l1282: i64 = 0i64;
    let mut l1283: i32 = 0i32;
    let mut l1284: i64 = 0i64;
    let mut l1285: i64 = 0i64;
    let mut l1286: i32 = 0i32;
    let mut l1287: i64 = 0i64;
    let mut l1288: i64 = 0i64;
    let mut l1289: i32 = 0i32;
    let mut l1290: i64 = 0i64;
    let mut l1291: i64 = 0i64;
    let mut l1292: i32 = 0i32;
    let mut l1293: i64 = 0i64;
    let mut l1294: i64 = 0i64;
    let mut l1295: i32 = 0i32;
    let mut l1296: i64 = 0i64;
    let mut l1297: i64 = 0i64;
    let mut l1298: i32 = 0i32;
    let mut l1299: i64 = 0i64;
    let mut l1300: i64 = 0i64;
    let mut l1301: i32 = 0i32;
    let mut l1302: i64 = 0i64;
    let mut l1303: i64 = 0i64;
    let mut l1304: i32 = 0i32;
    let mut l1305: i64 = 0i64;
    let mut l1306: i64 = 0i64;
    let mut l1307: i32 = 0i32;
    let mut l1308: i64 = 0i64;
    let mut l1309: i64 = 0i64;
    let mut l1310: i32 = 0i32;
    let mut l1311: i64 = 0i64;
    let mut l1312: i64 = 0i64;
    let mut l1313: i32 = 0i32;
    let mut l1314: i64 = 0i64;
    let mut l1315: i64 = 0i64;
    let mut l1316: i32 = 0i32;
    let mut l1317: i64 = 0i64;
    let mut l1318: i64 = 0i64;
    let mut l1319: i32 = 0i32;
    let mut l1320: i64 = 0i64;
    let mut l1321: i64 = 0i64;
    let mut l1322: i32 = 0i32;
    let mut l1323: i64 = 0i64;
    let mut l1324: i64 = 0i64;
    let mut l1325: i32 = 0i32;
    let mut l1326: i64 = 0i64;
    let mut l1327: i64 = 0i64;
    let mut l1328: i32 = 0i32;
    let mut l1329: i64 = 0i64;
    let mut l1330: i64 = 0i64;
    let mut l1331: i32 = 0i32;
    let mut l1332: i64 = 0i64;
    let mut l1333: i64 = 0i64;
    let mut l1334: i32 = 0i32;
    let mut l1335: i64 = 0i64;
    let mut l1336: i64 = 0i64;
    let mut l1337: i32 = 0i32;
    let mut l1338: i64 = 0i64;
    let mut l1339: i64 = 0i64;
    let mut l1340: i32 = 0i32;
    let mut l1341: i64 = 0i64;
    let mut l1342: i64 = 0i64;
    let mut l1343: i32 = 0i32;
    let mut l1344: i64 = 0i64;
    let mut l1345: i64 = 0i64;
    let mut l1346: i32 = 0i32;
    let mut l1347: i64 = 0i64;
    let mut l1348: i64 = 0i64;
    let mut l1349: i32 = 0i32;
    let mut l1350: i64 = 0i64;
    let mut l1351: i64 = 0i64;
    let mut l1352: i32 = 0i32;
    let mut l1353: i64 = 0i64;
    let mut l1354: i64 = 0i64;
    let mut l1355: i32 = 0i32;
    let mut l1356: i64 = 0i64;
    let mut l1357: i64 = 0i64;
    let mut l1358: i32 = 0i32;
    let mut l1359: i64 = 0i64;
    let mut l1360: i64 = 0i64;
    let mut l1361: i32 = 0i32;
    let mut l1362: i64 = 0i64;
    let mut l1363: i64 = 0i64;
    let mut l1364: i32 = 0i32;
    let mut l1365: i64 = 0i64;
    let mut l1366: i64 = 0i64;
    let mut l1367: i32 = 0i32;
    let mut l1368: i64 = 0i64;
    let mut l1369: i64 = 0i64;
    let mut l1370: i32 = 0i32;
    let mut l1371: i64 = 0i64;
    let mut l1372: i64 = 0i64;
    let mut l1373: i32 = 0i32;
    let mut l1374: i64 = 0i64;
    let mut l1375: i64 = 0i64;
    let mut l1376: i32 = 0i32;
    let mut l1377: i64 = 0i64;
    let mut l1378: i64 = 0i64;
    let mut l1379: i32 = 0i32;
    let mut l1380: i64 = 0i64;
    let mut l1381: i64 = 0i64;
    let mut l1382: i32 = 0i32;
    let mut l1383: i64 = 0i64;
    let mut l1384: i64 = 0i64;
    let mut l1385: i32 = 0i32;
    let mut l1386: i64 = 0i64;
    let mut l1387: i64 = 0i64;
    let mut l1388: i32 = 0i32;
    let mut l1389: i64 = 0i64;
    let mut l1390: i64 = 0i64;
    let mut l1391: i32 = 0i32;
    let mut l1392: i64 = 0i64;
    let mut l1393: i64 = 0i64;
    let mut l1394: i32 = 0i32;
    let mut l1395: i64 = 0i64;
    let mut l1396: i64 = 0i64;
    let mut l1397: i32 = 0i32;
    let mut l1398: i64 = 0i64;
    let mut l1399: i64 = 0i64;
    let mut l1400: i32 = 0i32;
    let mut l1401: i64 = 0i64;
    let mut l1402: i64 = 0i64;
    let mut l1403: i32 = 0i32;
    let mut l1404: i64 = 0i64;
    let mut l1405: i64 = 0i64;
    let mut l1406: i32 = 0i32;
    let mut l1407: i64 = 0i64;
    let mut l1408: i64 = 0i64;
    let mut l1409: i32 = 0i32;
    let mut l1410: i64 = 0i64;
    let mut l1411: i64 = 0i64;
    let mut l1412: i32 = 0i32;
    let mut l1413: i64 = 0i64;
    let mut l1414: i64 = 0i64;
    let mut l1415: i32 = 0i32;
    let mut l1416: i64 = 0i64;
    let mut l1417: i64 = 0i64;
    let mut l1418: i32 = 0i32;
    let mut l1419: i64 = 0i64;
    let mut l1420: i64 = 0i64;
    let mut l1421: i32 = 0i32;
    let mut l1422: i64 = 0i64;
    let mut l1423: i64 = 0i64;
    let mut l1424: i32 = 0i32;
    let mut l1425: i64 = 0i64;
    let mut l1426: i64 = 0i64;
    let mut l1427: i32 = 0i32;
    let mut l1428: i64 = 0i64;
    let mut l1429: i64 = 0i64;
    let mut l1430: i32 = 0i32;
    let mut l1431: i64 = 0i64;
    let mut l1432: i64 = 0i64;
    let mut l1433: i32 = 0i32;
    let mut l1434: i64 = 0i64;
    let mut l1435: i64 = 0i64;
    let mut l1436: i32 = 0i32;
    let mut l1437: i64 = 0i64;
    let mut l1438: i64 = 0i64;
    let mut l1439: i32 = 0i32;
    let mut l1440: i64 = 0i64;
    let mut l1441: i64 = 0i64;
    let mut l1442: i32 = 0i32;
    let mut l1443: i64 = 0i64;
    let mut l1444: i64 = 0i64;
    let mut l1445: i32 = 0i32;
    let mut l1446: i64 = 0i64;
    let mut l1447: i64 = 0i64;
    let mut l1448: i32 = 0i32;
    let mut l1449: i64 = 0i64;
    let mut l1450: i64 = 0i64;
    let mut l1451: i32 = 0i32;
    let mut l1452: i64 = 0i64;
    let mut l1453: i64 = 0i64;
    let mut l1454: i32 = 0i32;
    let mut l1455: i64 = 0i64;
    let mut l1456: i64 = 0i64;
    let mut l1457: i32 = 0i32;
    let mut l1458: i64 = 0i64;
    let mut l1459: i64 = 0i64;
    let mut l1460: i32 = 0i32;
    let mut l1461: i64 = 0i64;
    let mut l1462: i64 = 0i64;
    let mut l1463: i32 = 0i32;
    let mut l1464: i64 = 0i64;
    let mut l1465: i64 = 0i64;
    let mut l1466: i32 = 0i32;
    let mut l1467: i64 = 0i64;
    let mut l1468: i64 = 0i64;
    let mut l1469: i32 = 0i32;
    let mut l1470: i64 = 0i64;
    let mut l1471: i64 = 0i64;
    let mut l1472: i32 = 0i32;
    let mut l1473: i64 = 0i64;
    let mut l1474: i64 = 0i64;
    let mut l1475: i32 = 0i32;
    let mut l1476: i64 = 0i64;
    let mut l1477: i64 = 0i64;
    let mut l1478: i32 = 0i32;
    let mut l1479: i64 = 0i64;
    let mut l1480: i64 = 0i64;
    let mut l1481: i32 = 0i32;
    let mut l1482: i64 = 0i64;
    let mut l1483: i64 = 0i64;
    let mut l1484: i32 = 0i32;
    let mut l1485: i64 = 0i64;
    let mut l1486: i64 = 0i64;
    let mut l1487: i32 = 0i32;
    let mut l1488: i64 = 0i64;
    let mut l1489: i64 = 0i64;
    let mut l1490: i32 = 0i32;
    let mut l1491: i64 = 0i64;
    let mut l1492: i64 = 0i64;
    let mut l1493: i32 = 0i32;
    let mut l1494: i64 = 0i64;
    let mut l1495: i64 = 0i64;
    let mut l1496: i32 = 0i32;
    let mut l1497: i64 = 0i64;
    let mut l1498: i64 = 0i64;
    let mut l1499: i32 = 0i32;
    let mut l1500: i64 = 0i64;
    let mut l1501: i64 = 0i64;
    let mut l1502: i32 = 0i32;
    let mut l1503: i64 = 0i64;
    let mut l1504: i64 = 0i64;
    let mut l1505: i32 = 0i32;
    let mut l1506: i64 = 0i64;
    let mut l1507: i64 = 0i64;
    let mut l1508: i32 = 0i32;
    let mut l1509: i64 = 0i64;
    let mut l1510: i64 = 0i64;
    let mut l1511: i32 = 0i32;
    let mut l1512: i64 = 0i64;
    let mut l1513: i64 = 0i64;
    let mut l1514: i32 = 0i32;
    let mut l1515: i64 = 0i64;
    let mut l1516: i64 = 0i64;
    let mut l1517: i32 = 0i32;
    let mut l1518: i64 = 0i64;
    let mut l1519: i64 = 0i64;
    let mut l1520: i32 = 0i32;
    let mut l1521: i64 = 0i64;
    let mut l1522: i64 = 0i64;
    let mut l1523: i32 = 0i32;
    let mut l1524: i64 = 0i64;
    let mut l1525: i64 = 0i64;
    let mut l1526: i32 = 0i32;
    let mut l1527: i64 = 0i64;
    let mut l1528: i64 = 0i64;
    let mut l1529: i32 = 0i32;
    let mut l1530: i64 = 0i64;
    let mut l1531: i64 = 0i64;
    let mut l1532: i32 = 0i32;
    let mut l1533: i64 = 0i64;
    let mut l1534: i64 = 0i64;
    let mut l1535: i32 = 0i32;
    let mut l1536: i64 = 0i64;
    let mut l1537: i64 = 0i64;
    let mut l1538: i32 = 0i32;
    let mut l1539: i64 = 0i64;
    let mut l1540: i64 = 0i64;
    let mut l1541: i32 = 0i32;
    let mut l1542: i64 = 0i64;
    let mut l1543: i64 = 0i64;
    let mut l1544: i32 = 0i32;
    let mut l1545: i64 = 0i64;
    let mut l1546: i64 = 0i64;
    let mut l1547: i32 = 0i32;
    let mut l1548: i64 = 0i64;
    let mut l1549: i64 = 0i64;
    let mut l1550: i32 = 0i32;
    let mut l1551: i64 = 0i64;
    let mut l1552: i64 = 0i64;
    let mut l1553: i32 = 0i32;
    let mut l1554: i64 = 0i64;
    let mut l1555: i64 = 0i64;
    let mut l1556: i32 = 0i32;
    let mut l1557: i64 = 0i64;
    let mut l1558: i64 = 0i64;
    let mut l1559: i32 = 0i32;
    let mut l1560: i64 = 0i64;
    let mut l1561: i64 = 0i64;
    let mut l1562: i32 = 0i32;
    let mut l1563: i64 = 0i64;
    let mut l1564: i64 = 0i64;
    let mut l1565: i32 = 0i32;
    let mut l1566: i64 = 0i64;
    let mut l1567: i64 = 0i64;
    let mut l1568: i32 = 0i32;
    let mut l1569: i64 = 0i64;
    let mut l1570: i64 = 0i64;
    let mut l1571: i32 = 0i32;
    let mut l1572: i64 = 0i64;
    let mut l1573: i64 = 0i64;
    let mut l1574: i32 = 0i32;
    let mut l1575: i64 = 0i64;
    let mut l1576: i64 = 0i64;
    let mut l1577: i32 = 0i32;
    let mut l1578: i64 = 0i64;
    let mut l1579: i64 = 0i64;
    let mut l1580: i32 = 0i32;
    let mut l1581: i64 = 0i64;
    let mut l1582: i64 = 0i64;
    let mut l1583: i32 = 0i32;
    let mut l1584: i64 = 0i64;
    let mut l1585: i64 = 0i64;
    let mut l1586: i32 = 0i32;
    let mut l1587: i64 = 0i64;
    let mut l1588: i64 = 0i64;
    let mut l1589: i32 = 0i32;
    let mut l1590: i64 = 0i64;
    let mut l1591: i64 = 0i64;
    let mut l1592: i32 = 0i32;
    let mut l1593: i64 = 0i64;
    let mut l1594: i64 = 0i64;
    let mut l1595: i32 = 0i32;
    let mut l1596: i64 = 0i64;
    let mut l1597: i64 = 0i64;
    let mut l1598: i32 = 0i32;
    let mut l1599: i64 = 0i64;
    let mut l1600: i64 = 0i64;
    let mut l1601: i32 = 0i32;
    let mut l1602: i64 = 0i64;
    let mut l1603: i64 = 0i64;
    let mut l1604: i32 = 0i32;
    let mut l1605: i64 = 0i64;
    let mut l1606: i64 = 0i64;
    let mut l1607: i32 = 0i32;
    let mut l1608: i64 = 0i64;
    let mut l1609: i64 = 0i64;
    let mut l1610: i32 = 0i32;
    let mut l1611: i64 = 0i64;
    let mut l1612: i64 = 0i64;
    let mut l1613: i32 = 0i32;
    let mut l1614: i64 = 0i64;
    let mut l1615: i64 = 0i64;
    let mut l1616: i32 = 0i32;
    let mut l1617: i64 = 0i64;
    let mut l1618: i64 = 0i64;
    let mut l1619: i32 = 0i32;
    let mut l1620: i64 = 0i64;
    let mut l1621: i64 = 0i64;
    let mut l1622: i32 = 0i32;
    let mut l1623: i64 = 0i64;
    let mut l1624: i64 = 0i64;
    let mut l1625: i32 = 0i32;
    let mut l1626: i64 = 0i64;
    let mut l1627: i64 = 0i64;
    let mut l1628: i32 = 0i32;
    let mut l1629: i64 = 0i64;
    let mut l1630: i64 = 0i64;
    let mut l1631: i32 = 0i32;
    let mut l1632: i64 = 0i64;
    let mut l1633: i64 = 0i64;
    let mut l1634: i32 = 0i32;
    let mut l1635: i64 = 0i64;
    let mut l1636: i64 = 0i64;
    let mut l1637: i32 = 0i32;
    let mut l1638: i64 = 0i64;
    let mut l1639: i64 = 0i64;
    let mut l1640: i32 = 0i32;
    let mut l1641: i64 = 0i64;
    let mut l1642: i64 = 0i64;
    let mut l1643: i32 = 0i32;
    let mut l1644: i64 = 0i64;
    let mut l1645: i64 = 0i64;
    let mut l1646: i32 = 0i32;
    let mut l1647: i64 = 0i64;
    let mut l1648: i64 = 0i64;
    let mut l1649: i32 = 0i32;
    let mut l1650: i64 = 0i64;
    let mut l1651: i64 = 0i64;
    let mut l1652: i32 = 0i32;
    let mut l1653: i64 = 0i64;
    let mut l1654: i64 = 0i64;
    let mut l1655: i32 = 0i32;
    let mut l1656: i64 = 0i64;
    let mut l1657: i64 = 0i64;
    let mut l1658: i32 = 0i32;
    let mut l1659: i64 = 0i64;
    let mut l1660: i64 = 0i64;
    let mut l1661: i32 = 0i32;
    let mut l1662: i64 = 0i64;
    let mut l1663: i64 = 0i64;
    let mut l1664: i32 = 0i32;
    let mut l1665: i64 = 0i64;
    let mut l1666: i64 = 0i64;
    let mut l1667: i32 = 0i32;
    let mut l1668: i64 = 0i64;
    let mut l1669: i64 = 0i64;
    let mut l1670: i32 = 0i32;
    let mut l1671: i64 = 0i64;
    let mut l1672: i64 = 0i64;
    let mut l1673: i32 = 0i32;
    let mut l1674: i64 = 0i64;
    let mut l1675: i64 = 0i64;
    let mut l1676: i32 = 0i32;
    let mut l1677: i64 = 0i64;
    let mut l1678: i64 = 0i64;
    let mut l1679: i32 = 0i32;
    let mut l1680: i64 = 0i64;
    let mut l1681: i64 = 0i64;
    let mut l1682: i32 = 0i32;
    let mut l1683: i64 = 0i64;
    let mut l1684: i64 = 0i64;
    let mut l1685: i32 = 0i32;
    let mut l1686: i64 = 0i64;
    let mut l1687: i64 = 0i64;
    let mut l1688: i32 = 0i32;
    let mut l1689: i64 = 0i64;
    let mut l1690: i64 = 0i64;
    let mut l1691: i32 = 0i32;
    let mut l1692: i64 = 0i64;
    let mut l1693: i64 = 0i64;
    let mut l1694: i32 = 0i32;
    let mut l1695: i64 = 0i64;
    let mut l1696: i64 = 0i64;
    let mut l1697: i32 = 0i32;
    let mut l1698: i64 = 0i64;
    let mut l1699: i64 = 0i64;
    let mut l1700: i32 = 0i32;
    let mut l1701: i64 = 0i64;
    let mut l1702: i64 = 0i64;
    let mut l1703: i32 = 0i32;
    let mut l1704: i64 = 0i64;
    let mut l1705: i64 = 0i64;
    let mut l1706: i32 = 0i32;
    let mut l1707: i64 = 0i64;
    let mut l1708: i64 = 0i64;
    let mut l1709: i32 = 0i32;
    let mut l1710: i64 = 0i64;
    let mut l1711: i64 = 0i64;
    let mut l1712: i32 = 0i32;
    let mut l1713: i64 = 0i64;
    let mut l1714: i64 = 0i64;
    let mut l1715: i32 = 0i32;
    let mut l1716: i64 = 0i64;
    let mut l1717: i64 = 0i64;
    let mut l1718: i32 = 0i32;
    let mut l1719: i64 = 0i64;
    let mut l1720: i64 = 0i64;
    let mut l1721: i32 = 0i32;
    let mut l1722: i64 = 0i64;
    let mut l1723: i64 = 0i64;
    let mut l1724: i32 = 0i32;
    let mut l1725: i64 = 0i64;
    let mut l1726: i64 = 0i64;
    let mut l1727: i32 = 0i32;
    let mut l1728: i64 = 0i64;
    let mut l1729: i64 = 0i64;
    let mut l1730: i32 = 0i32;
    let mut l1731: i64 = 0i64;
    let mut l1732: i64 = 0i64;
    let mut l1733: i32 = 0i32;
    let mut l1734: i64 = 0i64;
    let mut l1735: i64 = 0i64;
    let mut l1736: i32 = 0i32;
    let mut l1737: i64 = 0i64;
    let mut l1738: i64 = 0i64;
    let mut l1739: i32 = 0i32;
    let mut l1740: i64 = 0i64;
    let mut l1741: i64 = 0i64;
    let mut l1742: i32 = 0i32;
    let mut l1743: i64 = 0i64;
    let mut l1744: i64 = 0i64;
    let mut l1745: i32 = 0i32;
    let mut l1746: i64 = 0i64;
    let mut l1747: i64 = 0i64;
    let mut l1748: i32 = 0i32;
    let mut l1749: i64 = 0i64;
    let mut l1750: i64 = 0i64;
    let mut l1751: i32 = 0i32;
    let mut l1752: i64 = 0i64;
    let mut l1753: i64 = 0i64;
    let mut l1754: i32 = 0i32;
    let mut l1755: i64 = 0i64;
    let mut l1756: i64 = 0i64;
    let mut l1757: i32 = 0i32;
    let mut l1758: i64 = 0i64;
    let mut l1759: i64 = 0i64;
    let mut l1760: i32 = 0i32;
    let mut l1761: i64 = 0i64;
    let mut l1762: i64 = 0i64;
    let mut l1763: i32 = 0i32;
    let mut l1764: i64 = 0i64;
    let mut l1765: i64 = 0i64;
    let mut l1766: i32 = 0i32;
    let mut l1767: i64 = 0i64;
    let mut l1768: i64 = 0i64;
    let mut l1769: i32 = 0i32;
    let mut l1770: i64 = 0i64;
    let mut l1771: i64 = 0i64;
    let mut l1772: i32 = 0i32;
    let mut l1773: i64 = 0i64;
    let mut l1774: i64 = 0i64;
    let mut l1775: i32 = 0i32;
    let mut l1776: i64 = 0i64;
    let mut l1777: i64 = 0i64;
    let mut l1778: i32 = 0i32;
    let mut l1779: i64 = 0i64;
    let mut l1780: i64 = 0i64;
    let mut l1781: i32 = 0i32;
    let mut l1782: i64 = 0i64;
    let mut l1783: i64 = 0i64;
    let mut l1784: i32 = 0i32;
    let mut l1785: i64 = 0i64;
    let mut l1786: i64 = 0i64;
    let mut l1787: i32 = 0i32;
    let mut l1788: i64 = 0i64;
    let mut l1789: i64 = 0i64;
    let mut l1790: i32 = 0i32;
    let mut l1791: i64 = 0i64;
    let mut l1792: i64 = 0i64;
    let mut l1793: i32 = 0i32;
    let mut l1794: i64 = 0i64;
    let mut l1795: i64 = 0i64;
    let mut l1796: i32 = 0i32;
    let mut l1797: i64 = 0i64;
    let mut l1798: i64 = 0i64;
    let mut l1799: i32 = 0i32;
    let mut l1800: i64 = 0i64;
    let mut l1801: i64 = 0i64;
    let mut l1802: i32 = 0i32;
    let mut l1803: i64 = 0i64;
    let mut l1804: i64 = 0i64;
    let mut l1805: i32 = 0i32;
    let mut l1806: i64 = 0i64;
    let mut l1807: i64 = 0i64;
    let mut l1808: i32 = 0i32;
    let mut l1809: i64 = 0i64;
    let mut l1810: i64 = 0i64;
    let mut l1811: i32 = 0i32;
    let mut l1812: i64 = 0i64;
    let mut l1813: i64 = 0i64;
    let mut l1814: i32 = 0i32;
    let mut l1815: i64 = 0i64;
    let mut l1816: i64 = 0i64;
    let mut l1817: i32 = 0i32;
    let mut l1818: i64 = 0i64;
    let mut l1819: i64 = 0i64;
    let mut l1820: i32 = 0i32;
    let mut l1821: i64 = 0i64;
    let mut l1822: i64 = 0i64;
    let mut l1823: i32 = 0i32;
    let mut l1824: i64 = 0i64;
    let mut l1825: i64 = 0i64;
    let mut l1826: i32 = 0i32;
    let mut l1827: i64 = 0i64;
    let mut l1828: i64 = 0i64;
    let mut l1829: i32 = 0i32;
    let mut l1830: i64 = 0i64;
    let mut l1831: i64 = 0i64;
    let mut l1832: i32 = 0i32;
    let mut l1833: i64 = 0i64;
    let mut l1834: i64 = 0i64;
    let mut l1835: i32 = 0i32;
    let mut l1836: i64 = 0i64;
    let mut l1837: i64 = 0i64;
    let mut l1838: i32 = 0i32;
    let mut l1839: i64 = 0i64;
    let mut l1840: i64 = 0i64;
    let mut l1841: i32 = 0i32;
    let mut l1842: i64 = 0i64;
    let mut l1843: i64 = 0i64;
    let mut l1844: i32 = 0i32;
    let mut l1845: i64 = 0i64;
    let mut l1846: i64 = 0i64;
    let mut l1847: i32 = 0i32;
    let mut l1848: i64 = 0i64;
    let mut l1849: i64 = 0i64;
    let mut l1850: i32 = 0i32;
    let mut l1851: i64 = 0i64;
    let mut l1852: i64 = 0i64;
    let mut l1853: i32 = 0i32;
    let mut l1854: i64 = 0i64;
    let mut l1855: i64 = 0i64;
    let mut l1856: i32 = 0i32;
    let mut l1857: i64 = 0i64;
    let mut l1858: i64 = 0i64;
    let mut l1859: i32 = 0i32;
    let mut l1860: i64 = 0i64;
    let mut l1861: i64 = 0i64;
    let mut l1862: i32 = 0i32;
    let mut l1863: i64 = 0i64;
    let mut l1864: i64 = 0i64;
    let mut l1865: i32 = 0i32;
    let mut l1866: i64 = 0i64;
    let mut l1867: i64 = 0i64;
    let mut l1868: i32 = 0i32;
    let mut l1869: i64 = 0i64;
    let mut l1870: i64 = 0i64;
    let mut l1871: i32 = 0i32;
    let mut l1872: i64 = 0i64;
    let mut l1873: i64 = 0i64;
    let mut l1874: i32 = 0i32;
    let mut l1875: i64 = 0i64;
    let mut l1876: i64 = 0i64;
    let mut l1877: i32 = 0i32;
    let mut l1878: i64 = 0i64;
    let mut l1879: i64 = 0i64;
    let mut l1880: i32 = 0i32;
    let mut l1881: i64 = 0i64;
    let mut l1882: i64 = 0i64;
    let mut l1883: i32 = 0i32;
    let mut l1884: i64 = 0i64;
    let mut l1885: i64 = 0i64;
    let mut l1886: i32 = 0i32;
    let mut l1887: i64 = 0i64;
    let mut l1888: i64 = 0i64;
    let mut l1889: i32 = 0i32;
    let mut l1890: i64 = 0i64;
    let mut l1891: i64 = 0i64;
    let mut l1892: i32 = 0i32;
    let mut l1893: i64 = 0i64;
    let mut l1894: i64 = 0i64;
    let mut l1895: i32 = 0i32;
    let mut l1896: i64 = 0i64;
    let mut l1897: i64 = 0i64;
    let mut l1898: i32 = 0i32;
    let mut l1899: i64 = 0i64;
    let mut l1900: i64 = 0i64;
    let mut l1901: i32 = 0i32;
    let mut l1902: i64 = 0i64;
    let mut l1903: i64 = 0i64;
    let mut l1904: i32 = 0i32;
    let mut l1905: i64 = 0i64;
    let mut l1906: i64 = 0i64;
    let mut l1907: i32 = 0i32;
    let mut l1908: i64 = 0i64;
    let mut l1909: i64 = 0i64;
    let mut l1910: i32 = 0i32;
    let mut l1911: i64 = 0i64;
    let mut l1912: i64 = 0i64;
    let mut l1913: i32 = 0i32;
    let mut l1914: i64 = 0i64;
    let mut l1915: i64 = 0i64;
    let mut l1916: i32 = 0i32;
    let mut l1917: i64 = 0i64;
    let mut l1918: i64 = 0i64;
    let mut l1919: i32 = 0i32;
    let mut l1920: i64 = 0i64;
    let mut l1921: i64 = 0i64;
    let mut l1922: i32 = 0i32;
    let mut l1923: i64 = 0i64;
    let mut l1924: i64 = 0i64;
    let mut l1925: i32 = 0i32;
    let mut l1926: i64 = 0i64;
    let mut l1927: i64 = 0i64;
    let mut l1928: i32 = 0i32;
    let mut l1929: i64 = 0i64;
    let mut l1930: i64 = 0i64;
    let mut l1931: i32 = 0i32;
    let mut l1932: i64 = 0i64;
    let mut l1933: i64 = 0i64;
    let mut l1934: i32 = 0i32;
    let mut l1935: i64 = 0i64;
    let mut l1936: i64 = 0i64;
    let mut l1937: i32 = 0i32;
    let mut l1938: i64 = 0i64;
    let mut l1939: i64 = 0i64;
    let mut l1940: i32 = 0i32;
    let mut l1941: i64 = 0i64;
    let mut l1942: i64 = 0i64;
    let mut l1943: i32 = 0i32;
    let mut l1944: i64 = 0i64;
    let mut l1945: i64 = 0i64;
    let mut l1946: i32 = 0i32;
    let mut l1947: i64 = 0i64;
    let mut l1948: i64 = 0i64;
    let mut l1949: i32 = 0i32;
    let mut l1950: i64 = 0i64;
    let mut l1951: i64 = 0i64;
    let mut l1952: i32 = 0i32;
    let mut l1953: i64 = 0i64;
    let mut l1954: i64 = 0i64;
    let mut l1955: i32 = 0i32;
    let mut l1956: i64 = 0i64;
    let mut l1957: i64 = 0i64;
    let mut l1958: i32 = 0i32;
    let mut l1959: i64 = 0i64;
    let mut l1960: i64 = 0i64;
    let mut l1961: i32 = 0i32;
    let mut l1962: i64 = 0i64;
    let mut l1963: i64 = 0i64;
    let mut l1964: i32 = 0i32;
    let mut l1965: i64 = 0i64;
    let mut l1966: i64 = 0i64;
    let mut l1967: i32 = 0i32;
    let mut l1968: i64 = 0i64;
    let mut l1969: i64 = 0i64;
    let mut l1970: i32 = 0i32;
    let mut l1971: i64 = 0i64;
    let mut l1972: i64 = 0i64;
    let mut l1973: i32 = 0i32;
    let mut l1974: i64 = 0i64;
    let mut l1975: i64 = 0i64;
    let mut l1976: i32 = 0i32;
    let mut l1977: i64 = 0i64;
    let mut l1978: i64 = 0i64;
    let mut l1979: i32 = 0i32;
    let mut l1980: i64 = 0i64;
    let mut l1981: i64 = 0i64;
    let mut l1982: i32 = 0i32;
    let mut l1983: i64 = 0i64;
    let mut l1984: i64 = 0i64;
    let mut l1985: i32 = 0i32;
    let mut l1986: i64 = 0i64;
    let mut l1987: i64 = 0i64;
    let mut l1988: i32 = 0i32;
    let mut l1989: i64 = 0i64;
    let mut l1990: i64 = 0i64;
    let mut l1991: i32 = 0i32;
    let mut l1992: i64 = 0i64;
    let mut l1993: i64 = 0i64;
    let mut l1994: i32 = 0i32;
    let mut l1995: i64 = 0i64;
    let mut l1996: i64 = 0i64;
    let mut l1997: i32 = 0i32;
    let mut l1998: i64 = 0i64;
    let mut l1999: i64 = 0i64;
    let mut l2000: i32 = 0i32;
    let mut l2001: i64 = 0i64;
    let mut l2002: i64 = 0i64;
    let mut l2003: i32 = 0i32;
    let mut l2004: i64 = 0i64;
    let mut l2005: i64 = 0i64;
    let mut l2006: i32 = 0i32;
    let mut l2007: i64 = 0i64;
    let mut l2008: i64 = 0i64;
    let mut l2009: i32 = 0i32;
    let mut l2010: i64 = 0i64;
    let mut l2011: i64 = 0i64;
    let mut l2012: i32 = 0i32;
    let mut l2013: i64 = 0i64;
    let mut l2014: i64 = 0i64;
    let mut l2015: i32 = 0i32;
    let mut l2016: i64 = 0i64;
    let mut l2017: i64 = 0i64;
    let mut l2018: i32 = 0i32;
    let mut l2019: i64 = 0i64;
    let mut l2020: i64 = 0i64;
    let mut l2021: i32 = 0i32;
    let mut l2022: i64 = 0i64;
    let mut l2023: i64 = 0i64;
    let mut l2024: i32 = 0i32;
    let mut l2025: i64 = 0i64;
    let mut l2026: i64 = 0i64;
    let mut l2027: i32 = 0i32;
    let mut l2028: i64 = 0i64;
    let mut l2029: i64 = 0i64;
    let mut l2030: i32 = 0i32;
    let mut l2031: i64 = 0i64;
    let mut l2032: i64 = 0i64;
    let mut l2033: i32 = 0i32;
    let mut l2034: i64 = 0i64;
    let mut l2035: i64 = 0i64;
    let mut l2036: i32 = 0i32;
    let mut l2037: i64 = 0i64;
    let mut l2038: i64 = 0i64;
    let mut l2039: i32 = 0i32;
    let mut l2040: i64 = 0i64;
    let mut l2041: i64 = 0i64;
    let mut l2042: i32 = 0i32;
    let mut l2043: i64 = 0i64;
    let mut l2044: i64 = 0i64;
    let mut l2045: i32 = 0i32;
    let mut l2046: i64 = 0i64;
    let mut l2047: i64 = 0i64;
    let mut l2048: i32 = 0i32;
    let mut l2049: i64 = 0i64;
    let mut l2050: i64 = 0i64;
    let mut l2051: i32 = 0i32;
    let mut l2052: i64 = 0i64;
    let mut l2053: i64 = 0i64;
    let mut l2054: i32 = 0i32;
    let mut l2055: i64 = 0i64;
    let mut l2056: i64 = 0i64;
    let mut l2057: i32 = 0i32;
    let mut l2058: i64 = 0i64;
    let mut l2059: i64 = 0i64;
    let mut l2060: i32 = 0i32;
    let mut l2061: i64 = 0i64;
    let mut l2062: i64 = 0i64;
    let mut l2063: i32 = 0i32;
    let mut l2064: i64 = 0i64;
    let mut l2065: i64 = 0i64;
    let mut l2066: i32 = 0i32;
    let mut l2067: i64 = 0i64;
    let mut l2068: i64 = 0i64;
    let mut l2069: i32 = 0i32;
    let mut l2070: i64 = 0i64;
    let mut l2071: i64 = 0i64;
    let mut l2072: i32 = 0i32;
    let mut l2073: i64 = 0i64;
    let mut l2074: i64 = 0i64;
    let mut l2075: i32 = 0i32;
    let mut l2076: i64 = 0i64;
    let mut l2077: i64 = 0i64;
    let mut l2078: i32 = 0i32;
    let mut l2079: i64 = 0i64;
    let mut l2080: i64 = 0i64;
    let mut l2081: i32 = 0i32;
    let mut l2082: i64 = 0i64;
    let mut l2083: i64 = 0i64;
    let mut l2084: i32 = 0i32;
    let mut l2085: i64 = 0i64;
    let mut l2086: i64 = 0i64;
    let mut l2087: i32 = 0i32;
    let mut l2088: i64 = 0i64;
    let mut l2089: i64 = 0i64;
    let mut l2090: i32 = 0i32;
    let mut l2091: i64 = 0i64;
    let mut l2092: i64 = 0i64;
    let mut l2093: i32 = 0i32;
    let mut l2094: i64 = 0i64;
    let mut l2095: i64 = 0i64;
    let mut l2096: i32 = 0i32;
    let mut l2097: i64 = 0i64;
    let mut l2098: i64 = 0i64;
    let mut l2099: i32 = 0i32;
    let mut l2100: i64 = 0i64;
    let mut l2101: i64 = 0i64;
    let mut l2102: i32 = 0i32;
    let mut l2103: i64 = 0i64;
    let mut l2104: i64 = 0i64;
    let mut l2105: i32 = 0i32;
    let mut l2106: i64 = 0i64;
    let mut l2107: i64 = 0i64;
    let mut l2108: i32 = 0i32;
    let mut l2109: i64 = 0i64;
    let mut l2110: i64 = 0i64;
    let mut l2111: i32 = 0i32;
    let mut l2112: i64 = 0i64;
    let mut l2113: i64 = 0i64;
    let mut l2114: i32 = 0i32;
    let mut l2115: i64 = 0i64;
    let mut l2116: i64 = 0i64;
    let mut l2117: i32 = 0i32;
    let mut l2118: i64 = 0i64;
    let mut l2119: i64 = 0i64;
    let mut l2120: i32 = 0i32;
    let mut l2121: i64 = 0i64;
    let mut l2122: i64 = 0i64;
    let mut l2123: i32 = 0i32;
    let mut l2124: i64 = 0i64;
    let mut l2125: i64 = 0i64;
    let mut l2126: i32 = 0i32;
    let mut l2127: i64 = 0i64;
    let mut l2128: i64 = 0i64;
    let mut l2129: i32 = 0i32;
    let mut l2130: i64 = 0i64;
    let mut l2131: i64 = 0i64;
    let mut l2132: i32 = 0i32;
    let mut l2133: i64 = 0i64;
    let mut l2134: i64 = 0i64;
    let mut l2135: i32 = 0i32;
    let mut l2136: i64 = 0i64;
    let mut l2137: i64 = 0i64;
    let mut l2138: i32 = 0i32;
    let mut l2139: i64 = 0i64;
    let mut l2140: i64 = 0i64;
    let mut l2141: i32 = 0i32;
    let mut l2142: i64 = 0i64;
    let mut l2143: i64 = 0i64;
    let mut l2144: i32 = 0i32;
    let mut l2145: i64 = 0i64;
    let mut l2146: i64 = 0i64;
    let mut l2147: i32 = 0i32;
    let mut l2148: i64 = 0i64;
    let mut l2149: i64 = 0i64;
    let mut l2150: i32 = 0i32;
    let mut l2151: i64 = 0i64;
    let mut l2152: i64 = 0i64;
    let mut l2153: i32 = 0i32;
    let mut l2154: i64 = 0i64;
    let mut l2155: i64 = 0i64;
    let mut l2156: i32 = 0i32;
    let mut l2157: i64 = 0i64;
    let mut l2158: i64 = 0i64;
    let mut l2159: i32 = 0i32;
    let mut l2160: i64 = 0i64;
    let mut l2161: i64 = 0i64;
    let mut l2162: i32 = 0i32;
    let mut l2163: i64 = 0i64;
    let mut l2164: i64 = 0i64;
    let mut l2165: i32 = 0i32;
    let mut l2166: i64 = 0i64;
    let mut l2167: i64 = 0i64;
    let mut l2168: i32 = 0i32;
    let mut l2169: i64 = 0i64;
    let mut l2170: i64 = 0i64;
    let mut l2171: i32 = 0i32;
    let mut l2172: i64 = 0i64;
    let mut l2173: i64 = 0i64;
    let mut l2174: i32 = 0i32;
    let mut l2175: i64 = 0i64;
    let mut l2176: i64 = 0i64;
    let mut l2177: i32 = 0i32;
    let mut l2178: i64 = 0i64;
    let mut l2179: i64 = 0i64;
    let mut l2180: i32 = 0i32;
    let mut l2181: i64 = 0i64;
    let mut l2182: i64 = 0i64;
    let mut l2183: i32 = 0i32;
    let mut l2184: i64 = 0i64;
    let mut l2185: i64 = 0i64;
    let mut l2186: i32 = 0i32;
    let mut l2187: i64 = 0i64;
    let mut l2188: i64 = 0i64;
    let mut l2189: i32 = 0i32;
    let mut l2190: i64 = 0i64;
    let mut l2191: i64 = 0i64;
    let mut l2192: i32 = 0i32;
    let mut l2193: i64 = 0i64;
    let mut l2194: i64 = 0i64;
    let mut l2195: i32 = 0i32;
    let mut l2196: i64 = 0i64;
    let mut l2197: i64 = 0i64;
    let mut l2198: i32 = 0i32;
    let mut l2199: i64 = 0i64;
    let mut l2200: i64 = 0i64;
    let mut l2201: i32 = 0i32;
    let mut l2202: i64 = 0i64;
    let mut l2203: i64 = 0i64;
    let mut l2204: i32 = 0i32;
    let mut l2205: i64 = 0i64;
    let mut l2206: i64 = 0i64;
    let mut l2207: i32 = 0i32;
    let mut l2208: i64 = 0i64;
    let mut l2209: i64 = 0i64;
    let mut l2210: i32 = 0i32;
    let mut l2211: i64 = 0i64;
    let mut l2212: i64 = 0i64;
    let mut l2213: i32 = 0i32;
    let mut l2214: i64 = 0i64;
    let mut l2215: i64 = 0i64;
    let mut l2216: i32 = 0i32;
    let mut l2217: i64 = 0i64;
    let mut l2218: i64 = 0i64;
    let mut l2219: i32 = 0i32;
    let mut l2220: i64 = 0i64;
    let mut l2221: i64 = 0i64;
    let mut l2222: i32 = 0i32;
    let mut l2223: i64 = 0i64;
    let mut l2224: i64 = 0i64;
    let mut l2225: i32 = 0i32;
    let mut l2226: i64 = 0i64;
    let mut l2227: i64 = 0i64;
    let mut l2228: i32 = 0i32;
    let mut l2229: i64 = 0i64;
    let mut l2230: i64 = 0i64;
    let mut l2231: i32 = 0i32;
    let mut l2232: i64 = 0i64;
    let mut l2233: i64 = 0i64;
    let mut l2234: i32 = 0i32;
    let mut l2235: i64 = 0i64;
    let mut l2236: i64 = 0i64;
    let mut l2237: i32 = 0i32;
    let mut l2238: i64 = 0i64;
    let mut l2239: i64 = 0i64;
    let mut l2240: i32 = 0i32;
    let mut l2241: i64 = 0i64;
    let mut l2242: i64 = 0i64;
    let mut l2243: i32 = 0i32;
    let mut l2244: i64 = 0i64;
    let mut l2245: i64 = 0i64;
    let mut l2246: i32 = 0i32;
    let mut l2247: i64 = 0i64;
    let mut l2248: i64 = 0i64;
    let mut l2249: i32 = 0i32;
    let mut l2250: i64 = 0i64;
    let mut l2251: i64 = 0i64;
    let mut l2252: i32 = 0i32;
    let mut l2253: i64 = 0i64;
    let mut l2254: i64 = 0i64;
    let mut l2255: i32 = 0i32;
    let mut l2256: i64 = 0i64;
    let mut l2257: i64 = 0i64;
    let mut l2258: i32 = 0i32;
    let mut l2259: i64 = 0i64;
    let mut l2260: i64 = 0i64;
    let mut l2261: i32 = 0i32;
    let mut l2262: i64 = 0i64;
    let mut l2263: i64 = 0i64;
    let mut l2264: i32 = 0i32;
    let mut l2265: i64 = 0i64;
    let mut l2266: i64 = 0i64;
    let mut l2267: i32 = 0i32;
    let mut l2268: i64 = 0i64;
    let mut l2269: i64 = 0i64;
    let mut l2270: i32 = 0i32;
    let mut l2271: i64 = 0i64;
    let mut l2272: i64 = 0i64;
    let mut l2273: i32 = 0i32;
    let mut l2274: i64 = 0i64;
    let mut l2275: i64 = 0i64;
    let mut l2276: i32 = 0i32;
    let mut l2277: i64 = 0i64;
    let mut l2278: i64 = 0i64;
    let mut l2279: i32 = 0i32;
    let mut l2280: i64 = 0i64;
    let mut l2281: i64 = 0i64;
    let mut l2282: i32 = 0i32;
    let mut l2283: i64 = 0i64;
    let mut l2284: i64 = 0i64;
    let mut l2285: i32 = 0i32;
    let mut l2286: i64 = 0i64;
    let mut l2287: i64 = 0i64;
    let mut l2288: i32 = 0i32;
    let mut l2289: i64 = 0i64;
    let mut l2290: i64 = 0i64;
    let mut l2291: i32 = 0i32;
    let mut l2292: i64 = 0i64;
    let mut l2293: i64 = 0i64;
    let mut l2294: i32 = 0i32;
    let mut l2295: i64 = 0i64;
    let mut l2296: i64 = 0i64;
    let mut l2297: i32 = 0i32;
    let mut l2298: i64 = 0i64;
    let mut l2299: i64 = 0i64;
    let mut l2300: i32 = 0i32;
    let mut l2301: i64 = 0i64;
    let mut l2302: i64 = 0i64;
    let mut l2303: i32 = 0i32;
    let mut l2304: i64 = 0i64;
    let mut l2305: i64 = 0i64;
    let mut l2306: i32 = 0i32;
    let mut l2307: i64 = 0i64;
    let mut l2308: i64 = 0i64;
    let mut l2309: i32 = 0i32;
    let mut l2310: i64 = 0i64;
    let mut l2311: i64 = 0i64;
    let mut l2312: i32 = 0i32;
    let mut l2313: i64 = 0i64;
    let mut l2314: i64 = 0i64;
    let mut l2315: i32 = 0i32;
    let mut l2316: i64 = 0i64;
    let mut l2317: i64 = 0i64;
    let mut l2318: i32 = 0i32;
    let mut l2319: i64 = 0i64;
    let mut l2320: i64 = 0i64;
    let mut l2321: i32 = 0i32;
    let mut l2322: i64 = 0i64;
    let mut l2323: i64 = 0i64;
    let mut l2324: i32 = 0i32;
    let mut l2325: i64 = 0i64;
    let mut l2326: i64 = 0i64;
    let mut l2327: i32 = 0i32;
    let mut l2328: i64 = 0i64;
    let mut l2329: i64 = 0i64;
    let mut l2330: i32 = 0i32;
    let mut l2331: i64 = 0i64;
    let mut l2332: i64 = 0i64;
    let mut l2333: i32 = 0i32;
    let mut l2334: i64 = 0i64;
    let mut l2335: i64 = 0i64;
    let mut l2336: i32 = 0i32;
    let mut l2337: i64 = 0i64;
    let mut l2338: i64 = 0i64;
    let mut l2339: i32 = 0i32;
    let mut l2340: i64 = 0i64;
    let mut l2341: i64 = 0i64;
    let mut l2342: i32 = 0i32;
    let mut l2343: i64 = 0i64;
    let mut l2344: i64 = 0i64;
    let mut l2345: i32 = 0i32;
    let mut l2346: i64 = 0i64;
    let mut l2347: i64 = 0i64;
    let mut l2348: i32 = 0i32;
    let mut l2349: i64 = 0i64;
    let mut l2350: i64 = 0i64;
    let mut l2351: i32 = 0i32;
    let mut l2352: i64 = 0i64;
    let mut l2353: i64 = 0i64;
    let mut l2354: i32 = 0i32;
    let mut l2355: i64 = 0i64;
    let mut l2356: i64 = 0i64;
    let mut l2357: i32 = 0i32;
    let mut l2358: i64 = 0i64;
    let mut l2359: i64 = 0i64;
    let mut l2360: i32 = 0i32;
    let mut l2361: i64 = 0i64;
    let mut l2362: i64 = 0i64;
    let mut l2363: i32 = 0i32;
    let mut l2364: i64 = 0i64;
    let mut l2365: i64 = 0i64;
    let mut l2366: i32 = 0i32;
    let mut l2367: i64 = 0i64;
    let mut l2368: i64 = 0i64;
    let mut l2369: i32 = 0i32;
    let mut l2370: i64 = 0i64;
    let mut l2371: i64 = 0i64;
    let mut l2372: i32 = 0i32;
    let mut l2373: i64 = 0i64;
    let mut l2374: i64 = 0i64;
    let mut l2375: i32 = 0i32;
    let mut l2376: i64 = 0i64;
    let mut l2377: i64 = 0i64;
    let mut l2378: i32 = 0i32;
    let mut l2379: i64 = 0i64;
    let mut l2380: i64 = 0i64;
    let mut l2381: i32 = 0i32;
    let mut l2382: i64 = 0i64;
    let mut l2383: i64 = 0i64;
    let mut l2384: i32 = 0i32;
    let mut l2385: i64 = 0i64;
    let mut l2386: i64 = 0i64;
    let mut l2387: i32 = 0i32;
    let mut l2388: i64 = 0i64;
    let mut l2389: i64 = 0i64;
    let mut l2390: i32 = 0i32;
    let mut l2391: i64 = 0i64;
    let mut l2392: i64 = 0i64;
    let mut l2393: i32 = 0i32;
    let mut l2394: i64 = 0i64;
    let mut l2395: i64 = 0i64;
    let mut l2396: i32 = 0i32;
    let mut l2397: i64 = 0i64;
    let mut l2398: i64 = 0i64;
    let mut l2399: i32 = 0i32;
    let mut l2400: i64 = 0i64;
    let mut l2401: i64 = 0i64;
    let mut l2402: i32 = 0i32;
    let mut l2403: i64 = 0i64;
    let mut l2404: i64 = 0i64;
    let mut l2405: i32 = 0i32;
    let mut l2406: i64 = 0i64;
    let mut l2407: i64 = 0i64;
    let mut l2408: i32 = 0i32;
    let mut l2409: i64 = 0i64;
    let mut l2410: i64 = 0i64;
    let mut l2411: i32 = 0i32;
    let mut l2412: i64 = 0i64;
    let mut l2413: i64 = 0i64;
    let mut l2414: i32 = 0i32;
    let mut l2415: i64 = 0i64;
    let mut l2416: i64 = 0i64;
    let mut l2417: i32 = 0i32;
    let mut l2418: i64 = 0i64;
    let mut l2419: i64 = 0i64;
    let mut l2420: i32 = 0i32;
    let mut l2421: i64 = 0i64;
    let mut l2422: i64 = 0i64;
    let mut l2423: i32 = 0i32;
    let mut l2424: i64 = 0i64;
    let mut l2425: i64 = 0i64;
    let mut l2426: i32 = 0i32;
    let mut l2427: i64 = 0i64;
    let mut l2428: i64 = 0i64;
    let mut l2429: i32 = 0i32;
    let mut l2430: i64 = 0i64;
    let mut l2431: i64 = 0i64;
    let mut l2432: i32 = 0i32;
    let mut l2433: i64 = 0i64;
    let mut l2434: i64 = 0i64;
    let mut l2435: i32 = 0i32;
    let mut l2436: i64 = 0i64;
    let mut l2437: i64 = 0i64;
    let mut l2438: i32 = 0i32;
    let mut l2439: i64 = 0i64;
    let mut l2440: i64 = 0i64;
    let mut l2441: i32 = 0i32;
    let mut l2442: i64 = 0i64;
    let mut l2443: i64 = 0i64;
    let mut l2444: i32 = 0i32;
    let mut l2445: i64 = 0i64;
    let mut l2446: i64 = 0i64;
    let mut l2447: i32 = 0i32;
    let mut l2448: i64 = 0i64;
    let mut l2449: i64 = 0i64;
    let mut l2450: i32 = 0i32;
    let mut l2451: i64 = 0i64;
    let mut l2452: i64 = 0i64;
    let mut l2453: i32 = 0i32;
    let mut l2454: i64 = 0i64;
    let mut l2455: i64 = 0i64;
    let mut l2456: i32 = 0i32;
    let mut l2457: i64 = 0i64;
    let mut l2458: i64 = 0i64;
    let mut l2459: i32 = 0i32;
    let mut l2460: i64 = 0i64;
    let mut l2461: i64 = 0i64;
    let mut l2462: i32 = 0i32;
    let mut l2463: i64 = 0i64;
    let mut l2464: i64 = 0i64;
    let mut l2465: i32 = 0i32;
    let mut l2466: i64 = 0i64;
    let mut l2467: i64 = 0i64;
    let mut l2468: i32 = 0i32;
    let mut l2469: i64 = 0i64;
    let mut l2470: i64 = 0i64;
    let mut l2471: i32 = 0i32;
    let mut l2472: i64 = 0i64;
    let mut l2473: i64 = 0i64;
    let mut l2474: i32 = 0i32;
    let mut l2475: i64 = 0i64;
    let mut l2476: i64 = 0i64;
    let mut l2477: i32 = 0i32;
    let mut l2478: i64 = 0i64;
    let mut l2479: i64 = 0i64;
    let mut l2480: i32 = 0i32;
    let mut l2481: i64 = 0i64;
    let mut l2482: i64 = 0i64;
    let mut l2483: i32 = 0i32;
    let mut l2484: i64 = 0i64;
    let mut l2485: i64 = 0i64;
    let mut l2486: i32 = 0i32;
    let mut l2487: i64 = 0i64;
    let mut l2488: i64 = 0i64;
    let mut l2489: i32 = 0i32;
    let mut l2490: i64 = 0i64;
    let mut l2491: i64 = 0i64;
    let mut l2492: i32 = 0i32;
    let mut l2493: i64 = 0i64;
    let mut l2494: i64 = 0i64;
    let mut l2495: i32 = 0i32;
    let mut l2496: i64 = 0i64;
    let mut l2497: i64 = 0i64;
    let mut l2498: i32 = 0i32;
    let mut l2499: i64 = 0i64;
    let mut l2500: i64 = 0i64;
    let mut l2501: i32 = 0i32;
    let mut l2502: i64 = 0i64;
    let mut l2503: i64 = 0i64;
    let mut l2504: i32 = 0i32;
    let mut l2505: i64 = 0i64;
    let mut l2506: i64 = 0i64;
    let mut l2507: i32 = 0i32;
    let mut l2508: i64 = 0i64;
    let mut l2509: i64 = 0i64;
    let mut l2510: i32 = 0i32;
    let mut l2511: i64 = 0i64;
    let mut l2512: i64 = 0i64;
    let mut l2513: i32 = 0i32;
    let mut l2514: i64 = 0i64;
    let mut l2515: i64 = 0i64;
    let mut l2516: i32 = 0i32;
    let mut l2517: i64 = 0i64;
    let mut l2518: i64 = 0i64;
    let mut l2519: i32 = 0i32;
    let mut l2520: i64 = 0i64;
    let mut l2521: i64 = 0i64;
    let mut l2522: i32 = 0i32;
    let mut l2523: i64 = 0i64;
    let mut l2524: i64 = 0i64;
    let mut l2525: i32 = 0i32;
    let mut l2526: i64 = 0i64;
    let mut l2527: i64 = 0i64;
    let mut l2528: i32 = 0i32;
    let mut l2529: i64 = 0i64;
    let mut l2530: i64 = 0i64;
    let mut l2531: i32 = 0i32;
    let mut l2532: i64 = 0i64;
    let mut l2533: i64 = 0i64;
    let mut l2534: i32 = 0i32;
    let mut l2535: i64 = 0i64;
    let mut l2536: i64 = 0i64;
    let mut l2537: i32 = 0i32;
    let mut l2538: i64 = 0i64;
    let mut l2539: i64 = 0i64;
    let mut l2540: i32 = 0i32;
    let mut l2541: i64 = 0i64;
    let mut l2542: i64 = 0i64;
    let mut l2543: i32 = 0i32;
    let mut l2544: i64 = 0i64;
    let mut l2545: i64 = 0i64;
    let mut l2546: i32 = 0i32;
    let mut l2547: i64 = 0i64;
    let mut l2548: i64 = 0i64;
    let mut l2549: i32 = 0i32;
    let mut l2550: i64 = 0i64;
    let mut l2551: i64 = 0i64;
    let mut l2552: i32 = 0i32;
    let mut l2553: i64 = 0i64;
    let mut l2554: i64 = 0i64;
    let mut l2555: i32 = 0i32;
    let mut l2556: i64 = 0i64;
    let mut l2557: i64 = 0i64;
    let mut l2558: i32 = 0i32;
    let mut l2559: i64 = 0i64;
    let mut l2560: i64 = 0i64;
    let mut l2561: i32 = 0i32;
    let mut l2562: i64 = 0i64;
    let mut l2563: i64 = 0i64;
    let mut l2564: i32 = 0i32;
    let mut l2565: i64 = 0i64;
    let mut l2566: i64 = 0i64;
    let mut l2567: i32 = 0i32;
    let mut l2568: i64 = 0i64;
    let mut l2569: i64 = 0i64;
    let mut l2570: i32 = 0i32;
    let mut l2571: i64 = 0i64;
    let mut l2572: i64 = 0i64;
    let mut l2573: i32 = 0i32;
    let mut l2574: i64 = 0i64;
    let mut l2575: i64 = 0i64;
    let mut l2576: i32 = 0i32;
    let mut l2577: i64 = 0i64;
    let mut l2578: i64 = 0i64;
    let mut l2579: i32 = 0i32;
    let mut l2580: i64 = 0i64;
    let mut l2581: i64 = 0i64;
    let mut l2582: i32 = 0i32;
    let mut l2583: i64 = 0i64;
    let mut l2584: i64 = 0i64;
    let mut l2585: i32 = 0i32;
    let mut l2586: i64 = 0i64;
    let mut l2587: i64 = 0i64;
    let mut l2588: i32 = 0i32;
    let mut l2589: i64 = 0i64;
    let mut l2590: i64 = 0i64;
    let mut l2591: i32 = 0i32;
    let mut l2592: i64 = 0i64;
    let mut l2593: i64 = 0i64;
    let mut l2594: i32 = 0i32;
    let mut l2595: i64 = 0i64;
    let mut l2596: i64 = 0i64;
    let mut l2597: i32 = 0i32;
    let mut l2598: i64 = 0i64;
    let mut l2599: i64 = 0i64;
    let mut l2600: i32 = 0i32;
    let mut l2601: i64 = 0i64;
    let mut l2602: i64 = 0i64;
    let mut l2603: i32 = 0i32;
    let mut l2604: i64 = 0i64;
    let mut l2605: i64 = 0i64;
    let mut l2606: i32 = 0i32;
    let mut l2607: i64 = 0i64;
    let mut l2608: i64 = 0i64;
    let mut l2609: i32 = 0i32;
    let mut l2610: i64 = 0i64;
    let mut l2611: i64 = 0i64;
    let mut l2612: i32 = 0i32;
    let mut l2613: i64 = 0i64;
    let mut l2614: i64 = 0i64;
    let mut l2615: i32 = 0i32;
    let mut l2616: i64 = 0i64;
    let mut l2617: i64 = 0i64;
    let mut l2618: i32 = 0i32;
    let mut l2619: i64 = 0i64;
    let mut l2620: i64 = 0i64;
    let mut l2621: i32 = 0i32;
    let mut l2622: i64 = 0i64;
    let mut l2623: i64 = 0i64;
    let mut l2624: i32 = 0i32;
    let mut l2625: i64 = 0i64;
    let mut l2626: i64 = 0i64;
    let mut l2627: i32 = 0i32;
    let mut l2628: i64 = 0i64;
    let mut l2629: i64 = 0i64;
    let mut l2630: i32 = 0i32;
    let mut l2631: i64 = 0i64;
    let mut l2632: i64 = 0i64;
    let mut l2633: i32 = 0i32;
    let mut l2634: i64 = 0i64;
    let mut l2635: i64 = 0i64;
    let mut l2636: i32 = 0i32;
    let mut l2637: i64 = 0i64;
    let mut l2638: i64 = 0i64;
    let mut l2639: i32 = 0i32;
    let mut l2640: i64 = 0i64;
    let mut l2641: i64 = 0i64;
    let mut l2642: i32 = 0i32;
    let mut l2643: i64 = 0i64;
    let mut l2644: i64 = 0i64;
    let mut l2645: i32 = 0i32;
    let mut l2646: i64 = 0i64;
    let mut l2647: i64 = 0i64;
    let mut l2648: i32 = 0i32;
    let mut l2649: i64 = 0i64;
    let mut l2650: i64 = 0i64;
    let mut l2651: i32 = 0i32;
    let mut l2652: i64 = 0i64;
    let mut l2653: i64 = 0i64;
    let mut l2654: i32 = 0i32;
    let mut l2655: i64 = 0i64;
    let mut l2656: i64 = 0i64;
    let mut l2657: i32 = 0i32;
    let mut l2658: i64 = 0i64;
    let mut l2659: i64 = 0i64;
    let mut l2660: i32 = 0i32;
    let mut l2661: i64 = 0i64;
    let mut l2662: i64 = 0i64;
    let mut l2663: i32 = 0i32;
    let mut l2664: i64 = 0i64;
    let mut l2665: i64 = 0i64;
    let mut l2666: i32 = 0i32;
    let mut l2667: i64 = 0i64;
    let mut l2668: i64 = 0i64;
    let mut l2669: i32 = 0i32;
    let mut l2670: i64 = 0i64;
    let mut l2671: i64 = 0i64;
    let mut l2672: i32 = 0i32;
    let mut l2673: i64 = 0i64;
    let mut l2674: i64 = 0i64;
    let mut l2675: i32 = 0i32;
    let mut l2676: i64 = 0i64;
    let mut l2677: i64 = 0i64;
    let mut l2678: i32 = 0i32;
    let mut l2679: i64 = 0i64;
    let mut l2680: i64 = 0i64;
    let mut l2681: i32 = 0i32;
    let mut l2682: i64 = 0i64;
    let mut l2683: i64 = 0i64;
    let mut l2684: i32 = 0i32;
    let mut l2685: i64 = 0i64;
    let mut l2686: i64 = 0i64;
    let mut l2687: i32 = 0i32;
    let mut l2688: i64 = 0i64;
    let mut l2689: i64 = 0i64;
    let mut l2690: i32 = 0i32;
    let mut l2691: i64 = 0i64;
    let mut l2692: i64 = 0i64;
    let mut l2693: i32 = 0i32;
    let mut l2694: i64 = 0i64;
    let mut l2695: i64 = 0i64;
    let mut l2696: i32 = 0i32;
    let mut l2697: i64 = 0i64;
    let mut l2698: i64 = 0i64;
    let mut l2699: i32 = 0i32;
    let mut l2700: i64 = 0i64;
    let mut l2701: i64 = 0i64;
    let mut l2702: i32 = 0i32;
    let mut l2703: i64 = 0i64;
    let mut l2704: i64 = 0i64;
    let mut l2705: i32 = 0i32;
    let mut l2706: i64 = 0i64;
    let mut l2707: i64 = 0i64;
    let mut l2708: i32 = 0i32;
    let mut l2709: i64 = 0i64;
    let mut l2710: i64 = 0i64;
    let mut l2711: i32 = 0i32;
    let mut l2712: i64 = 0i64;
    let mut l2713: i64 = 0i64;
    let mut l2714: i32 = 0i32;
    let mut l2715: i64 = 0i64;
    let mut l2716: i64 = 0i64;
    let mut l2717: i32 = 0i32;
    let mut l2718: i64 = 0i64;
    let mut l2719: i64 = 0i64;
    let mut l2720: i32 = 0i32;
    let mut l2721: i64 = 0i64;
    let mut l2722: i64 = 0i64;
    let mut l2723: i32 = 0i32;
    let mut l2724: i64 = 0i64;
    let mut l2725: i64 = 0i64;
    let mut l2726: i32 = 0i32;
    let mut l2727: i64 = 0i64;
    let mut l2728: i64 = 0i64;
    let mut l2729: i32 = 0i32;
    let mut l2730: i64 = 0i64;
    let mut l2731: i64 = 0i64;
    let mut l2732: i32 = 0i32;
    let mut l2733: i64 = 0i64;
    let mut l2734: i64 = 0i64;
    let mut l2735: i32 = 0i32;
    let mut l2736: i64 = 0i64;
    let mut l2737: i64 = 0i64;
    let mut l2738: i32 = 0i32;
    let mut l2739: i64 = 0i64;
    let mut l2740: i64 = 0i64;
    let mut l2741: i32 = 0i32;
    let mut l2742: i64 = 0i64;
    let mut l2743: i64 = 0i64;
    let mut l2744: i32 = 0i32;
    let mut l2745: i64 = 0i64;
    let mut l2746: i64 = 0i64;
    let mut l2747: i32 = 0i32;
    let mut l2748: i64 = 0i64;
    let mut l2749: i64 = 0i64;
    let mut l2750: i32 = 0i32;
    let mut l2751: i64 = 0i64;
    let mut l2752: i64 = 0i64;
    let mut l2753: i32 = 0i32;
    let mut l2754: i64 = 0i64;
    let mut l2755: i64 = 0i64;
    let mut l2756: i32 = 0i32;
    let mut l2757: i64 = 0i64;
    let mut l2758: i64 = 0i64;
    let mut l2759: i32 = 0i32;
    let mut l2760: i64 = 0i64;
    let mut l2761: i64 = 0i64;
    let mut l2762: i32 = 0i32;
    let mut l2763: i64 = 0i64;
    let mut l2764: i64 = 0i64;
    let mut l2765: i32 = 0i32;
    let mut l2766: i64 = 0i64;
    let mut l2767: i64 = 0i64;
    let mut l2768: i32 = 0i32;
    let mut l2769: i64 = 0i64;
    let mut l2770: i64 = 0i64;
    let mut l2771: i32 = 0i32;
    let mut l2772: i64 = 0i64;
    let mut l2773: i64 = 0i64;
    let mut l2774: i32 = 0i32;
    let mut l2775: i64 = 0i64;
    let mut l2776: i64 = 0i64;
    let mut l2777: i32 = 0i32;
    let mut l2778: i64 = 0i64;
    let mut l2779: i64 = 0i64;
    let mut l2780: i32 = 0i32;
    let mut l2781: i64 = 0i64;
    let mut l2782: i64 = 0i64;
    let mut l2783: i32 = 0i32;
    let mut l2784: i64 = 0i64;
    let mut l2785: i64 = 0i64;
    let mut l2786: i32 = 0i32;
    let mut l2787: i64 = 0i64;
    let mut l2788: i64 = 0i64;
    let mut l2789: i32 = 0i32;
    let mut l2790: i64 = 0i64;
    let mut l2791: i64 = 0i64;
    let mut l2792: i32 = 0i32;
    let mut l2793: i64 = 0i64;
    let mut l2794: i64 = 0i64;
    let mut l2795: i32 = 0i32;
    let mut l2796: i64 = 0i64;
    let mut l2797: i64 = 0i64;
    let mut l2798: i32 = 0i32;
    let mut l2799: i64 = 0i64;
    let mut l2800: i64 = 0i64;
    let mut l2801: i32 = 0i32;
    let mut l2802: i64 = 0i64;
    let mut l2803: i64 = 0i64;
    let mut l2804: i32 = 0i32;
    let mut l2805: i64 = 0i64;
    let mut l2806: i64 = 0i64;
    let mut l2807: i32 = 0i32;
    let mut l2808: i64 = 0i64;
    let mut l2809: i64 = 0i64;
    let mut l2810: i32 = 0i32;
    let mut l2811: i64 = 0i64;
    let mut l2812: i64 = 0i64;
    let mut l2813: i32 = 0i32;
    let mut l2814: i64 = 0i64;
    let mut l2815: i64 = 0i64;
    let mut l2816: i32 = 0i32;
    let mut l2817: i64 = 0i64;
    let mut l2818: i64 = 0i64;
    let mut l2819: i32 = 0i32;
    let mut l2820: i64 = 0i64;
    let mut l2821: i64 = 0i64;
    let mut l2822: i32 = 0i32;
    let mut l2823: i64 = 0i64;
    let mut l2824: i64 = 0i64;
    let mut l2825: i32 = 0i32;
    let mut l2826: i64 = 0i64;
    let mut l2827: i64 = 0i64;
    let mut l2828: i32 = 0i32;
    let mut l2829: i64 = 0i64;
    let mut l2830: i64 = 0i64;
    let mut l2831: i32 = 0i32;
    let mut l2832: i64 = 0i64;
    let mut l2833: i64 = 0i64;
    let mut l2834: i32 = 0i32;
    let mut l2835: i64 = 0i64;
    let mut l2836: i64 = 0i64;
    let mut l2837: i32 = 0i32;
    let mut l2838: i64 = 0i64;
    let mut l2839: i64 = 0i64;
    let mut l2840: i32 = 0i32;
    let mut l2841: i64 = 0i64;
    let mut l2842: i64 = 0i64;
    let mut l2843: i32 = 0i32;
    let mut l2844: i64 = 0i64;
    let mut l2845: i64 = 0i64;
    let mut l2846: i32 = 0i32;
    let mut l2847: i64 = 0i64;
    let mut l2848: i64 = 0i64;
    let mut l2849: i32 = 0i32;
    let mut l2850: i64 = 0i64;
    let mut l2851: i64 = 0i64;
    let mut l2852: i32 = 0i32;
    let mut l2853: i64 = 0i64;
    let mut l2854: i64 = 0i64;
    let mut l2855: i32 = 0i32;
    let mut l2856: i64 = 0i64;
    let mut l2857: i64 = 0i64;
    let mut l2858: i32 = 0i32;
    let mut l2859: i64 = 0i64;
    let mut l2860: i64 = 0i64;
    let mut l2861: i32 = 0i32;
    let mut l2862: i64 = 0i64;
    let mut l2863: i64 = 0i64;
    let mut l2864: i32 = 0i32;
    let mut l2865: i64 = 0i64;
    let mut l2866: i64 = 0i64;
    let mut l2867: i32 = 0i32;
    let mut l2868: i64 = 0i64;
    let mut l2869: i64 = 0i64;
    let mut l2870: i32 = 0i32;
    let mut l2871: i64 = 0i64;
    let mut l2872: i64 = 0i64;
    let mut l2873: i32 = 0i32;
    let mut l2874: i64 = 0i64;
    let mut l2875: i64 = 0i64;
    let mut l2876: i32 = 0i32;
    let mut l2877: i64 = 0i64;
    let mut l2878: i64 = 0i64;
    let mut l2879: i32 = 0i32;
    let mut l2880: i64 = 0i64;
    let mut l2881: i64 = 0i64;
    let mut l2882: i32 = 0i32;
    let mut l2883: i64 = 0i64;
    let mut l2884: i64 = 0i64;
    let mut l2885: i32 = 0i32;
    let mut l2886: i64 = 0i64;
    let mut l2887: i64 = 0i64;
    let mut l2888: i32 = 0i32;
    let mut l2889: i64 = 0i64;
    let mut l2890: i64 = 0i64;
    let mut l2891: i32 = 0i32;
    let mut l2892: i64 = 0i64;
    let mut l2893: i64 = 0i64;
    let mut l2894: i32 = 0i32;
    let mut l2895: i64 = 0i64;
    let mut l2896: i64 = 0i64;
    let mut l2897: i32 = 0i32;
    let mut l2898: i64 = 0i64;
    let mut l2899: i64 = 0i64;
    let mut l2900: i32 = 0i32;
    let mut l2901: i64 = 0i64;
    let mut l2902: i64 = 0i64;
    let mut l2903: i32 = 0i32;
    let mut l2904: i64 = 0i64;
    let mut l2905: i64 = 0i64;
    let mut l2906: i32 = 0i32;
    let mut l2907: i64 = 0i64;
    let mut l2908: i64 = 0i64;
    let mut l2909: i32 = 0i32;
    let mut l2910: i64 = 0i64;
    let mut l2911: i64 = 0i64;
    let mut l2912: i32 = 0i32;
    let mut l2913: i64 = 0i64;
    let mut l2914: i64 = 0i64;
    let mut l2915: i32 = 0i32;
    let mut l2916: i64 = 0i64;
    let mut l2917: i64 = 0i64;
    let mut l2918: i32 = 0i32;
    let mut l2919: i64 = 0i64;
    let mut l2920: i64 = 0i64;
    let mut l2921: i32 = 0i32;
    let mut l2922: i64 = 0i64;
    let mut l2923: i64 = 0i64;
    let mut l2924: i32 = 0i32;
    let mut l2925: i64 = 0i64;
    let mut l2926: i64 = 0i64;
    let mut l2927: i32 = 0i32;
    let mut l2928: i64 = 0i64;
    let mut l2929: i64 = 0i64;
    let mut l2930: i32 = 0i32;
    let mut l2931: i64 = 0i64;
    let mut l2932: i64 = 0i64;
    let mut l2933: i32 = 0i32;
    let mut l2934: i64 = 0i64;
    let mut l2935: i64 = 0i64;
    let mut l2936: i32 = 0i32;
    let mut l2937: i64 = 0i64;
    let mut l2938: i64 = 0i64;
    let mut l2939: i32 = 0i32;
    let mut l2940: i64 = 0i64;
    let mut l2941: i64 = 0i64;
    let mut l2942: i32 = 0i32;
    let mut l2943: i64 = 0i64;
    let mut l2944: i64 = 0i64;
    let mut l2945: i32 = 0i32;
    let mut l2946: i64 = 0i64;
    let mut l2947: i64 = 0i64;
    let mut l2948: i32 = 0i32;
    let mut l2949: i64 = 0i64;
    let mut l2950: i64 = 0i64;
    let mut l2951: i32 = 0i32;
    let mut l2952: i64 = 0i64;
    let mut l2953: i64 = 0i64;
    let mut l2954: i32 = 0i32;
    let mut l2955: i64 = 0i64;
    let mut l2956: i64 = 0i64;
    let mut l2957: i32 = 0i32;
    let mut l2958: i64 = 0i64;
    let mut l2959: i64 = 0i64;
    let mut l2960: i32 = 0i32;
    let mut l2961: i64 = 0i64;
    let mut l2962: i64 = 0i64;
    let mut l2963: i32 = 0i32;
    let mut l2964: i64 = 0i64;
    let mut l2965: i64 = 0i64;
    let mut l2966: i32 = 0i32;
    let mut l2967: i64 = 0i64;
    let mut l2968: i64 = 0i64;
    let mut l2969: i32 = 0i32;
    let mut l2970: i64 = 0i64;
    let mut l2971: i64 = 0i64;
    let mut l2972: i32 = 0i32;
    let mut l2973: i64 = 0i64;
    let mut l2974: i64 = 0i64;
    let mut l2975: i32 = 0i32;
    let mut l2976: i64 = 0i64;
    let mut l2977: i64 = 0i64;
    let mut l2978: i32 = 0i32;
    let mut l2979: i64 = 0i64;
    let mut l2980: i64 = 0i64;
    let mut l2981: i32 = 0i32;
    let mut l2982: i64 = 0i64;
    let mut l2983: i64 = 0i64;
    let mut l2984: i32 = 0i32;
    let mut l2985: i64 = 0i64;
    let mut l2986: i64 = 0i64;
    let mut l2987: i32 = 0i32;
    let mut l2988: i64 = 0i64;
    let mut l2989: i64 = 0i64;
    let mut l2990: i32 = 0i32;
    let mut l2991: i64 = 0i64;
    let mut l2992: i64 = 0i64;
    let mut l2993: i32 = 0i32;
    let mut l2994: i64 = 0i64;
    let mut l2995: i64 = 0i64;
    let mut l2996: i32 = 0i32;
    let mut l2997: i64 = 0i64;
    let mut l2998: i64 = 0i64;
    let mut l2999: i32 = 0i32;
    let mut l3000: i64 = 0i64;
    let mut l3001: i64 = 0i64;
    let mut l3002: i32 = 0i32;
    let mut l3003: i64 = 0i64;
    let mut l3004: i64 = 0i64;
    let mut l3005: i32 = 0i32;
    let mut l3006: i64 = 0i64;
    let mut l3007: i64 = 0i64;
    let mut l3008: i32 = 0i32;
    let mut l3009: i64 = 0i64;
    let mut l3010: i64 = 0i64;
    let mut l3011: i32 = 0i32;
    let mut l3012: i64 = 0i64;
    let mut l3013: i64 = 0i64;
    let mut l3014: i32 = 0i32;
    let mut l3015: i64 = 0i64;
    let mut l3016: i64 = 0i64;
    let mut l3017: i32 = 0i32;
    let mut l3018: i64 = 0i64;
    let mut l3019: i64 = 0i64;
    let mut l3020: i32 = 0i32;
    let mut l3021: i64 = 0i64;
    let mut l3022: i64 = 0i64;
    let mut l3023: i32 = 0i32;
    let mut l3024: i64 = 0i64;
    let mut l3025: i64 = 0i64;
    let mut l3026: i32 = 0i32;
    let mut l3027: i64 = 0i64;
    let mut l3028: i64 = 0i64;
    let mut l3029: i32 = 0i32;
    let mut l3030: i64 = 0i64;
    let mut l3031: i64 = 0i64;
    let mut l3032: i32 = 0i32;
    let mut l3033: i64 = 0i64;
    let mut l3034: i64 = 0i64;
    let mut l3035: i32 = 0i32;
    let mut l3036: i64 = 0i64;
    let mut l3037: i64 = 0i64;
    let mut l3038: i32 = 0i32;
    let mut l3039: i64 = 0i64;
    let mut l3040: i64 = 0i64;
    let mut l3041: i32 = 0i32;
    let mut l3042: i64 = 0i64;
    let mut l3043: i64 = 0i64;
    let mut l3044: i32 = 0i32;
    let mut l3045: i64 = 0i64;
    let mut l3046: i64 = 0i64;
    let mut l3047: i32 = 0i32;
    let mut l3048: i64 = 0i64;
    let mut l3049: i64 = 0i64;
    let mut l3050: i32 = 0i32;
    let mut l3051: i64 = 0i64;
    let mut l3052: i64 = 0i64;
    let mut l3053: i32 = 0i32;
    let mut l3054: i64 = 0i64;
    let mut l3055: i64 = 0i64;
    let mut l3056: i32 = 0i32;
    let mut l3057: i64 = 0i64;
    let mut l3058: i64 = 0i64;
    let mut l3059: i32 = 0i32;
    let mut l3060: i64 = 0i64;
    let mut l3061: i64 = 0i64;
    let mut l3062: i32 = 0i32;
    let mut l3063: i64 = 0i64;
    let mut l3064: i64 = 0i64;
    let mut l3065: i32 = 0i32;
    let mut l3066: i64 = 0i64;
    let mut l3067: i64 = 0i64;
    let mut l3068: i32 = 0i32;
    let mut l3069: i64 = 0i64;
    let mut l3070: i64 = 0i64;
    let mut l3071: i32 = 0i32;
    let mut l3072: i64 = 0i64;
    let mut l3073: i64 = 0i64;
    let mut l3074: i32 = 0i32;
    let mut l3075: i64 = 0i64;
    let mut l3076: i64 = 0i64;
    let mut l3077: i32 = 0i32;
    let mut l3078: i64 = 0i64;
    let mut l3079: i64 = 0i64;
    let mut l3080: i32 = 0i32;
    let mut l3081: i64 = 0i64;
    let mut l3082: i64 = 0i64;
    let mut l3083: i32 = 0i32;
    let mut l3084: i64 = 0i64;
    let mut l3085: i64 = 0i64;
    let mut l3086: i32 = 0i32;
    let mut l3087: i64 = 0i64;
    let mut l3088: i64 = 0i64;
    let mut l3089: i32 = 0i32;
    let mut l3090: i64 = 0i64;
    let mut l3091: i64 = 0i64;
    let mut l3092: i32 = 0i32;
    let mut l3093: i64 = 0i64;
    let mut l3094: i64 = 0i64;
    let mut l3095: i32 = 0i32;
    let mut l3096: i64 = 0i64;
    let mut l3097: i64 = 0i64;
    let mut l3098: i32 = 0i32;
    let mut l3099: i64 = 0i64;
    let mut l3100: i64 = 0i64;
    let mut l3101: i32 = 0i32;
    let mut l3102: i64 = 0i64;
    let mut l3103: i64 = 0i64;
    let mut l3104: i32 = 0i32;
    let mut l3105: i64 = 0i64;
    let mut l3106: i64 = 0i64;
    let mut l3107: i32 = 0i32;
    let mut l3108: i64 = 0i64;
    let mut l3109: i64 = 0i64;
    let mut l3110: i32 = 0i32;
    let mut l3111: i64 = 0i64;
    let mut l3112: i64 = 0i64;
    let mut l3113: i32 = 0i32;
    let mut l3114: i64 = 0i64;
    let mut l3115: i64 = 0i64;
    let mut l3116: i32 = 0i32;
    let mut l3117: i64 = 0i64;
    let mut l3118: i64 = 0i64;
    let mut l3119: i32 = 0i32;
    let mut l3120: i64 = 0i64;
    let mut l3121: i64 = 0i64;
    let mut l3122: i32 = 0i32;
    let mut l3123: i64 = 0i64;
    let mut l3124: i64 = 0i64;
    let mut l3125: i32 = 0i32;
    let mut l3126: i64 = 0i64;
    let mut l3127: i64 = 0i64;
    let mut l3128: i32 = 0i32;
    let mut l3129: i64 = 0i64;
    let mut l3130: i64 = 0i64;
    let mut l3131: i32 = 0i32;
    let mut l3132: i64 = 0i64;
    let mut l3133: i64 = 0i64;
    let mut l3134: i32 = 0i32;
    let mut l3135: i64 = 0i64;
    let mut l3136: i64 = 0i64;
    let mut l3137: i32 = 0i32;
    let mut l3138: i64 = 0i64;
    let mut l3139: i64 = 0i64;
    let mut l3140: i32 = 0i32;
    let mut l3141: i64 = 0i64;
    let mut l3142: i64 = 0i64;
    let mut l3143: i32 = 0i32;
    let mut l3144: i64 = 0i64;
    let mut l3145: i64 = 0i64;
    let mut l3146: i32 = 0i32;
    let mut l3147: i64 = 0i64;
    let mut l3148: i64 = 0i64;
    let mut l3149: i32 = 0i32;
    let mut l3150: i64 = 0i64;
    let mut l3151: i64 = 0i64;
    let mut l3152: i32 = 0i32;
    let mut l3153: i64 = 0i64;
    let mut l3154: i64 = 0i64;
    let mut l3155: i32 = 0i32;
    let mut l3156: i64 = 0i64;
    let mut l3157: i64 = 0i64;
    let mut l3158: i32 = 0i32;
    let mut l3159: i64 = 0i64;
    let mut l3160: i64 = 0i64;
    let mut l3161: i32 = 0i32;
    let mut l3162: i64 = 0i64;
    let mut l3163: i64 = 0i64;
    let mut l3164: i32 = 0i32;
    let mut l3165: i64 = 0i64;
    let mut l3166: i64 = 0i64;
    let mut l3167: i32 = 0i32;
    let mut l3168: i64 = 0i64;
    let mut l3169: i64 = 0i64;
    let mut l3170: i32 = 0i32;
    let mut l3171: i64 = 0i64;
    let mut l3172: i64 = 0i64;
    let mut l3173: i32 = 0i32;
    let mut l3174: i64 = 0i64;
    let mut l3175: i64 = 0i64;
    let mut l3176: i32 = 0i32;
    let mut l3177: i64 = 0i64;
    let mut l3178: i64 = 0i64;
    let mut l3179: i32 = 0i32;
    let mut l3180: i64 = 0i64;
    let mut l3181: i64 = 0i64;
    let mut l3182: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        }
    }
    vm.set_mapped_i32(g_map, 0usize, 1i32)?;
    l0 = 1114116i64;
    l1 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i64_store(vm, 0, l2, 0u32, l0)?;
    ops::i64_store(vm, 0, l2, 8u32, l1)?;
    vm.set_mapped_i32(g_map, 1usize, l2)?;
    l3 = 1114118i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    vm.set_mapped_i32(g_map, 2usize, l5)?;
    l6 = 1114119i64;
    l7 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    vm.set_mapped_i32(g_map, 3usize, l8)?;
    l9 = 1114122i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    vm.set_mapped_i32(g_map, 4usize, l11)?;
    l12 = 1114123i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    vm.set_mapped_i32(g_map, 5usize, l14)?;
    l15 = 1114239i64;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    vm.set_mapped_i32(g_map, 6usize, l17)?;
    l18 = 1114302i64;
    l19 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    vm.set_mapped_i32(g_map, 7usize, l20)?;
    l21 = 1114303i64;
    l22 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    vm.set_mapped_i32(g_map, 8usize, l23)?;
    l24 = 1114304i64;
    l25 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    vm.set_mapped_i32(g_map, 9usize, l26)?;
    l27 = 1114307i64;
    l28 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    vm.set_mapped_i32(g_map, 10usize, l29)?;
    l30 = 1114315i64;
    l31 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i64_store(vm, 0, l32, 0u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    vm.set_mapped_i32(g_map, 11usize, l32)?;
    l33 = 1114316i64;
    l34 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i64_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    vm.set_mapped_i32(g_map, 12usize, l35)?;
    l36 = 1114318i64;
    l37 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l38 = s_i32_0;
    ops::i64_store(vm, 0, l38, 0u32, l36)?;
    ops::i64_store(vm, 0, l38, 8u32, l37)?;
    vm.set_mapped_i32(g_map, 13usize, l38)?;
    l39 = 1114319i64;
    l40 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    vm.set_mapped_i32(g_map, 14usize, l41)?;
    l42 = 1114347i64;
    l43 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i64_store(vm, 0, l44, 0u32, l42)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    vm.set_mapped_i32(g_map, 15usize, l44)?;
    l45 = 1114348i64;
    l46 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    vm.set_mapped_i32(g_map, 16usize, l47)?;
    l48 = 1114358i64;
    l49 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l50 = s_i32_0;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    vm.set_mapped_i32(g_map, 17usize, l50)?;
    l51 = 1114359i64;
    l52 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    vm.set_mapped_i32(g_map, 18usize, l53)?;
    l54 = 1114360i64;
    l55 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l56 = s_i32_0;
    ops::i64_store(vm, 0, l56, 0u32, l54)?;
    ops::i64_store(vm, 0, l56, 8u32, l55)?;
    vm.set_mapped_i32(g_map, 19usize, l56)?;
    l57 = 1114361i64;
    l58 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    vm.set_mapped_i32(g_map, 20usize, l59)?;
    l60 = 1114362i64;
    l61 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i64_store(vm, 0, l62, 0u32, l60)?;
    ops::i64_store(vm, 0, l62, 8u32, l61)?;
    vm.set_mapped_i32(g_map, 21usize, l62)?;
    l63 = 1114363i64;
    l64 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l65 = s_i32_0;
    ops::i64_store(vm, 0, l65, 0u32, l63)?;
    ops::i64_store(vm, 0, l65, 8u32, l64)?;
    vm.set_mapped_i32(g_map, 22usize, l65)?;
    l66 = 1114367i64;
    l67 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i64_store(vm, 0, l68, 0u32, l66)?;
    ops::i64_store(vm, 0, l68, 8u32, l67)?;
    vm.set_mapped_i32(g_map, 23usize, l68)?;
    l69 = 1114368i64;
    l70 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i64_store(vm, 0, l71, 0u32, l69)?;
    ops::i64_store(vm, 0, l71, 8u32, l70)?;
    vm.set_mapped_i32(g_map, 24usize, l71)?;
    l72 = 1114370i64;
    l73 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i64_store(vm, 0, l74, 0u32, l72)?;
    ops::i64_store(vm, 0, l74, 8u32, l73)?;
    vm.set_mapped_i32(g_map, 25usize, l74)?;
    l75 = 1114371i64;
    l76 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l77 = s_i32_0;
    ops::i64_store(vm, 0, l77, 0u32, l75)?;
    ops::i64_store(vm, 0, l77, 8u32, l76)?;
    vm.set_mapped_i32(g_map, 26usize, l77)?;
    l78 = 1114372i64;
    l79 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i64_store(vm, 0, l80, 0u32, l78)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    vm.set_mapped_i32(g_map, 27usize, l80)?;
    l81 = 1114373i64;
    l82 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l83 = s_i32_0;
    ops::i64_store(vm, 0, l83, 0u32, l81)?;
    ops::i64_store(vm, 0, l83, 8u32, l82)?;
    vm.set_mapped_i32(g_map, 28usize, l83)?;
    l84 = 1114374i64;
    l85 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l86 = s_i32_0;
    ops::i64_store(vm, 0, l86, 0u32, l84)?;
    ops::i64_store(vm, 0, l86, 8u32, l85)?;
    vm.set_mapped_i32(g_map, 29usize, l86)?;
    l87 = 1114375i64;
    l88 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l89 = s_i32_0;
    ops::i64_store(vm, 0, l89, 0u32, l87)?;
    ops::i64_store(vm, 0, l89, 8u32, l88)?;
    vm.set_mapped_i32(g_map, 30usize, l89)?;
    l90 = 1114376i64;
    l91 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l92 = s_i32_0;
    ops::i64_store(vm, 0, l92, 0u32, l90)?;
    ops::i64_store(vm, 0, l92, 8u32, l91)?;
    vm.set_mapped_i32(g_map, 31usize, l92)?;
    l93 = 1114380i64;
    l94 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l95 = s_i32_0;
    ops::i64_store(vm, 0, l95, 0u32, l93)?;
    ops::i64_store(vm, 0, l95, 8u32, l94)?;
    vm.set_mapped_i32(g_map, 32usize, l95)?;
    l96 = 1114381i64;
    l97 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l98 = s_i32_0;
    ops::i64_store(vm, 0, l98, 0u32, l96)?;
    ops::i64_store(vm, 0, l98, 8u32, l97)?;
    vm.set_mapped_i32(g_map, 33usize, l98)?;
    l99 = 1114382i64;
    l100 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l101 = s_i32_0;
    ops::i64_store(vm, 0, l101, 0u32, l99)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l101, 8u32, l100)?;
    vm.set_mapped_i32(g_map, 34usize, l101)?;
    l102 = 1114383i64;
    l103 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l104 = s_i32_0;
    ops::i64_store(vm, 0, l104, 0u32, l102)?;
    ops::i64_store(vm, 0, l104, 8u32, l103)?;
    vm.set_mapped_i32(g_map, 35usize, l104)?;
    l105 = 1114386i64;
    l106 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l107 = s_i32_0;
    ops::i64_store(vm, 0, l107, 0u32, l105)?;
    ops::i64_store(vm, 0, l107, 8u32, l106)?;
    vm.set_mapped_i32(g_map, 36usize, l107)?;
    l108 = 1114387i64;
    l109 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i64_store(vm, 0, l110, 0u32, l108)?;
    ops::i64_store(vm, 0, l110, 8u32, l109)?;
    vm.set_mapped_i32(g_map, 37usize, l110)?;
    l111 = 1114388i64;
    l112 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l113 = s_i32_0;
    ops::i64_store(vm, 0, l113, 0u32, l111)?;
    ops::i64_store(vm, 0, l113, 8u32, l112)?;
    vm.set_mapped_i32(g_map, 38usize, l113)?;
    l114 = 1114390i64;
    l115 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l116 = s_i32_0;
    ops::i64_store(vm, 0, l116, 0u32, l114)?;
    ops::i64_store(vm, 0, l116, 8u32, l115)?;
    vm.set_mapped_i32(g_map, 39usize, l116)?;
    l117 = 1114391i64;
    l118 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l119 = s_i32_0;
    ops::i64_store(vm, 0, l119, 0u32, l117)?;
    ops::i64_store(vm, 0, l119, 8u32, l118)?;
    vm.set_mapped_i32(g_map, 40usize, l119)?;
    l120 = 1114392i64;
    l121 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l122 = s_i32_0;
    ops::i64_store(vm, 0, l122, 0u32, l120)?;
    ops::i64_store(vm, 0, l122, 8u32, l121)?;
    vm.set_mapped_i32(g_map, 41usize, l122)?;
    l123 = 1114408i64;
    l124 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l125 = s_i32_0;
    ops::i64_store(vm, 0, l125, 0u32, l123)?;
    ops::i64_store(vm, 0, l125, 8u32, l124)?;
    vm.set_mapped_i32(g_map, 42usize, l125)?;
    l126 = 1114410i64;
    l127 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l128 = s_i32_0;
    ops::i64_store(vm, 0, l128, 0u32, l126)?;
    ops::i64_store(vm, 0, l128, 8u32, l127)?;
    vm.set_mapped_i32(g_map, 43usize, l128)?;
    l129 = 1114411i64;
    l130 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l131 = s_i32_0;
    ops::i64_store(vm, 0, l131, 0u32, l129)?;
    ops::i64_store(vm, 0, l131, 8u32, l130)?;
    vm.set_mapped_i32(g_map, 44usize, l131)?;
    l132 = 1114412i64;
    l133 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l134 = s_i32_0;
    ops::i64_store(vm, 0, l134, 0u32, l132)?;
    ops::i64_store(vm, 0, l134, 8u32, l133)?;
    vm.set_mapped_i32(g_map, 45usize, l134)?;
    l135 = 1114413i64;
    l136 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l137 = s_i32_0;
    ops::i64_store(vm, 0, l137, 0u32, l135)?;
    ops::i64_store(vm, 0, l137, 8u32, l136)?;
    vm.set_mapped_i32(g_map, 46usize, l137)?;
    l138 = 1114414i64;
    l139 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l140 = s_i32_0;
    ops::i64_store(vm, 0, l140, 0u32, l138)?;
    ops::i64_store(vm, 0, l140, 8u32, l139)?;
    vm.set_mapped_i32(g_map, 47usize, l140)?;
    l141 = 1114415i64;
    l142 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l143 = s_i32_0;
    ops::i64_store(vm, 0, l143, 0u32, l141)?;
    ops::i64_store(vm, 0, l143, 8u32, l142)?;
    vm.set_mapped_i32(g_map, 48usize, l143)?;
    l144 = 1114418i64;
    l145 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l146 = s_i32_0;
    ops::i64_store(vm, 0, l146, 0u32, l144)?;
    ops::i64_store(vm, 0, l146, 8u32, l145)?;
    vm.set_mapped_i32(g_map, 49usize, l146)?;
    l147 = 1114420i64;
    l148 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l149 = s_i32_0;
    ops::i64_store(vm, 0, l149, 0u32, l147)?;
    ops::i64_store(vm, 0, l149, 8u32, l148)?;
    vm.set_mapped_i32(g_map, 50usize, l149)?;
    l150 = 1114422i64;
    l151 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l152 = s_i32_0;
    ops::i64_store(vm, 0, l152, 0u32, l150)?;
    ops::i64_store(vm, 0, l152, 8u32, l151)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 51usize, l152)?;
    l153 = 1114423i64;
    l154 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l155 = s_i32_0;
    ops::i64_store(vm, 0, l155, 0u32, l153)?;
    ops::i64_store(vm, 0, l155, 8u32, l154)?;
    vm.set_mapped_i32(g_map, 52usize, l155)?;
    l156 = 1114424i64;
    l157 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l158 = s_i32_0;
    ops::i64_store(vm, 0, l158, 0u32, l156)?;
    ops::i64_store(vm, 0, l158, 8u32, l157)?;
    vm.set_mapped_i32(g_map, 53usize, l158)?;
    l159 = 1114425i64;
    l160 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l161 = s_i32_0;
    ops::i64_store(vm, 0, l161, 0u32, l159)?;
    ops::i64_store(vm, 0, l161, 8u32, l160)?;
    vm.set_mapped_i32(g_map, 54usize, l161)?;
    l162 = 1114426i64;
    l163 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l164 = s_i32_0;
    ops::i64_store(vm, 0, l164, 0u32, l162)?;
    ops::i64_store(vm, 0, l164, 8u32, l163)?;
    vm.set_mapped_i32(g_map, 55usize, l164)?;
    l165 = 1114427i64;
    l166 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l167 = s_i32_0;
    ops::i64_store(vm, 0, l167, 0u32, l165)?;
    ops::i64_store(vm, 0, l167, 8u32, l166)?;
    vm.set_mapped_i32(g_map, 56usize, l167)?;
    l168 = 1114428i64;
    l169 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l170 = s_i32_0;
    ops::i64_store(vm, 0, l170, 0u32, l168)?;
    ops::i64_store(vm, 0, l170, 8u32, l169)?;
    vm.set_mapped_i32(g_map, 57usize, l170)?;
    l171 = 1114452i64;
    l172 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l173 = s_i32_0;
    ops::i64_store(vm, 0, l173, 0u32, l171)?;
    ops::i64_store(vm, 0, l173, 8u32, l172)?;
    vm.set_mapped_i32(g_map, 58usize, l173)?;
    l174 = 1114453i64;
    l175 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l176 = s_i32_0;
    ops::i64_store(vm, 0, l176, 0u32, l174)?;
    ops::i64_store(vm, 0, l176, 8u32, l175)?;
    vm.set_mapped_i32(g_map, 59usize, l176)?;
    l177 = 1114500i64;
    l178 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l179 = s_i32_0;
    ops::i64_store(vm, 0, l179, 0u32, l177)?;
    ops::i64_store(vm, 0, l179, 8u32, l178)?;
    vm.set_mapped_i32(g_map, 60usize, l179)?;
    l180 = 1114501i64;
    l181 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l182 = s_i32_0;
    ops::i64_store(vm, 0, l182, 0u32, l180)?;
    ops::i64_store(vm, 0, l182, 8u32, l181)?;
    vm.set_mapped_i32(g_map, 61usize, l182)?;
    l183 = 1114502i64;
    l184 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l185 = s_i32_0;
    ops::i64_store(vm, 0, l185, 0u32, l183)?;
    ops::i64_store(vm, 0, l185, 8u32, l184)?;
    vm.set_mapped_i32(g_map, 62usize, l185)?;
    l186 = 1114503i64;
    l187 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l188 = s_i32_0;
    ops::i64_store(vm, 0, l188, 0u32, l186)?;
    ops::i64_store(vm, 0, l188, 8u32, l187)?;
    vm.set_mapped_i32(g_map, 63usize, l188)?;
    l189 = 1114505i64;
    l190 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l191 = s_i32_0;
    ops::i64_store(vm, 0, l191, 0u32, l189)?;
    ops::i64_store(vm, 0, l191, 8u32, l190)?;
    vm.set_mapped_i32(g_map, 64usize, l191)?;
    l192 = 1114506i64;
    l193 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l194 = s_i32_0;
    ops::i64_store(vm, 0, l194, 0u32, l192)?;
    ops::i64_store(vm, 0, l194, 8u32, l193)?;
    vm.set_mapped_i32(g_map, 65usize, l194)?;
    l195 = 1114507i64;
    l196 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l197 = s_i32_0;
    ops::i64_store(vm, 0, l197, 0u32, l195)?;
    ops::i64_store(vm, 0, l197, 8u32, l196)?;
    vm.set_mapped_i32(g_map, 66usize, l197)?;
    l198 = 1114508i64;
    l199 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l200 = s_i32_0;
    ops::i64_store(vm, 0, l200, 0u32, l198)?;
    ops::i64_store(vm, 0, l200, 8u32, l199)?;
    vm.set_mapped_i32(g_map, 67usize, l200)?;
    l201 = 1114509i64;
    l202 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l203 = s_i32_0;
    ops::i64_store(vm, 0, l203, 0u32, l201)?;
    ops::i64_store(vm, 0, l203, 8u32, l202)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 68usize, l203)?;
    l204 = 1114623i64;
    l205 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l206 = s_i32_0;
    ops::i64_store(vm, 0, l206, 0u32, l204)?;
    ops::i64_store(vm, 0, l206, 8u32, l205)?;
    vm.set_mapped_i32(g_map, 69usize, l206)?;
    l207 = 1114624i64;
    l208 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l209 = s_i32_0;
    ops::i64_store(vm, 0, l209, 0u32, l207)?;
    ops::i64_store(vm, 0, l209, 8u32, l208)?;
    vm.set_mapped_i32(g_map, 70usize, l209)?;
    l210 = 1114625i64;
    l211 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l212 = s_i32_0;
    ops::i64_store(vm, 0, l212, 0u32, l210)?;
    ops::i64_store(vm, 0, l212, 8u32, l211)?;
    vm.set_mapped_i32(g_map, 71usize, l212)?;
    l213 = 1114626i64;
    l214 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l215 = s_i32_0;
    ops::i64_store(vm, 0, l215, 0u32, l213)?;
    ops::i64_store(vm, 0, l215, 8u32, l214)?;
    vm.set_mapped_i32(g_map, 72usize, l215)?;
    l216 = 1114627i64;
    l217 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l218 = s_i32_0;
    ops::i64_store(vm, 0, l218, 0u32, l216)?;
    ops::i64_store(vm, 0, l218, 8u32, l217)?;
    vm.set_mapped_i32(g_map, 73usize, l218)?;
    l219 = 1114628i64;
    l220 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l221 = s_i32_0;
    ops::i64_store(vm, 0, l221, 0u32, l219)?;
    ops::i64_store(vm, 0, l221, 8u32, l220)?;
    vm.set_mapped_i32(g_map, 74usize, l221)?;
    l222 = 1114629i64;
    l223 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l224 = s_i32_0;
    ops::i64_store(vm, 0, l224, 0u32, l222)?;
    ops::i64_store(vm, 0, l224, 8u32, l223)?;
    vm.set_mapped_i32(g_map, 75usize, l224)?;
    l225 = 1114630i64;
    l226 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l227 = s_i32_0;
    ops::i64_store(vm, 0, l227, 0u32, l225)?;
    ops::i64_store(vm, 0, l227, 8u32, l226)?;
    vm.set_mapped_i32(g_map, 76usize, l227)?;
    l228 = 1114647i64;
    l229 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l230 = s_i32_0;
    ops::i64_store(vm, 0, l230, 0u32, l228)?;
    ops::i64_store(vm, 0, l230, 8u32, l229)?;
    vm.set_mapped_i32(g_map, 77usize, l230)?;
    l231 = 1114651i64;
    l232 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l233 = s_i32_0;
    ops::i64_store(vm, 0, l233, 0u32, l231)?;
    ops::i64_store(vm, 0, l233, 8u32, l232)?;
    vm.set_mapped_i32(g_map, 78usize, l233)?;
    l234 = 1114652i64;
    l235 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l236 = s_i32_0;
    ops::i64_store(vm, 0, l236, 0u32, l234)?;
    ops::i64_store(vm, 0, l236, 8u32, l235)?;
    vm.set_mapped_i32(g_map, 79usize, l236)?;
    l237 = 1114653i64;
    l238 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l239 = s_i32_0;
    ops::i64_store(vm, 0, l239, 0u32, l237)?;
    ops::i64_store(vm, 0, l239, 8u32, l238)?;
    vm.set_mapped_i32(g_map, 80usize, l239)?;
    l240 = 1114654i64;
    l241 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l242 = s_i32_0;
    ops::i64_store(vm, 0, l242, 0u32, l240)?;
    ops::i64_store(vm, 0, l242, 8u32, l241)?;
    vm.set_mapped_i32(g_map, 81usize, l242)?;
    l243 = 1114655i64;
    l244 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l245 = s_i32_0;
    ops::i64_store(vm, 0, l245, 0u32, l243)?;
    ops::i64_store(vm, 0, l245, 8u32, l244)?;
    vm.set_mapped_i32(g_map, 82usize, l245)?;
    l246 = 1114656i64;
    l247 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l248 = s_i32_0;
    ops::i64_store(vm, 0, l248, 0u32, l246)?;
    ops::i64_store(vm, 0, l248, 8u32, l247)?;
    vm.set_mapped_i32(g_map, 83usize, l248)?;
    l249 = 1114657i64;
    l250 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l251 = s_i32_0;
    ops::i64_store(vm, 0, l251, 0u32, l249)?;
    ops::i64_store(vm, 0, l251, 8u32, l250)?;
    vm.set_mapped_i32(g_map, 84usize, l251)?;
    l252 = 1114658i64;
    l253 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l254 = s_i32_0;
    ops::i64_store(vm, 0, l254, 0u32, l252)?;
    ops::i64_store(vm, 0, l254, 8u32, l253)?;
    vm.set_mapped_i32(g_map, 85usize, l254)?;
    vm.deduct_1(host)?;
    l255 = 1114659i64;
    l256 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l257 = s_i32_0;
    ops::i64_store(vm, 0, l257, 0u32, l255)?;
    ops::i64_store(vm, 0, l257, 8u32, l256)?;
    vm.set_mapped_i32(g_map, 86usize, l257)?;
    l258 = 1114660i64;
    l259 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l260 = s_i32_0;
    ops::i64_store(vm, 0, l260, 0u32, l258)?;
    ops::i64_store(vm, 0, l260, 8u32, l259)?;
    vm.set_mapped_i32(g_map, 87usize, l260)?;
    l261 = 1114661i64;
    l262 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l263 = s_i32_0;
    ops::i64_store(vm, 0, l263, 0u32, l261)?;
    ops::i64_store(vm, 0, l263, 8u32, l262)?;
    vm.set_mapped_i32(g_map, 88usize, l263)?;
    l264 = 1114662i64;
    l265 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l266 = s_i32_0;
    ops::i64_store(vm, 0, l266, 0u32, l264)?;
    ops::i64_store(vm, 0, l266, 8u32, l265)?;
    vm.set_mapped_i32(g_map, 89usize, l266)?;
    l267 = 1114663i64;
    l268 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l269 = s_i32_0;
    ops::i64_store(vm, 0, l269, 0u32, l267)?;
    ops::i64_store(vm, 0, l269, 8u32, l268)?;
    vm.set_mapped_i32(g_map, 90usize, l269)?;
    l270 = 1114664i64;
    l271 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l272 = s_i32_0;
    ops::i64_store(vm, 0, l272, 0u32, l270)?;
    ops::i64_store(vm, 0, l272, 8u32, l271)?;
    vm.set_mapped_i32(g_map, 91usize, l272)?;
    l273 = 1114665i64;
    l274 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l275 = s_i32_0;
    ops::i64_store(vm, 0, l275, 0u32, l273)?;
    ops::i64_store(vm, 0, l275, 8u32, l274)?;
    vm.set_mapped_i32(g_map, 92usize, l275)?;
    l276 = 1114666i64;
    l277 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l278 = s_i32_0;
    ops::i64_store(vm, 0, l278, 0u32, l276)?;
    ops::i64_store(vm, 0, l278, 8u32, l277)?;
    vm.set_mapped_i32(g_map, 93usize, l278)?;
    l279 = 1114667i64;
    l280 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l281 = s_i32_0;
    ops::i64_store(vm, 0, l281, 0u32, l279)?;
    ops::i64_store(vm, 0, l281, 8u32, l280)?;
    vm.set_mapped_i32(g_map, 94usize, l281)?;
    l282 = 1114668i64;
    l283 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l284 = s_i32_0;
    ops::i64_store(vm, 0, l284, 0u32, l282)?;
    ops::i64_store(vm, 0, l284, 8u32, l283)?;
    vm.set_mapped_i32(g_map, 95usize, l284)?;
    l285 = 1114669i64;
    l286 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l287 = s_i32_0;
    ops::i64_store(vm, 0, l287, 0u32, l285)?;
    ops::i64_store(vm, 0, l287, 8u32, l286)?;
    vm.set_mapped_i32(g_map, 96usize, l287)?;
    l288 = 1114670i64;
    l289 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l290 = s_i32_0;
    ops::i64_store(vm, 0, l290, 0u32, l288)?;
    ops::i64_store(vm, 0, l290, 8u32, l289)?;
    vm.set_mapped_i32(g_map, 97usize, l290)?;
    l291 = 1114671i64;
    l292 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l293 = s_i32_0;
    ops::i64_store(vm, 0, l293, 0u32, l291)?;
    ops::i64_store(vm, 0, l293, 8u32, l292)?;
    vm.set_mapped_i32(g_map, 98usize, l293)?;
    l294 = 1114672i64;
    l295 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l296 = s_i32_0;
    ops::i64_store(vm, 0, l296, 0u32, l294)?;
    ops::i64_store(vm, 0, l296, 8u32, l295)?;
    vm.set_mapped_i32(g_map, 99usize, l296)?;
    l297 = 1114673i64;
    l298 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l299 = s_i32_0;
    ops::i64_store(vm, 0, l299, 0u32, l297)?;
    ops::i64_store(vm, 0, l299, 8u32, l298)?;
    vm.set_mapped_i32(g_map, 100usize, l299)?;
    l300 = 1114677i64;
    l301 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l302 = s_i32_0;
    ops::i64_store(vm, 0, l302, 0u32, l300)?;
    ops::i64_store(vm, 0, l302, 8u32, l301)?;
    vm.set_mapped_i32(g_map, 101usize, l302)?;
    l303 = 1114678i64;
    l304 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l305 = s_i32_0;
    ops::i64_store(vm, 0, l305, 0u32, l303)?;
    ops::i64_store(vm, 0, l305, 8u32, l304)?;
    vm.set_mapped_i32(g_map, 102usize, l305)?;
    vm.deduct_1(host)?;
    l306 = 1114679i64;
    l307 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l308 = s_i32_0;
    ops::i64_store(vm, 0, l308, 0u32, l306)?;
    ops::i64_store(vm, 0, l308, 8u32, l307)?;
    vm.set_mapped_i32(g_map, 103usize, l308)?;
    l309 = 1114680i64;
    l310 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l311 = s_i32_0;
    ops::i64_store(vm, 0, l311, 0u32, l309)?;
    ops::i64_store(vm, 0, l311, 8u32, l310)?;
    vm.set_mapped_i32(g_map, 104usize, l311)?;
    l312 = 1114681i64;
    l313 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l314 = s_i32_0;
    ops::i64_store(vm, 0, l314, 0u32, l312)?;
    ops::i64_store(vm, 0, l314, 8u32, l313)?;
    vm.set_mapped_i32(g_map, 105usize, l314)?;
    l315 = 1114682i64;
    l316 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l317 = s_i32_0;
    ops::i64_store(vm, 0, l317, 0u32, l315)?;
    ops::i64_store(vm, 0, l317, 8u32, l316)?;
    vm.set_mapped_i32(g_map, 106usize, l317)?;
    l318 = 1114683i64;
    l319 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l320 = s_i32_0;
    ops::i64_store(vm, 0, l320, 0u32, l318)?;
    ops::i64_store(vm, 0, l320, 8u32, l319)?;
    vm.set_mapped_i32(g_map, 107usize, l320)?;
    l321 = 1114684i64;
    l322 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l323 = s_i32_0;
    ops::i64_store(vm, 0, l323, 0u32, l321)?;
    ops::i64_store(vm, 0, l323, 8u32, l322)?;
    vm.set_mapped_i32(g_map, 108usize, l323)?;
    l324 = 1114685i64;
    l325 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l326 = s_i32_0;
    ops::i64_store(vm, 0, l326, 0u32, l324)?;
    ops::i64_store(vm, 0, l326, 8u32, l325)?;
    vm.set_mapped_i32(g_map, 109usize, l326)?;
    l327 = 1114686i64;
    l328 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l329 = s_i32_0;
    ops::i64_store(vm, 0, l329, 0u32, l327)?;
    ops::i64_store(vm, 0, l329, 8u32, l328)?;
    vm.set_mapped_i32(g_map, 110usize, l329)?;
    l330 = 1114687i64;
    l331 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l332 = s_i32_0;
    ops::i64_store(vm, 0, l332, 0u32, l330)?;
    ops::i64_store(vm, 0, l332, 8u32, l331)?;
    vm.set_mapped_i32(g_map, 111usize, l332)?;
    l333 = 1114688i64;
    l334 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l335 = s_i32_0;
    ops::i64_store(vm, 0, l335, 0u32, l333)?;
    ops::i64_store(vm, 0, l335, 8u32, l334)?;
    vm.set_mapped_i32(g_map, 112usize, l335)?;
    l336 = 1114689i64;
    l337 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l338 = s_i32_0;
    ops::i64_store(vm, 0, l338, 0u32, l336)?;
    ops::i64_store(vm, 0, l338, 8u32, l337)?;
    vm.set_mapped_i32(g_map, 113usize, l338)?;
    l339 = 1114690i64;
    l340 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l341 = s_i32_0;
    ops::i64_store(vm, 0, l341, 0u32, l339)?;
    ops::i64_store(vm, 0, l341, 8u32, l340)?;
    vm.set_mapped_i32(g_map, 114usize, l341)?;
    l342 = 1114691i64;
    l343 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l344 = s_i32_0;
    ops::i64_store(vm, 0, l344, 0u32, l342)?;
    ops::i64_store(vm, 0, l344, 8u32, l343)?;
    vm.set_mapped_i32(g_map, 115usize, l344)?;
    l345 = 1114692i64;
    l346 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l347 = s_i32_0;
    ops::i64_store(vm, 0, l347, 0u32, l345)?;
    ops::i64_store(vm, 0, l347, 8u32, l346)?;
    vm.set_mapped_i32(g_map, 116usize, l347)?;
    l348 = 1114693i64;
    l349 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l350 = s_i32_0;
    ops::i64_store(vm, 0, l350, 0u32, l348)?;
    ops::i64_store(vm, 0, l350, 8u32, l349)?;
    vm.set_mapped_i32(g_map, 117usize, l350)?;
    l351 = 1114694i64;
    l352 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l353 = s_i32_0;
    ops::i64_store(vm, 0, l353, 0u32, l351)?;
    ops::i64_store(vm, 0, l353, 8u32, l352)?;
    vm.set_mapped_i32(g_map, 118usize, l353)?;
    l354 = 1114695i64;
    l355 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l356 = s_i32_0;
    ops::i64_store(vm, 0, l356, 0u32, l354)?;
    ops::i64_store(vm, 0, l356, 8u32, l355)?;
    vm.set_mapped_i32(g_map, 119usize, l356)?;
    l357 = 1114696i64;
    vm.deduct_1(host)?;
    l358 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l359 = s_i32_0;
    ops::i64_store(vm, 0, l359, 0u32, l357)?;
    ops::i64_store(vm, 0, l359, 8u32, l358)?;
    vm.set_mapped_i32(g_map, 120usize, l359)?;
    l360 = 1114697i64;
    l361 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l362 = s_i32_0;
    ops::i64_store(vm, 0, l362, 0u32, l360)?;
    ops::i64_store(vm, 0, l362, 8u32, l361)?;
    vm.set_mapped_i32(g_map, 121usize, l362)?;
    l363 = 1114698i64;
    l364 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l365 = s_i32_0;
    ops::i64_store(vm, 0, l365, 0u32, l363)?;
    ops::i64_store(vm, 0, l365, 8u32, l364)?;
    vm.set_mapped_i32(g_map, 122usize, l365)?;
    l366 = 1114699i64;
    l367 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l368 = s_i32_0;
    ops::i64_store(vm, 0, l368, 0u32, l366)?;
    ops::i64_store(vm, 0, l368, 8u32, l367)?;
    vm.set_mapped_i32(g_map, 123usize, l368)?;
    l369 = 1114700i64;
    l370 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l371 = s_i32_0;
    ops::i64_store(vm, 0, l371, 0u32, l369)?;
    ops::i64_store(vm, 0, l371, 8u32, l370)?;
    vm.set_mapped_i32(g_map, 124usize, l371)?;
    l372 = 1114701i64;
    l373 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l374 = s_i32_0;
    ops::i64_store(vm, 0, l374, 0u32, l372)?;
    ops::i64_store(vm, 0, l374, 8u32, l373)?;
    vm.set_mapped_i32(g_map, 125usize, l374)?;
    l375 = 1114702i64;
    l376 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l377 = s_i32_0;
    ops::i64_store(vm, 0, l377, 0u32, l375)?;
    ops::i64_store(vm, 0, l377, 8u32, l376)?;
    vm.set_mapped_i32(g_map, 126usize, l377)?;
    l378 = 1114703i64;
    l379 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l380 = s_i32_0;
    ops::i64_store(vm, 0, l380, 0u32, l378)?;
    ops::i64_store(vm, 0, l380, 8u32, l379)?;
    vm.set_mapped_i32(g_map, 127usize, l380)?;
    l381 = 1114704i64;
    l382 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l383 = s_i32_0;
    ops::i64_store(vm, 0, l383, 0u32, l381)?;
    ops::i64_store(vm, 0, l383, 8u32, l382)?;
    vm.set_mapped_i32(g_map, 128usize, l383)?;
    l384 = 1114705i64;
    l385 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l386 = s_i32_0;
    ops::i64_store(vm, 0, l386, 0u32, l384)?;
    ops::i64_store(vm, 0, l386, 8u32, l385)?;
    vm.set_mapped_i32(g_map, 129usize, l386)?;
    l387 = 1114706i64;
    l388 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l389 = s_i32_0;
    ops::i64_store(vm, 0, l389, 0u32, l387)?;
    ops::i64_store(vm, 0, l389, 8u32, l388)?;
    vm.set_mapped_i32(g_map, 130usize, l389)?;
    l390 = 1114707i64;
    l391 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l392 = s_i32_0;
    ops::i64_store(vm, 0, l392, 0u32, l390)?;
    ops::i64_store(vm, 0, l392, 8u32, l391)?;
    vm.set_mapped_i32(g_map, 131usize, l392)?;
    l393 = 1114708i64;
    l394 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l395 = s_i32_0;
    ops::i64_store(vm, 0, l395, 0u32, l393)?;
    ops::i64_store(vm, 0, l395, 8u32, l394)?;
    vm.set_mapped_i32(g_map, 132usize, l395)?;
    l396 = 1114709i64;
    l397 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l398 = s_i32_0;
    ops::i64_store(vm, 0, l398, 0u32, l396)?;
    ops::i64_store(vm, 0, l398, 8u32, l397)?;
    vm.set_mapped_i32(g_map, 133usize, l398)?;
    l399 = 1114710i64;
    l400 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l401 = s_i32_0;
    ops::i64_store(vm, 0, l401, 0u32, l399)?;
    ops::i64_store(vm, 0, l401, 8u32, l400)?;
    vm.set_mapped_i32(g_map, 134usize, l401)?;
    l402 = 1114711i64;
    l403 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l404 = s_i32_0;
    ops::i64_store(vm, 0, l404, 0u32, l402)?;
    ops::i64_store(vm, 0, l404, 8u32, l403)?;
    vm.set_mapped_i32(g_map, 135usize, l404)?;
    l405 = 1114712i64;
    l406 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l407 = s_i32_0;
    ops::i64_store(vm, 0, l407, 0u32, l405)?;
    ops::i64_store(vm, 0, l407, 8u32, l406)?;
    vm.set_mapped_i32(g_map, 136usize, l407)?;
    l408 = 1114713i64;
    vm.deduct_1(host)?;
    l409 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l410 = s_i32_0;
    ops::i64_store(vm, 0, l410, 0u32, l408)?;
    ops::i64_store(vm, 0, l410, 8u32, l409)?;
    vm.set_mapped_i32(g_map, 137usize, l410)?;
    l411 = 1114714i64;
    l412 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l413 = s_i32_0;
    ops::i64_store(vm, 0, l413, 0u32, l411)?;
    ops::i64_store(vm, 0, l413, 8u32, l412)?;
    vm.set_mapped_i32(g_map, 138usize, l413)?;
    l414 = 1114715i64;
    l415 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l416 = s_i32_0;
    ops::i64_store(vm, 0, l416, 0u32, l414)?;
    ops::i64_store(vm, 0, l416, 8u32, l415)?;
    vm.set_mapped_i32(g_map, 139usize, l416)?;
    l417 = 1114716i64;
    l418 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l419 = s_i32_0;
    ops::i64_store(vm, 0, l419, 0u32, l417)?;
    ops::i64_store(vm, 0, l419, 8u32, l418)?;
    vm.set_mapped_i32(g_map, 140usize, l419)?;
    l420 = 1114717i64;
    l421 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l422 = s_i32_0;
    ops::i64_store(vm, 0, l422, 0u32, l420)?;
    ops::i64_store(vm, 0, l422, 8u32, l421)?;
    vm.set_mapped_i32(g_map, 141usize, l422)?;
    l423 = 1114718i64;
    l424 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l425 = s_i32_0;
    ops::i64_store(vm, 0, l425, 0u32, l423)?;
    ops::i64_store(vm, 0, l425, 8u32, l424)?;
    vm.set_mapped_i32(g_map, 142usize, l425)?;
    l426 = 1114719i64;
    l427 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l428 = s_i32_0;
    ops::i64_store(vm, 0, l428, 0u32, l426)?;
    ops::i64_store(vm, 0, l428, 8u32, l427)?;
    vm.set_mapped_i32(g_map, 143usize, l428)?;
    l429 = 1114720i64;
    l430 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l431 = s_i32_0;
    ops::i64_store(vm, 0, l431, 0u32, l429)?;
    ops::i64_store(vm, 0, l431, 8u32, l430)?;
    vm.set_mapped_i32(g_map, 144usize, l431)?;
    l432 = 1114721i64;
    l433 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l434 = s_i32_0;
    ops::i64_store(vm, 0, l434, 0u32, l432)?;
    ops::i64_store(vm, 0, l434, 8u32, l433)?;
    vm.set_mapped_i32(g_map, 145usize, l434)?;
    l435 = 1114722i64;
    l436 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l437 = s_i32_0;
    ops::i64_store(vm, 0, l437, 0u32, l435)?;
    ops::i64_store(vm, 0, l437, 8u32, l436)?;
    vm.set_mapped_i32(g_map, 146usize, l437)?;
    l438 = 1114723i64;
    l439 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l440 = s_i32_0;
    ops::i64_store(vm, 0, l440, 0u32, l438)?;
    ops::i64_store(vm, 0, l440, 8u32, l439)?;
    vm.set_mapped_i32(g_map, 147usize, l440)?;
    l441 = 1114724i64;
    l442 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l443 = s_i32_0;
    ops::i64_store(vm, 0, l443, 0u32, l441)?;
    ops::i64_store(vm, 0, l443, 8u32, l442)?;
    vm.set_mapped_i32(g_map, 148usize, l443)?;
    l444 = 1114725i64;
    l445 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l446 = s_i32_0;
    ops::i64_store(vm, 0, l446, 0u32, l444)?;
    ops::i64_store(vm, 0, l446, 8u32, l445)?;
    vm.set_mapped_i32(g_map, 149usize, l446)?;
    l447 = 1114726i64;
    l448 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l449 = s_i32_0;
    ops::i64_store(vm, 0, l449, 0u32, l447)?;
    ops::i64_store(vm, 0, l449, 8u32, l448)?;
    vm.set_mapped_i32(g_map, 150usize, l449)?;
    l450 = 1114727i64;
    l451 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l452 = s_i32_0;
    ops::i64_store(vm, 0, l452, 0u32, l450)?;
    ops::i64_store(vm, 0, l452, 8u32, l451)?;
    vm.set_mapped_i32(g_map, 151usize, l452)?;
    l453 = 1114728i64;
    l454 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l455 = s_i32_0;
    ops::i64_store(vm, 0, l455, 0u32, l453)?;
    ops::i64_store(vm, 0, l455, 8u32, l454)?;
    vm.set_mapped_i32(g_map, 152usize, l455)?;
    l456 = 1114729i64;
    l457 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l458 = s_i32_0;
    ops::i64_store(vm, 0, l458, 0u32, l456)?;
    ops::i64_store(vm, 0, l458, 8u32, l457)?;
    vm.set_mapped_i32(g_map, 153usize, l458)?;
    l459 = 1114730i64;
    l460 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l461 = s_i32_0;
    ops::i64_store(vm, 0, l461, 0u32, l459)?;
    ops::i64_store(vm, 0, l461, 8u32, l460)?;
    vm.set_mapped_i32(g_map, 154usize, l461)?;
    l462 = 1114731i64;
    l463 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l464 = s_i32_0;
    ops::i64_store(vm, 0, l464, 0u32, l462)?;
    ops::i64_store(vm, 0, l464, 8u32, l463)?;
    vm.set_mapped_i32(g_map, 155usize, l464)?;
    l465 = 1114732i64;
    l466 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l467 = s_i32_0;
    ops::i64_store(vm, 0, l467, 0u32, l465)?;
    ops::i64_store(vm, 0, l467, 8u32, l466)?;
    vm.set_mapped_i32(g_map, 156usize, l467)?;
    l468 = 1114733i64;
    l469 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l470 = s_i32_0;
    ops::i64_store(vm, 0, l470, 0u32, l468)?;
    ops::i64_store(vm, 0, l470, 8u32, l469)?;
    vm.set_mapped_i32(g_map, 157usize, l470)?;
    l471 = 1114734i64;
    l472 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l473 = s_i32_0;
    ops::i64_store(vm, 0, l473, 0u32, l471)?;
    ops::i64_store(vm, 0, l473, 8u32, l472)?;
    vm.set_mapped_i32(g_map, 158usize, l473)?;
    l474 = 1114735i64;
    l475 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l476 = s_i32_0;
    ops::i64_store(vm, 0, l476, 0u32, l474)?;
    ops::i64_store(vm, 0, l476, 8u32, l475)?;
    vm.set_mapped_i32(g_map, 159usize, l476)?;
    l477 = 1114736i64;
    l478 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l479 = s_i32_0;
    ops::i64_store(vm, 0, l479, 0u32, l477)?;
    ops::i64_store(vm, 0, l479, 8u32, l478)?;
    vm.set_mapped_i32(g_map, 160usize, l479)?;
    l480 = 1114737i64;
    l481 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l482 = s_i32_0;
    ops::i64_store(vm, 0, l482, 0u32, l480)?;
    ops::i64_store(vm, 0, l482, 8u32, l481)?;
    vm.set_mapped_i32(g_map, 161usize, l482)?;
    l483 = 1114738i64;
    l484 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l485 = s_i32_0;
    ops::i64_store(vm, 0, l485, 0u32, l483)?;
    ops::i64_store(vm, 0, l485, 8u32, l484)?;
    vm.set_mapped_i32(g_map, 162usize, l485)?;
    l486 = 1114739i64;
    l487 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l488 = s_i32_0;
    ops::i64_store(vm, 0, l488, 0u32, l486)?;
    ops::i64_store(vm, 0, l488, 8u32, l487)?;
    vm.set_mapped_i32(g_map, 163usize, l488)?;
    l489 = 1114740i64;
    l490 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l491 = s_i32_0;
    ops::i64_store(vm, 0, l491, 0u32, l489)?;
    ops::i64_store(vm, 0, l491, 8u32, l490)?;
    vm.set_mapped_i32(g_map, 164usize, l491)?;
    l492 = 1114741i64;
    l493 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l494 = s_i32_0;
    ops::i64_store(vm, 0, l494, 0u32, l492)?;
    ops::i64_store(vm, 0, l494, 8u32, l493)?;
    vm.set_mapped_i32(g_map, 165usize, l494)?;
    l495 = 1114742i64;
    l496 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l497 = s_i32_0;
    ops::i64_store(vm, 0, l497, 0u32, l495)?;
    ops::i64_store(vm, 0, l497, 8u32, l496)?;
    vm.set_mapped_i32(g_map, 166usize, l497)?;
    l498 = 1114743i64;
    l499 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l500 = s_i32_0;
    ops::i64_store(vm, 0, l500, 0u32, l498)?;
    ops::i64_store(vm, 0, l500, 8u32, l499)?;
    vm.set_mapped_i32(g_map, 167usize, l500)?;
    l501 = 1114744i64;
    l502 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l503 = s_i32_0;
    ops::i64_store(vm, 0, l503, 0u32, l501)?;
    ops::i64_store(vm, 0, l503, 8u32, l502)?;
    vm.set_mapped_i32(g_map, 168usize, l503)?;
    l504 = 1114745i64;
    l505 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l506 = s_i32_0;
    ops::i64_store(vm, 0, l506, 0u32, l504)?;
    ops::i64_store(vm, 0, l506, 8u32, l505)?;
    vm.set_mapped_i32(g_map, 169usize, l506)?;
    l507 = 1114746i64;
    l508 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l509 = s_i32_0;
    ops::i64_store(vm, 0, l509, 0u32, l507)?;
    ops::i64_store(vm, 0, l509, 8u32, l508)?;
    vm.set_mapped_i32(g_map, 170usize, l509)?;
    l510 = 1114747i64;
    l511 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l512 = s_i32_0;
    ops::i64_store(vm, 0, l512, 0u32, l510)?;
    ops::i64_store(vm, 0, l512, 8u32, l511)?;
    vm.set_mapped_i32(g_map, 171usize, l512)?;
    l513 = 1114748i64;
    l514 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l515 = s_i32_0;
    ops::i64_store(vm, 0, l515, 0u32, l513)?;
    ops::i64_store(vm, 0, l515, 8u32, l514)?;
    vm.set_mapped_i32(g_map, 172usize, l515)?;
    l516 = 1114749i64;
    l517 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l518 = s_i32_0;
    ops::i64_store(vm, 0, l518, 0u32, l516)?;
    ops::i64_store(vm, 0, l518, 8u32, l517)?;
    vm.set_mapped_i32(g_map, 173usize, l518)?;
    l519 = 1114750i64;
    l520 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l521 = s_i32_0;
    ops::i64_store(vm, 0, l521, 0u32, l519)?;
    ops::i64_store(vm, 0, l521, 8u32, l520)?;
    vm.set_mapped_i32(g_map, 174usize, l521)?;
    l522 = 1114751i64;
    l523 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l524 = s_i32_0;
    ops::i64_store(vm, 0, l524, 0u32, l522)?;
    ops::i64_store(vm, 0, l524, 8u32, l523)?;
    vm.set_mapped_i32(g_map, 175usize, l524)?;
    l525 = 1114752i64;
    l526 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l527 = s_i32_0;
    ops::i64_store(vm, 0, l527, 0u32, l525)?;
    ops::i64_store(vm, 0, l527, 8u32, l526)?;
    vm.set_mapped_i32(g_map, 176usize, l527)?;
    l528 = 1114753i64;
    l529 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l530 = s_i32_0;
    ops::i64_store(vm, 0, l530, 0u32, l528)?;
    ops::i64_store(vm, 0, l530, 8u32, l529)?;
    vm.set_mapped_i32(g_map, 177usize, l530)?;
    l531 = 1114754i64;
    l532 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l533 = s_i32_0;
    ops::i64_store(vm, 0, l533, 0u32, l531)?;
    ops::i64_store(vm, 0, l533, 8u32, l532)?;
    vm.set_mapped_i32(g_map, 178usize, l533)?;
    l534 = 1114755i64;
    l535 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l536 = s_i32_0;
    ops::i64_store(vm, 0, l536, 0u32, l534)?;
    ops::i64_store(vm, 0, l536, 8u32, l535)?;
    vm.set_mapped_i32(g_map, 179usize, l536)?;
    l537 = 1114756i64;
    l538 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l539 = s_i32_0;
    ops::i64_store(vm, 0, l539, 0u32, l537)?;
    ops::i64_store(vm, 0, l539, 8u32, l538)?;
    vm.set_mapped_i32(g_map, 180usize, l539)?;
    l540 = 1114757i64;
    l541 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l542 = s_i32_0;
    ops::i64_store(vm, 0, l542, 0u32, l540)?;
    ops::i64_store(vm, 0, l542, 8u32, l541)?;
    vm.set_mapped_i32(g_map, 181usize, l542)?;
    l543 = 1114758i64;
    l544 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l545 = s_i32_0;
    ops::i64_store(vm, 0, l545, 0u32, l543)?;
    ops::i64_store(vm, 0, l545, 8u32, l544)?;
    vm.set_mapped_i32(g_map, 182usize, l545)?;
    l546 = 1114759i64;
    l547 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l548 = s_i32_0;
    ops::i64_store(vm, 0, l548, 0u32, l546)?;
    ops::i64_store(vm, 0, l548, 8u32, l547)?;
    vm.set_mapped_i32(g_map, 183usize, l548)?;
    l549 = 1115015i64;
    l550 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l551 = s_i32_0;
    ops::i64_store(vm, 0, l551, 0u32, l549)?;
    ops::i64_store(vm, 0, l551, 8u32, l550)?;
    vm.set_mapped_i32(g_map, 184usize, l551)?;
    l552 = 1115271i64;
    l553 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l554 = s_i32_0;
    ops::i64_store(vm, 0, l554, 0u32, l552)?;
    ops::i64_store(vm, 0, l554, 8u32, l553)?;
    vm.set_mapped_i32(g_map, 185usize, l554)?;
    l555 = 1115527i64;
    l556 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l557 = s_i32_0;
    ops::i64_store(vm, 0, l557, 0u32, l555)?;
    ops::i64_store(vm, 0, l557, 8u32, l556)?;
    vm.set_mapped_i32(g_map, 186usize, l557)?;
    l558 = 1115783i64;
    l559 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l560 = s_i32_0;
    ops::i64_store(vm, 0, l560, 0u32, l558)?;
    ops::i64_store(vm, 0, l560, 8u32, l559)?;
    vm.set_mapped_i32(g_map, 187usize, l560)?;
    l561 = 1116039i64;
    l562 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l563 = s_i32_0;
    ops::i64_store(vm, 0, l563, 0u32, l561)?;
    ops::i64_store(vm, 0, l563, 8u32, l562)?;
    vm.set_mapped_i32(g_map, 188usize, l563)?;
    l564 = 1116040i64;
    l565 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l566 = s_i32_0;
    ops::i64_store(vm, 0, l566, 0u32, l564)?;
    ops::i64_store(vm, 0, l566, 8u32, l565)?;
    vm.set_mapped_i32(g_map, 189usize, l566)?;
    l567 = 1116048i64;
    l568 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l569 = s_i32_0;
    ops::i64_store(vm, 0, l569, 0u32, l567)?;
    ops::i64_store(vm, 0, l569, 8u32, l568)?;
    vm.set_mapped_i32(g_map, 190usize, l569)?;
    l570 = 1116049i64;
    l571 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l572 = s_i32_0;
    ops::i64_store(vm, 0, l572, 0u32, l570)?;
    ops::i64_store(vm, 0, l572, 8u32, l571)?;
    vm.set_mapped_i32(g_map, 191usize, l572)?;
    l573 = 1116050i64;
    l574 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l575 = s_i32_0;
    ops::i64_store(vm, 0, l575, 0u32, l573)?;
    ops::i64_store(vm, 0, l575, 8u32, l574)?;
    vm.set_mapped_i32(g_map, 192usize, l575)?;
    l576 = 1116051i64;
    l577 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l578 = s_i32_0;
    ops::i64_store(vm, 0, l578, 0u32, l576)?;
    ops::i64_store(vm, 0, l578, 8u32, l577)?;
    vm.set_mapped_i32(g_map, 193usize, l578)?;
    l579 = 1116052i64;
    l580 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l581 = s_i32_0;
    ops::i64_store(vm, 0, l581, 0u32, l579)?;
    ops::i64_store(vm, 0, l581, 8u32, l580)?;
    vm.set_mapped_i32(g_map, 194usize, l581)?;
    l582 = 1116053i64;
    l583 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l584 = s_i32_0;
    ops::i64_store(vm, 0, l584, 0u32, l582)?;
    ops::i64_store(vm, 0, l584, 8u32, l583)?;
    vm.set_mapped_i32(g_map, 195usize, l584)?;
    l585 = 1116054i64;
    l586 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l587 = s_i32_0;
    ops::i64_store(vm, 0, l587, 0u32, l585)?;
    ops::i64_store(vm, 0, l587, 8u32, l586)?;
    vm.set_mapped_i32(g_map, 196usize, l587)?;
    l588 = 1116304i64;
    l589 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l590 = s_i32_0;
    ops::i64_store(vm, 0, l590, 0u32, l588)?;
    ops::i64_store(vm, 0, l590, 8u32, l589)?;
    vm.set_mapped_i32(g_map, 197usize, l590)?;
    l591 = 1116305i64;
    l592 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l593 = s_i32_0;
    ops::i64_store(vm, 0, l593, 0u32, l591)?;
    ops::i64_store(vm, 0, l593, 8u32, l592)?;
    vm.set_mapped_i32(g_map, 198usize, l593)?;
    l594 = 1116306i64;
    l595 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l596 = s_i32_0;
    ops::i64_store(vm, 0, l596, 0u32, l594)?;
    ops::i64_store(vm, 0, l596, 8u32, l595)?;
    vm.set_mapped_i32(g_map, 199usize, l596)?;
    l597 = 1116307i64;
    l598 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l599 = s_i32_0;
    ops::i64_store(vm, 0, l599, 0u32, l597)?;
    ops::i64_store(vm, 0, l599, 8u32, l598)?;
    vm.set_mapped_i32(g_map, 200usize, l599)?;
    l600 = 1116308i64;
    l601 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l602 = s_i32_0;
    ops::i64_store(vm, 0, l602, 0u32, l600)?;
    ops::i64_store(vm, 0, l602, 8u32, l601)?;
    vm.set_mapped_i32(g_map, 201usize, l602)?;
    l603 = 1116309i64;
    l604 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l605 = s_i32_0;
    ops::i64_store(vm, 0, l605, 0u32, l603)?;
    ops::i64_store(vm, 0, l605, 8u32, l604)?;
    vm.set_mapped_i32(g_map, 202usize, l605)?;
    l606 = 1116310i64;
    l607 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l608 = s_i32_0;
    ops::i64_store(vm, 0, l608, 0u32, l606)?;
    ops::i64_store(vm, 0, l608, 8u32, l607)?;
    vm.set_mapped_i32(g_map, 203usize, l608)?;
    l609 = 1116311i64;
    l610 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l611 = s_i32_0;
    ops::i64_store(vm, 0, l611, 0u32, l609)?;
    ops::i64_store(vm, 0, l611, 8u32, l610)?;
    vm.set_mapped_i32(g_map, 204usize, l611)?;
    l612 = 1116312i64;
    l613 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l614 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l614, 0u32, l612)?;
    ops::i64_store(vm, 0, l614, 8u32, l613)?;
    vm.set_mapped_i32(g_map, 205usize, l614)?;
    l615 = 1116313i64;
    l616 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l617 = s_i32_0;
    ops::i64_store(vm, 0, l617, 0u32, l615)?;
    ops::i64_store(vm, 0, l617, 8u32, l616)?;
    vm.set_mapped_i32(g_map, 206usize, l617)?;
    l618 = 1116314i64;
    l619 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l620 = s_i32_0;
    ops::i64_store(vm, 0, l620, 0u32, l618)?;
    ops::i64_store(vm, 0, l620, 8u32, l619)?;
    vm.set_mapped_i32(g_map, 207usize, l620)?;
    l621 = 1116315i64;
    l622 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l623 = s_i32_0;
    ops::i64_store(vm, 0, l623, 0u32, l621)?;
    ops::i64_store(vm, 0, l623, 8u32, l622)?;
    vm.set_mapped_i32(g_map, 208usize, l623)?;
    l624 = 1116316i64;
    l625 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l626 = s_i32_0;
    ops::i64_store(vm, 0, l626, 0u32, l624)?;
    ops::i64_store(vm, 0, l626, 8u32, l625)?;
    vm.set_mapped_i32(g_map, 209usize, l626)?;
    l627 = 1116317i64;
    l628 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l629 = s_i32_0;
    ops::i64_store(vm, 0, l629, 0u32, l627)?;
    ops::i64_store(vm, 0, l629, 8u32, l628)?;
    vm.set_mapped_i32(g_map, 210usize, l629)?;
    l630 = 1116318i64;
    l631 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l632 = s_i32_0;
    ops::i64_store(vm, 0, l632, 0u32, l630)?;
    ops::i64_store(vm, 0, l632, 8u32, l631)?;
    vm.set_mapped_i32(g_map, 211usize, l632)?;
    l633 = 1116319i64;
    l634 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l635 = s_i32_0;
    ops::i64_store(vm, 0, l635, 0u32, l633)?;
    ops::i64_store(vm, 0, l635, 8u32, l634)?;
    vm.set_mapped_i32(g_map, 212usize, l635)?;
    l636 = 1116320i64;
    l637 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l638 = s_i32_0;
    ops::i64_store(vm, 0, l638, 0u32, l636)?;
    ops::i64_store(vm, 0, l638, 8u32, l637)?;
    vm.set_mapped_i32(g_map, 213usize, l638)?;
    l639 = 1116321i64;
    l640 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l641 = s_i32_0;
    ops::i64_store(vm, 0, l641, 0u32, l639)?;
    ops::i64_store(vm, 0, l641, 8u32, l640)?;
    vm.set_mapped_i32(g_map, 214usize, l641)?;
    l642 = 1116322i64;
    l643 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l644 = s_i32_0;
    ops::i64_store(vm, 0, l644, 0u32, l642)?;
    ops::i64_store(vm, 0, l644, 8u32, l643)?;
    vm.set_mapped_i32(g_map, 215usize, l644)?;
    l645 = 1116323i64;
    l646 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l647 = s_i32_0;
    ops::i64_store(vm, 0, l647, 0u32, l645)?;
    ops::i64_store(vm, 0, l647, 8u32, l646)?;
    vm.set_mapped_i32(g_map, 216usize, l647)?;
    l648 = 1116324i64;
    l649 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l650 = s_i32_0;
    ops::i64_store(vm, 0, l650, 0u32, l648)?;
    ops::i64_store(vm, 0, l650, 8u32, l649)?;
    vm.set_mapped_i32(g_map, 217usize, l650)?;
    l651 = 1116325i64;
    l652 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l653 = s_i32_0;
    ops::i64_store(vm, 0, l653, 0u32, l651)?;
    ops::i64_store(vm, 0, l653, 8u32, l652)?;
    vm.set_mapped_i32(g_map, 218usize, l653)?;
    l654 = 1116326i64;
    l655 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l656 = s_i32_0;
    ops::i64_store(vm, 0, l656, 0u32, l654)?;
    ops::i64_store(vm, 0, l656, 8u32, l655)?;
    vm.set_mapped_i32(g_map, 219usize, l656)?;
    l657 = 1116327i64;
    l658 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l659 = s_i32_0;
    ops::i64_store(vm, 0, l659, 0u32, l657)?;
    ops::i64_store(vm, 0, l659, 8u32, l658)?;
    vm.set_mapped_i32(g_map, 220usize, l659)?;
    l660 = 1116328i64;
    l661 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l662 = s_i32_0;
    ops::i64_store(vm, 0, l662, 0u32, l660)?;
    ops::i64_store(vm, 0, l662, 8u32, l661)?;
    vm.set_mapped_i32(g_map, 221usize, l662)?;
    l663 = 1116329i64;
    l664 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l665 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l665, 0u32, l663)?;
    ops::i64_store(vm, 0, l665, 8u32, l664)?;
    vm.set_mapped_i32(g_map, 222usize, l665)?;
    l666 = 1116330i64;
    l667 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l668 = s_i32_0;
    ops::i64_store(vm, 0, l668, 0u32, l666)?;
    ops::i64_store(vm, 0, l668, 8u32, l667)?;
    vm.set_mapped_i32(g_map, 223usize, l668)?;
    l669 = 1116331i64;
    l670 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l671 = s_i32_0;
    ops::i64_store(vm, 0, l671, 0u32, l669)?;
    ops::i64_store(vm, 0, l671, 8u32, l670)?;
    vm.set_mapped_i32(g_map, 224usize, l671)?;
    l672 = 1116332i64;
    l673 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l674 = s_i32_0;
    ops::i64_store(vm, 0, l674, 0u32, l672)?;
    ops::i64_store(vm, 0, l674, 8u32, l673)?;
    vm.set_mapped_i32(g_map, 225usize, l674)?;
    l675 = 1116333i64;
    l676 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l677 = s_i32_0;
    ops::i64_store(vm, 0, l677, 0u32, l675)?;
    ops::i64_store(vm, 0, l677, 8u32, l676)?;
    vm.set_mapped_i32(g_map, 226usize, l677)?;
    l678 = 1116334i64;
    l679 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l680 = s_i32_0;
    ops::i64_store(vm, 0, l680, 0u32, l678)?;
    ops::i64_store(vm, 0, l680, 8u32, l679)?;
    vm.set_mapped_i32(g_map, 227usize, l680)?;
    l681 = 1116335i64;
    l682 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l683 = s_i32_0;
    ops::i64_store(vm, 0, l683, 0u32, l681)?;
    ops::i64_store(vm, 0, l683, 8u32, l682)?;
    vm.set_mapped_i32(g_map, 228usize, l683)?;
    l684 = 1116336i64;
    l685 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l686 = s_i32_0;
    ops::i64_store(vm, 0, l686, 0u32, l684)?;
    ops::i64_store(vm, 0, l686, 8u32, l685)?;
    vm.set_mapped_i32(g_map, 229usize, l686)?;
    l687 = 1116337i64;
    l688 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l689 = s_i32_0;
    ops::i64_store(vm, 0, l689, 0u32, l687)?;
    ops::i64_store(vm, 0, l689, 8u32, l688)?;
    vm.set_mapped_i32(g_map, 230usize, l689)?;
    l690 = 1116338i64;
    l691 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l692 = s_i32_0;
    ops::i64_store(vm, 0, l692, 0u32, l690)?;
    ops::i64_store(vm, 0, l692, 8u32, l691)?;
    vm.set_mapped_i32(g_map, 231usize, l692)?;
    l693 = 1116339i64;
    l694 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l695 = s_i32_0;
    ops::i64_store(vm, 0, l695, 0u32, l693)?;
    ops::i64_store(vm, 0, l695, 8u32, l694)?;
    vm.set_mapped_i32(g_map, 232usize, l695)?;
    l696 = 1116340i64;
    l697 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l698 = s_i32_0;
    ops::i64_store(vm, 0, l698, 0u32, l696)?;
    ops::i64_store(vm, 0, l698, 8u32, l697)?;
    vm.set_mapped_i32(g_map, 233usize, l698)?;
    l699 = 1116341i64;
    l700 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l701 = s_i32_0;
    ops::i64_store(vm, 0, l701, 0u32, l699)?;
    ops::i64_store(vm, 0, l701, 8u32, l700)?;
    vm.set_mapped_i32(g_map, 234usize, l701)?;
    l702 = 1116342i64;
    l703 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l704 = s_i32_0;
    ops::i64_store(vm, 0, l704, 0u32, l702)?;
    ops::i64_store(vm, 0, l704, 8u32, l703)?;
    vm.set_mapped_i32(g_map, 235usize, l704)?;
    l705 = 1116343i64;
    l706 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l707 = s_i32_0;
    ops::i64_store(vm, 0, l707, 0u32, l705)?;
    ops::i64_store(vm, 0, l707, 8u32, l706)?;
    vm.set_mapped_i32(g_map, 236usize, l707)?;
    l708 = 1116344i64;
    l709 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l710 = s_i32_0;
    ops::i64_store(vm, 0, l710, 0u32, l708)?;
    ops::i64_store(vm, 0, l710, 8u32, l709)?;
    vm.set_mapped_i32(g_map, 237usize, l710)?;
    l711 = 1116345i64;
    l712 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l713 = s_i32_0;
    ops::i64_store(vm, 0, l713, 0u32, l711)?;
    ops::i64_store(vm, 0, l713, 8u32, l712)?;
    vm.set_mapped_i32(g_map, 238usize, l713)?;
    l714 = 1116346i64;
    l715 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l716 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l716, 0u32, l714)?;
    ops::i64_store(vm, 0, l716, 8u32, l715)?;
    vm.set_mapped_i32(g_map, 239usize, l716)?;
    l717 = 1116347i64;
    l718 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l719 = s_i32_0;
    ops::i64_store(vm, 0, l719, 0u32, l717)?;
    ops::i64_store(vm, 0, l719, 8u32, l718)?;
    vm.set_mapped_i32(g_map, 240usize, l719)?;
    l720 = 1116348i64;
    l721 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l722 = s_i32_0;
    ops::i64_store(vm, 0, l722, 0u32, l720)?;
    ops::i64_store(vm, 0, l722, 8u32, l721)?;
    vm.set_mapped_i32(g_map, 241usize, l722)?;
    l723 = 1116349i64;
    l724 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l725 = s_i32_0;
    ops::i64_store(vm, 0, l725, 0u32, l723)?;
    ops::i64_store(vm, 0, l725, 8u32, l724)?;
    vm.set_mapped_i32(g_map, 242usize, l725)?;
    l726 = 1116350i64;
    l727 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l728 = s_i32_0;
    ops::i64_store(vm, 0, l728, 0u32, l726)?;
    ops::i64_store(vm, 0, l728, 8u32, l727)?;
    vm.set_mapped_i32(g_map, 243usize, l728)?;
    l729 = 1116351i64;
    l730 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l731 = s_i32_0;
    ops::i64_store(vm, 0, l731, 0u32, l729)?;
    ops::i64_store(vm, 0, l731, 8u32, l730)?;
    vm.set_mapped_i32(g_map, 244usize, l731)?;
    l732 = 1116352i64;
    l733 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l734 = s_i32_0;
    ops::i64_store(vm, 0, l734, 0u32, l732)?;
    ops::i64_store(vm, 0, l734, 8u32, l733)?;
    vm.set_mapped_i32(g_map, 245usize, l734)?;
    l735 = 1116353i64;
    l736 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l737 = s_i32_0;
    ops::i64_store(vm, 0, l737, 0u32, l735)?;
    ops::i64_store(vm, 0, l737, 8u32, l736)?;
    vm.set_mapped_i32(g_map, 246usize, l737)?;
    l738 = 1116354i64;
    l739 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l740 = s_i32_0;
    ops::i64_store(vm, 0, l740, 0u32, l738)?;
    ops::i64_store(vm, 0, l740, 8u32, l739)?;
    vm.set_mapped_i32(g_map, 247usize, l740)?;
    l741 = 1116560i64;
    l742 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l743 = s_i32_0;
    ops::i64_store(vm, 0, l743, 0u32, l741)?;
    ops::i64_store(vm, 0, l743, 8u32, l742)?;
    vm.set_mapped_i32(g_map, 248usize, l743)?;
    l744 = 1116561i64;
    l745 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l746 = s_i32_0;
    ops::i64_store(vm, 0, l746, 0u32, l744)?;
    ops::i64_store(vm, 0, l746, 8u32, l745)?;
    vm.set_mapped_i32(g_map, 249usize, l746)?;
    l747 = 1116562i64;
    l748 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l749 = s_i32_0;
    ops::i64_store(vm, 0, l749, 0u32, l747)?;
    ops::i64_store(vm, 0, l749, 8u32, l748)?;
    vm.set_mapped_i32(g_map, 250usize, l749)?;
    l750 = 1116563i64;
    l751 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l752 = s_i32_0;
    ops::i64_store(vm, 0, l752, 0u32, l750)?;
    ops::i64_store(vm, 0, l752, 8u32, l751)?;
    vm.set_mapped_i32(g_map, 251usize, l752)?;
    l753 = 1116564i64;
    l754 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l755 = s_i32_0;
    ops::i64_store(vm, 0, l755, 0u32, l753)?;
    ops::i64_store(vm, 0, l755, 8u32, l754)?;
    vm.set_mapped_i32(g_map, 252usize, l755)?;
    l756 = 1116565i64;
    l757 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l758 = s_i32_0;
    ops::i64_store(vm, 0, l758, 0u32, l756)?;
    ops::i64_store(vm, 0, l758, 8u32, l757)?;
    vm.set_mapped_i32(g_map, 253usize, l758)?;
    l759 = 1116566i64;
    l760 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l761 = s_i32_0;
    ops::i64_store(vm, 0, l761, 0u32, l759)?;
    ops::i64_store(vm, 0, l761, 8u32, l760)?;
    vm.set_mapped_i32(g_map, 254usize, l761)?;
    l762 = 1116567i64;
    l763 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l764 = s_i32_0;
    ops::i64_store(vm, 0, l764, 0u32, l762)?;
    ops::i64_store(vm, 0, l764, 8u32, l763)?;
    vm.set_mapped_i32(g_map, 255usize, l764)?;
    l765 = 1116568i64;
    l766 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l767 = s_i32_0;
    ops::i64_store(vm, 0, l767, 0u32, l765)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l767, 8u32, l766)?;
    vm.set_mapped_i32(g_map, 256usize, l767)?;
    l768 = 1116569i64;
    l769 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l770 = s_i32_0;
    ops::i64_store(vm, 0, l770, 0u32, l768)?;
    ops::i64_store(vm, 0, l770, 8u32, l769)?;
    vm.set_mapped_i32(g_map, 257usize, l770)?;
    l771 = 1116570i64;
    l772 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l773 = s_i32_0;
    ops::i64_store(vm, 0, l773, 0u32, l771)?;
    ops::i64_store(vm, 0, l773, 8u32, l772)?;
    vm.set_mapped_i32(g_map, 258usize, l773)?;
    l774 = 1116571i64;
    l775 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l776 = s_i32_0;
    ops::i64_store(vm, 0, l776, 0u32, l774)?;
    ops::i64_store(vm, 0, l776, 8u32, l775)?;
    vm.set_mapped_i32(g_map, 259usize, l776)?;
    l777 = 1116624i64;
    l778 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l779 = s_i32_0;
    ops::i64_store(vm, 0, l779, 0u32, l777)?;
    ops::i64_store(vm, 0, l779, 8u32, l778)?;
    vm.set_mapped_i32(g_map, 260usize, l779)?;
    l780 = 1116625i64;
    l781 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l782 = s_i32_0;
    ops::i64_store(vm, 0, l782, 0u32, l780)?;
    ops::i64_store(vm, 0, l782, 8u32, l781)?;
    vm.set_mapped_i32(g_map, 261usize, l782)?;
    l783 = 1116626i64;
    l784 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l785 = s_i32_0;
    ops::i64_store(vm, 0, l785, 0u32, l783)?;
    ops::i64_store(vm, 0, l785, 8u32, l784)?;
    vm.set_mapped_i32(g_map, 262usize, l785)?;
    l786 = 1116627i64;
    l787 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l788 = s_i32_0;
    ops::i64_store(vm, 0, l788, 0u32, l786)?;
    ops::i64_store(vm, 0, l788, 8u32, l787)?;
    vm.set_mapped_i32(g_map, 263usize, l788)?;
    l789 = 1116628i64;
    l790 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l791 = s_i32_0;
    ops::i64_store(vm, 0, l791, 0u32, l789)?;
    ops::i64_store(vm, 0, l791, 8u32, l790)?;
    vm.set_mapped_i32(g_map, 264usize, l791)?;
    l792 = 1116629i64;
    l793 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l794 = s_i32_0;
    ops::i64_store(vm, 0, l794, 0u32, l792)?;
    ops::i64_store(vm, 0, l794, 8u32, l793)?;
    vm.set_mapped_i32(g_map, 265usize, l794)?;
    l795 = 1116630i64;
    l796 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l797 = s_i32_0;
    ops::i64_store(vm, 0, l797, 0u32, l795)?;
    ops::i64_store(vm, 0, l797, 8u32, l796)?;
    vm.set_mapped_i32(g_map, 266usize, l797)?;
    l798 = 1116631i64;
    l799 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l800 = s_i32_0;
    ops::i64_store(vm, 0, l800, 0u32, l798)?;
    ops::i64_store(vm, 0, l800, 8u32, l799)?;
    vm.set_mapped_i32(g_map, 267usize, l800)?;
    l801 = 1116632i64;
    l802 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l803 = s_i32_0;
    ops::i64_store(vm, 0, l803, 0u32, l801)?;
    ops::i64_store(vm, 0, l803, 8u32, l802)?;
    vm.set_mapped_i32(g_map, 268usize, l803)?;
    l804 = 1116633i64;
    l805 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l806 = s_i32_0;
    ops::i64_store(vm, 0, l806, 0u32, l804)?;
    ops::i64_store(vm, 0, l806, 8u32, l805)?;
    vm.set_mapped_i32(g_map, 269usize, l806)?;
    l807 = 1116634i64;
    l808 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l809 = s_i32_0;
    ops::i64_store(vm, 0, l809, 0u32, l807)?;
    ops::i64_store(vm, 0, l809, 8u32, l808)?;
    vm.set_mapped_i32(g_map, 270usize, l809)?;
    l810 = 1116635i64;
    l811 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l812 = s_i32_0;
    ops::i64_store(vm, 0, l812, 0u32, l810)?;
    ops::i64_store(vm, 0, l812, 8u32, l811)?;
    vm.set_mapped_i32(g_map, 271usize, l812)?;
    l813 = 1116636i64;
    l814 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l815 = s_i32_0;
    ops::i64_store(vm, 0, l815, 0u32, l813)?;
    ops::i64_store(vm, 0, l815, 8u32, l814)?;
    vm.set_mapped_i32(g_map, 272usize, l815)?;
    l816 = 1116637i64;
    l817 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l818 = s_i32_0;
    ops::i64_store(vm, 0, l818, 0u32, l816)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l818, 8u32, l817)?;
    vm.set_mapped_i32(g_map, 273usize, l818)?;
    l819 = 1116638i64;
    l820 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l821 = s_i32_0;
    ops::i64_store(vm, 0, l821, 0u32, l819)?;
    ops::i64_store(vm, 0, l821, 8u32, l820)?;
    vm.set_mapped_i32(g_map, 274usize, l821)?;
    l822 = 1116639i64;
    l823 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l824 = s_i32_0;
    ops::i64_store(vm, 0, l824, 0u32, l822)?;
    ops::i64_store(vm, 0, l824, 8u32, l823)?;
    vm.set_mapped_i32(g_map, 275usize, l824)?;
    l825 = 1116640i64;
    l826 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l827 = s_i32_0;
    ops::i64_store(vm, 0, l827, 0u32, l825)?;
    ops::i64_store(vm, 0, l827, 8u32, l826)?;
    vm.set_mapped_i32(g_map, 276usize, l827)?;
    l828 = 1116641i64;
    l829 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l830 = s_i32_0;
    ops::i64_store(vm, 0, l830, 0u32, l828)?;
    ops::i64_store(vm, 0, l830, 8u32, l829)?;
    vm.set_mapped_i32(g_map, 277usize, l830)?;
    l831 = 1116642i64;
    l832 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l833 = s_i32_0;
    ops::i64_store(vm, 0, l833, 0u32, l831)?;
    ops::i64_store(vm, 0, l833, 8u32, l832)?;
    vm.set_mapped_i32(g_map, 278usize, l833)?;
    l834 = 1116643i64;
    l835 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l836 = s_i32_0;
    ops::i64_store(vm, 0, l836, 0u32, l834)?;
    ops::i64_store(vm, 0, l836, 8u32, l835)?;
    vm.set_mapped_i32(g_map, 279usize, l836)?;
    l837 = 1116644i64;
    l838 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l839 = s_i32_0;
    ops::i64_store(vm, 0, l839, 0u32, l837)?;
    ops::i64_store(vm, 0, l839, 8u32, l838)?;
    vm.set_mapped_i32(g_map, 280usize, l839)?;
    l840 = 1116645i64;
    l841 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l842 = s_i32_0;
    ops::i64_store(vm, 0, l842, 0u32, l840)?;
    ops::i64_store(vm, 0, l842, 8u32, l841)?;
    vm.set_mapped_i32(g_map, 281usize, l842)?;
    l843 = 1116646i64;
    l844 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l845 = s_i32_0;
    ops::i64_store(vm, 0, l845, 0u32, l843)?;
    ops::i64_store(vm, 0, l845, 8u32, l844)?;
    vm.set_mapped_i32(g_map, 282usize, l845)?;
    l846 = 1116647i64;
    l847 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l848 = s_i32_0;
    ops::i64_store(vm, 0, l848, 0u32, l846)?;
    ops::i64_store(vm, 0, l848, 8u32, l847)?;
    vm.set_mapped_i32(g_map, 283usize, l848)?;
    l849 = 1116648i64;
    l850 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l851 = s_i32_0;
    ops::i64_store(vm, 0, l851, 0u32, l849)?;
    ops::i64_store(vm, 0, l851, 8u32, l850)?;
    vm.set_mapped_i32(g_map, 284usize, l851)?;
    l852 = 1116649i64;
    l853 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l854 = s_i32_0;
    ops::i64_store(vm, 0, l854, 0u32, l852)?;
    ops::i64_store(vm, 0, l854, 8u32, l853)?;
    vm.set_mapped_i32(g_map, 285usize, l854)?;
    l855 = 1116650i64;
    l856 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l857 = s_i32_0;
    ops::i64_store(vm, 0, l857, 0u32, l855)?;
    ops::i64_store(vm, 0, l857, 8u32, l856)?;
    vm.set_mapped_i32(g_map, 286usize, l857)?;
    l858 = 1116651i64;
    l859 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l860 = s_i32_0;
    ops::i64_store(vm, 0, l860, 0u32, l858)?;
    ops::i64_store(vm, 0, l860, 8u32, l859)?;
    vm.set_mapped_i32(g_map, 287usize, l860)?;
    l861 = 1116652i64;
    l862 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l863 = s_i32_0;
    ops::i64_store(vm, 0, l863, 0u32, l861)?;
    ops::i64_store(vm, 0, l863, 8u32, l862)?;
    vm.set_mapped_i32(g_map, 288usize, l863)?;
    l864 = 1116653i64;
    l865 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l866 = s_i32_0;
    ops::i64_store(vm, 0, l866, 0u32, l864)?;
    ops::i64_store(vm, 0, l866, 8u32, l865)?;
    vm.set_mapped_i32(g_map, 289usize, l866)?;
    l867 = 1116654i64;
    l868 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l869 = s_i32_0;
    ops::i64_store(vm, 0, l869, 0u32, l867)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l869, 8u32, l868)?;
    vm.set_mapped_i32(g_map, 290usize, l869)?;
    l870 = 1116655i64;
    l871 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l872 = s_i32_0;
    ops::i64_store(vm, 0, l872, 0u32, l870)?;
    ops::i64_store(vm, 0, l872, 8u32, l871)?;
    vm.set_mapped_i32(g_map, 291usize, l872)?;
    l873 = 1116656i64;
    l874 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l875 = s_i32_0;
    ops::i64_store(vm, 0, l875, 0u32, l873)?;
    ops::i64_store(vm, 0, l875, 8u32, l874)?;
    vm.set_mapped_i32(g_map, 292usize, l875)?;
    l876 = 1116657i64;
    l877 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l878 = s_i32_0;
    ops::i64_store(vm, 0, l878, 0u32, l876)?;
    ops::i64_store(vm, 0, l878, 8u32, l877)?;
    vm.set_mapped_i32(g_map, 293usize, l878)?;
    l879 = 1116658i64;
    l880 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l881 = s_i32_0;
    ops::i64_store(vm, 0, l881, 0u32, l879)?;
    ops::i64_store(vm, 0, l881, 8u32, l880)?;
    vm.set_mapped_i32(g_map, 294usize, l881)?;
    l882 = 1116659i64;
    l883 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l884 = s_i32_0;
    ops::i64_store(vm, 0, l884, 0u32, l882)?;
    ops::i64_store(vm, 0, l884, 8u32, l883)?;
    vm.set_mapped_i32(g_map, 295usize, l884)?;
    l885 = 1116660i64;
    l886 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l887 = s_i32_0;
    ops::i64_store(vm, 0, l887, 0u32, l885)?;
    ops::i64_store(vm, 0, l887, 8u32, l886)?;
    vm.set_mapped_i32(g_map, 296usize, l887)?;
    l888 = 1116661i64;
    l889 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l890 = s_i32_0;
    ops::i64_store(vm, 0, l890, 0u32, l888)?;
    ops::i64_store(vm, 0, l890, 8u32, l889)?;
    vm.set_mapped_i32(g_map, 297usize, l890)?;
    l891 = 1116662i64;
    l892 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l893 = s_i32_0;
    ops::i64_store(vm, 0, l893, 0u32, l891)?;
    ops::i64_store(vm, 0, l893, 8u32, l892)?;
    vm.set_mapped_i32(g_map, 298usize, l893)?;
    l894 = 1116663i64;
    l895 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l896 = s_i32_0;
    ops::i64_store(vm, 0, l896, 0u32, l894)?;
    ops::i64_store(vm, 0, l896, 8u32, l895)?;
    vm.set_mapped_i32(g_map, 299usize, l896)?;
    l897 = 1116664i64;
    l898 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l899 = s_i32_0;
    ops::i64_store(vm, 0, l899, 0u32, l897)?;
    ops::i64_store(vm, 0, l899, 8u32, l898)?;
    vm.set_mapped_i32(g_map, 300usize, l899)?;
    l900 = 1116665i64;
    l901 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l902 = s_i32_0;
    ops::i64_store(vm, 0, l902, 0u32, l900)?;
    ops::i64_store(vm, 0, l902, 8u32, l901)?;
    vm.set_mapped_i32(g_map, 301usize, l902)?;
    l903 = 1116666i64;
    l904 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l905 = s_i32_0;
    ops::i64_store(vm, 0, l905, 0u32, l903)?;
    ops::i64_store(vm, 0, l905, 8u32, l904)?;
    vm.set_mapped_i32(g_map, 302usize, l905)?;
    l906 = 1116667i64;
    l907 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l908 = s_i32_0;
    ops::i64_store(vm, 0, l908, 0u32, l906)?;
    ops::i64_store(vm, 0, l908, 8u32, l907)?;
    vm.set_mapped_i32(g_map, 303usize, l908)?;
    l909 = 1116668i64;
    l910 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l911 = s_i32_0;
    ops::i64_store(vm, 0, l911, 0u32, l909)?;
    ops::i64_store(vm, 0, l911, 8u32, l910)?;
    vm.set_mapped_i32(g_map, 304usize, l911)?;
    l912 = 1116669i64;
    l913 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l914 = s_i32_0;
    ops::i64_store(vm, 0, l914, 0u32, l912)?;
    ops::i64_store(vm, 0, l914, 8u32, l913)?;
    vm.set_mapped_i32(g_map, 305usize, l914)?;
    l915 = 1116670i64;
    l916 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l917 = s_i32_0;
    ops::i64_store(vm, 0, l917, 0u32, l915)?;
    ops::i64_store(vm, 0, l917, 8u32, l916)?;
    vm.set_mapped_i32(g_map, 306usize, l917)?;
    l918 = 1116671i64;
    l919 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l920 = s_i32_0;
    ops::i64_store(vm, 0, l920, 0u32, l918)?;
    ops::i64_store(vm, 0, l920, 8u32, l919)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 307usize, l920)?;
    l921 = 1116672i64;
    l922 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l923 = s_i32_0;
    ops::i64_store(vm, 0, l923, 0u32, l921)?;
    ops::i64_store(vm, 0, l923, 8u32, l922)?;
    vm.set_mapped_i32(g_map, 308usize, l923)?;
    l924 = 1116673i64;
    l925 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l926 = s_i32_0;
    ops::i64_store(vm, 0, l926, 0u32, l924)?;
    ops::i64_store(vm, 0, l926, 8u32, l925)?;
    vm.set_mapped_i32(g_map, 309usize, l926)?;
    l927 = 1116674i64;
    l928 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l929 = s_i32_0;
    ops::i64_store(vm, 0, l929, 0u32, l927)?;
    ops::i64_store(vm, 0, l929, 8u32, l928)?;
    vm.set_mapped_i32(g_map, 310usize, l929)?;
    l930 = 1116675i64;
    l931 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l932 = s_i32_0;
    ops::i64_store(vm, 0, l932, 0u32, l930)?;
    ops::i64_store(vm, 0, l932, 8u32, l931)?;
    vm.set_mapped_i32(g_map, 311usize, l932)?;
    l933 = 1116676i64;
    l934 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l935 = s_i32_0;
    ops::i64_store(vm, 0, l935, 0u32, l933)?;
    ops::i64_store(vm, 0, l935, 8u32, l934)?;
    vm.set_mapped_i32(g_map, 312usize, l935)?;
    l936 = 1116677i64;
    l937 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l938 = s_i32_0;
    ops::i64_store(vm, 0, l938, 0u32, l936)?;
    ops::i64_store(vm, 0, l938, 8u32, l937)?;
    vm.set_mapped_i32(g_map, 313usize, l938)?;
    l939 = 1116678i64;
    l940 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l941 = s_i32_0;
    ops::i64_store(vm, 0, l941, 0u32, l939)?;
    ops::i64_store(vm, 0, l941, 8u32, l940)?;
    vm.set_mapped_i32(g_map, 314usize, l941)?;
    l942 = 1116679i64;
    l943 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l944 = s_i32_0;
    ops::i64_store(vm, 0, l944, 0u32, l942)?;
    ops::i64_store(vm, 0, l944, 8u32, l943)?;
    vm.set_mapped_i32(g_map, 315usize, l944)?;
    l945 = 1116680i64;
    l946 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l947 = s_i32_0;
    ops::i64_store(vm, 0, l947, 0u32, l945)?;
    ops::i64_store(vm, 0, l947, 8u32, l946)?;
    vm.set_mapped_i32(g_map, 316usize, l947)?;
    l948 = 1116681i64;
    l949 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l950 = s_i32_0;
    ops::i64_store(vm, 0, l950, 0u32, l948)?;
    ops::i64_store(vm, 0, l950, 8u32, l949)?;
    vm.set_mapped_i32(g_map, 317usize, l950)?;
    l951 = 1116682i64;
    l952 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l953 = s_i32_0;
    ops::i64_store(vm, 0, l953, 0u32, l951)?;
    ops::i64_store(vm, 0, l953, 8u32, l952)?;
    vm.set_mapped_i32(g_map, 318usize, l953)?;
    l954 = 1116683i64;
    l955 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l956 = s_i32_0;
    ops::i64_store(vm, 0, l956, 0u32, l954)?;
    ops::i64_store(vm, 0, l956, 8u32, l955)?;
    vm.set_mapped_i32(g_map, 319usize, l956)?;
    l957 = 1116684i64;
    l958 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l959 = s_i32_0;
    ops::i64_store(vm, 0, l959, 0u32, l957)?;
    ops::i64_store(vm, 0, l959, 8u32, l958)?;
    vm.set_mapped_i32(g_map, 320usize, l959)?;
    l960 = 1116688i64;
    l961 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l962 = s_i32_0;
    ops::i64_store(vm, 0, l962, 0u32, l960)?;
    ops::i64_store(vm, 0, l962, 8u32, l961)?;
    vm.set_mapped_i32(g_map, 321usize, l962)?;
    l963 = 1116689i64;
    l964 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l965 = s_i32_0;
    ops::i64_store(vm, 0, l965, 0u32, l963)?;
    ops::i64_store(vm, 0, l965, 8u32, l964)?;
    vm.set_mapped_i32(g_map, 322usize, l965)?;
    l966 = 1116690i64;
    l967 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l968 = s_i32_0;
    ops::i64_store(vm, 0, l968, 0u32, l966)?;
    ops::i64_store(vm, 0, l968, 8u32, l967)?;
    vm.set_mapped_i32(g_map, 323usize, l968)?;
    l969 = 1116691i64;
    l970 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l971 = s_i32_0;
    ops::i64_store(vm, 0, l971, 0u32, l969)?;
    ops::i64_store(vm, 0, l971, 8u32, l970)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 324usize, l971)?;
    l972 = 1116692i64;
    l973 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l974 = s_i32_0;
    ops::i64_store(vm, 0, l974, 0u32, l972)?;
    ops::i64_store(vm, 0, l974, 8u32, l973)?;
    vm.set_mapped_i32(g_map, 325usize, l974)?;
    l975 = 1116693i64;
    l976 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l977 = s_i32_0;
    ops::i64_store(vm, 0, l977, 0u32, l975)?;
    ops::i64_store(vm, 0, l977, 8u32, l976)?;
    vm.set_mapped_i32(g_map, 326usize, l977)?;
    l978 = 1116694i64;
    l979 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l980 = s_i32_0;
    ops::i64_store(vm, 0, l980, 0u32, l978)?;
    ops::i64_store(vm, 0, l980, 8u32, l979)?;
    vm.set_mapped_i32(g_map, 327usize, l980)?;
    l981 = 1116695i64;
    l982 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l983 = s_i32_0;
    ops::i64_store(vm, 0, l983, 0u32, l981)?;
    ops::i64_store(vm, 0, l983, 8u32, l982)?;
    vm.set_mapped_i32(g_map, 328usize, l983)?;
    l984 = 1116696i64;
    l985 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l986 = s_i32_0;
    ops::i64_store(vm, 0, l986, 0u32, l984)?;
    ops::i64_store(vm, 0, l986, 8u32, l985)?;
    vm.set_mapped_i32(g_map, 329usize, l986)?;
    l987 = 1116697i64;
    l988 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l989 = s_i32_0;
    ops::i64_store(vm, 0, l989, 0u32, l987)?;
    ops::i64_store(vm, 0, l989, 8u32, l988)?;
    vm.set_mapped_i32(g_map, 330usize, l989)?;
    l990 = 1116720i64;
    l991 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l992 = s_i32_0;
    ops::i64_store(vm, 0, l992, 0u32, l990)?;
    ops::i64_store(vm, 0, l992, 8u32, l991)?;
    vm.set_mapped_i32(g_map, 331usize, l992)?;
    l993 = 1116721i64;
    l994 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l995 = s_i32_0;
    ops::i64_store(vm, 0, l995, 0u32, l993)?;
    ops::i64_store(vm, 0, l995, 8u32, l994)?;
    vm.set_mapped_i32(g_map, 332usize, l995)?;
    l996 = 1116722i64;
    l997 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l998 = s_i32_0;
    ops::i64_store(vm, 0, l998, 0u32, l996)?;
    ops::i64_store(vm, 0, l998, 8u32, l997)?;
    vm.set_mapped_i32(g_map, 333usize, l998)?;
    l999 = 1116723i64;
    l1000 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1001 = s_i32_0;
    ops::i64_store(vm, 0, l1001, 0u32, l999)?;
    ops::i64_store(vm, 0, l1001, 8u32, l1000)?;
    vm.set_mapped_i32(g_map, 334usize, l1001)?;
    l1002 = 1116724i64;
    l1003 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1004 = s_i32_0;
    ops::i64_store(vm, 0, l1004, 0u32, l1002)?;
    ops::i64_store(vm, 0, l1004, 8u32, l1003)?;
    vm.set_mapped_i32(g_map, 335usize, l1004)?;
    l1005 = 1116725i64;
    l1006 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1007 = s_i32_0;
    ops::i64_store(vm, 0, l1007, 0u32, l1005)?;
    ops::i64_store(vm, 0, l1007, 8u32, l1006)?;
    vm.set_mapped_i32(g_map, 336usize, l1007)?;
    l1008 = 1116726i64;
    l1009 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1010 = s_i32_0;
    ops::i64_store(vm, 0, l1010, 0u32, l1008)?;
    ops::i64_store(vm, 0, l1010, 8u32, l1009)?;
    vm.set_mapped_i32(g_map, 337usize, l1010)?;
    l1011 = 1116727i64;
    l1012 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1013 = s_i32_0;
    ops::i64_store(vm, 0, l1013, 0u32, l1011)?;
    ops::i64_store(vm, 0, l1013, 8u32, l1012)?;
    vm.set_mapped_i32(g_map, 338usize, l1013)?;
    l1014 = 1116728i64;
    l1015 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1016 = s_i32_0;
    ops::i64_store(vm, 0, l1016, 0u32, l1014)?;
    ops::i64_store(vm, 0, l1016, 8u32, l1015)?;
    vm.set_mapped_i32(g_map, 339usize, l1016)?;
    l1017 = 1116784i64;
    l1018 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1019 = s_i32_0;
    ops::i64_store(vm, 0, l1019, 0u32, l1017)?;
    ops::i64_store(vm, 0, l1019, 8u32, l1018)?;
    vm.set_mapped_i32(g_map, 340usize, l1019)?;
    l1020 = 1116785i64;
    l1021 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1022 = s_i32_0;
    ops::i64_store(vm, 0, l1022, 0u32, l1020)?;
    ops::i64_store(vm, 0, l1022, 8u32, l1021)?;
    vm.set_mapped_i32(g_map, 341usize, l1022)?;
    vm.deduct_1(host)?;
    l1023 = 1116786i64;
    l1024 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1025 = s_i32_0;
    ops::i64_store(vm, 0, l1025, 0u32, l1023)?;
    ops::i64_store(vm, 0, l1025, 8u32, l1024)?;
    vm.set_mapped_i32(g_map, 342usize, l1025)?;
    l1026 = 1116787i64;
    l1027 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1028 = s_i32_0;
    ops::i64_store(vm, 0, l1028, 0u32, l1026)?;
    ops::i64_store(vm, 0, l1028, 8u32, l1027)?;
    vm.set_mapped_i32(g_map, 343usize, l1028)?;
    l1029 = 1116788i64;
    l1030 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1031 = s_i32_0;
    ops::i64_store(vm, 0, l1031, 0u32, l1029)?;
    ops::i64_store(vm, 0, l1031, 8u32, l1030)?;
    vm.set_mapped_i32(g_map, 344usize, l1031)?;
    l1032 = 1116789i64;
    l1033 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1034 = s_i32_0;
    ops::i64_store(vm, 0, l1034, 0u32, l1032)?;
    ops::i64_store(vm, 0, l1034, 8u32, l1033)?;
    vm.set_mapped_i32(g_map, 345usize, l1034)?;
    l1035 = 1116790i64;
    l1036 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1037 = s_i32_0;
    ops::i64_store(vm, 0, l1037, 0u32, l1035)?;
    ops::i64_store(vm, 0, l1037, 8u32, l1036)?;
    vm.set_mapped_i32(g_map, 346usize, l1037)?;
    l1038 = 1116791i64;
    l1039 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1040 = s_i32_0;
    ops::i64_store(vm, 0, l1040, 0u32, l1038)?;
    ops::i64_store(vm, 0, l1040, 8u32, l1039)?;
    vm.set_mapped_i32(g_map, 347usize, l1040)?;
    l1041 = 1114226i64;
    l1042 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1043 = s_i32_0;
    ops::i64_store(vm, 0, l1043, 0u32, l1041)?;
    ops::i64_store(vm, 0, l1043, 8u32, l1042)?;
    vm.set_mapped_i32(g_map, 348usize, l1043)?;
    l1044 = 1114227i64;
    l1045 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1046 = s_i32_0;
    ops::i64_store(vm, 0, l1046, 0u32, l1044)?;
    ops::i64_store(vm, 0, l1046, 8u32, l1045)?;
    vm.set_mapped_i32(g_map, 349usize, l1046)?;
    l1047 = 1114364i64;
    l1048 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1049 = s_i32_0;
    ops::i64_store(vm, 0, l1049, 0u32, l1047)?;
    ops::i64_store(vm, 0, l1049, 8u32, l1048)?;
    vm.set_mapped_i32(g_map, 350usize, l1049)?;
    l1050 = 1114366i64;
    l1051 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1052 = s_i32_0;
    ops::i64_store(vm, 0, l1052, 0u32, l1050)?;
    ops::i64_store(vm, 0, l1052, 8u32, l1051)?;
    vm.set_mapped_i32(g_map, 351usize, l1052)?;
    l1053 = 1114416i64;
    l1054 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1055 = s_i32_0;
    ops::i64_store(vm, 0, l1055, 0u32, l1053)?;
    ops::i64_store(vm, 0, l1055, 8u32, l1054)?;
    vm.set_mapped_i32(g_map, 352usize, l1055)?;
    l1056 = 1114419i64;
    l1057 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1058 = s_i32_0;
    ops::i64_store(vm, 0, l1058, 0u32, l1056)?;
    ops::i64_store(vm, 0, l1058, 8u32, l1057)?;
    vm.set_mapped_i32(g_map, 353usize, l1058)?;
    l1059 = 1114760i64;
    l1060 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1061 = s_i32_0;
    ops::i64_store(vm, 0, l1061, 0u32, l1059)?;
    ops::i64_store(vm, 0, l1061, 8u32, l1060)?;
    vm.set_mapped_i32(g_map, 354usize, l1061)?;
    l1062 = 1114813i64;
    l1063 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1064 = s_i32_0;
    ops::i64_store(vm, 0, l1064, 0u32, l1062)?;
    ops::i64_store(vm, 0, l1064, 8u32, l1063)?;
    vm.set_mapped_i32(g_map, 355usize, l1064)?;
    l1065 = 1114824i64;
    l1066 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1067 = s_i32_0;
    ops::i64_store(vm, 0, l1067, 0u32, l1065)?;
    ops::i64_store(vm, 0, l1067, 8u32, l1066)?;
    vm.set_mapped_i32(g_map, 356usize, l1067)?;
    l1068 = 1116848i64;
    l1069 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1070 = s_i32_0;
    ops::i64_store(vm, 0, l1070, 0u32, l1068)?;
    ops::i64_store(vm, 0, l1070, 8u32, l1069)?;
    vm.set_mapped_i32(g_map, 357usize, l1070)?;
    l1071 = 1116055i64;
    l1072 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1073 = s_i32_0;
    ops::i64_store(vm, 0, l1073, 0u32, l1071)?;
    ops::i64_store(vm, 0, l1073, 8u32, l1072)?;
    vm.set_mapped_i32(g_map, 358usize, l1073)?;
    vm.deduct_1(host)?;
    l1074 = 1116056i64;
    l1075 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1076 = s_i32_0;
    ops::i64_store(vm, 0, l1076, 0u32, l1074)?;
    ops::i64_store(vm, 0, l1076, 8u32, l1075)?;
    vm.set_mapped_i32(g_map, 359usize, l1076)?;
    l1077 = 1116057i64;
    l1078 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1079 = s_i32_0;
    ops::i64_store(vm, 0, l1079, 0u32, l1077)?;
    ops::i64_store(vm, 0, l1079, 8u32, l1078)?;
    vm.set_mapped_i32(g_map, 360usize, l1079)?;
    l1080 = 1116058i64;
    l1081 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1082 = s_i32_0;
    ops::i64_store(vm, 0, l1082, 0u32, l1080)?;
    ops::i64_store(vm, 0, l1082, 8u32, l1081)?;
    vm.set_mapped_i32(g_map, 361usize, l1082)?;
    l1083 = 1116059i64;
    l1084 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1085 = s_i32_0;
    ops::i64_store(vm, 0, l1085, 0u32, l1083)?;
    ops::i64_store(vm, 0, l1085, 8u32, l1084)?;
    vm.set_mapped_i32(g_map, 362usize, l1085)?;
    l1086 = 1116060i64;
    l1087 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1088 = s_i32_0;
    ops::i64_store(vm, 0, l1088, 0u32, l1086)?;
    ops::i64_store(vm, 0, l1088, 8u32, l1087)?;
    vm.set_mapped_i32(g_map, 363usize, l1088)?;
    l1089 = 1116061i64;
    l1090 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1091 = s_i32_0;
    ops::i64_store(vm, 0, l1091, 0u32, l1089)?;
    ops::i64_store(vm, 0, l1091, 8u32, l1090)?;
    vm.set_mapped_i32(g_map, 364usize, l1091)?;
    l1092 = 1116062i64;
    l1093 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1094 = s_i32_0;
    ops::i64_store(vm, 0, l1094, 0u32, l1092)?;
    ops::i64_store(vm, 0, l1094, 8u32, l1093)?;
    vm.set_mapped_i32(g_map, 365usize, l1094)?;
    l1095 = 1116063i64;
    l1096 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1097 = s_i32_0;
    ops::i64_store(vm, 0, l1097, 0u32, l1095)?;
    ops::i64_store(vm, 0, l1097, 8u32, l1096)?;
    vm.set_mapped_i32(g_map, 366usize, l1097)?;
    l1098 = 1116064i64;
    l1099 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1100 = s_i32_0;
    ops::i64_store(vm, 0, l1100, 0u32, l1098)?;
    ops::i64_store(vm, 0, l1100, 8u32, l1099)?;
    vm.set_mapped_i32(g_map, 367usize, l1100)?;
    l1101 = 1116065i64;
    l1102 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1103 = s_i32_0;
    ops::i64_store(vm, 0, l1103, 0u32, l1101)?;
    ops::i64_store(vm, 0, l1103, 8u32, l1102)?;
    vm.set_mapped_i32(g_map, 368usize, l1103)?;
    l1104 = 1116066i64;
    l1105 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1106 = s_i32_0;
    ops::i64_store(vm, 0, l1106, 0u32, l1104)?;
    ops::i64_store(vm, 0, l1106, 8u32, l1105)?;
    vm.set_mapped_i32(g_map, 369usize, l1106)?;
    l1107 = 1116067i64;
    l1108 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1109 = s_i32_0;
    ops::i64_store(vm, 0, l1109, 0u32, l1107)?;
    ops::i64_store(vm, 0, l1109, 8u32, l1108)?;
    vm.set_mapped_i32(g_map, 370usize, l1109)?;
    l1110 = 1116068i64;
    l1111 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1112 = s_i32_0;
    ops::i64_store(vm, 0, l1112, 0u32, l1110)?;
    ops::i64_store(vm, 0, l1112, 8u32, l1111)?;
    vm.set_mapped_i32(g_map, 371usize, l1112)?;
    l1113 = 1116069i64;
    l1114 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1115 = s_i32_0;
    ops::i64_store(vm, 0, l1115, 0u32, l1113)?;
    ops::i64_store(vm, 0, l1115, 8u32, l1114)?;
    vm.set_mapped_i32(g_map, 372usize, l1115)?;
    l1116 = 1116070i64;
    l1117 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1118 = s_i32_0;
    ops::i64_store(vm, 0, l1118, 0u32, l1116)?;
    ops::i64_store(vm, 0, l1118, 8u32, l1117)?;
    vm.set_mapped_i32(g_map, 373usize, l1118)?;
    l1119 = 1116071i64;
    l1120 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1121 = s_i32_0;
    ops::i64_store(vm, 0, l1121, 0u32, l1119)?;
    ops::i64_store(vm, 0, l1121, 8u32, l1120)?;
    vm.set_mapped_i32(g_map, 374usize, l1121)?;
    l1122 = 1116072i64;
    l1123 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1124 = s_i32_0;
    ops::i64_store(vm, 0, l1124, 0u32, l1122)?;
    ops::i64_store(vm, 0, l1124, 8u32, l1123)?;
    vm.set_mapped_i32(g_map, 375usize, l1124)?;
    l1125 = 1116073i64;
    vm.deduct_1(host)?;
    l1126 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1127 = s_i32_0;
    ops::i64_store(vm, 0, l1127, 0u32, l1125)?;
    ops::i64_store(vm, 0, l1127, 8u32, l1126)?;
    vm.set_mapped_i32(g_map, 376usize, l1127)?;
    vm.set_mapped_i32(g_map, 377usize, 0i32)?;
    vm.set_mapped_i32(g_map, 378usize, 1i32)?;
    vm.set_mapped_i32(g_map, 379usize, 2i32)?;
    vm.set_mapped_i32(g_map, 380usize, 3i32)?;
    vm.set_mapped_i32(g_map, 381usize, 4i32)?;
    vm.set_mapped_i32(g_map, 382usize, 6i32)?;
    vm.set_mapped_i32(g_map, 383usize, 7i32)?;
    l1128 = 0i64;
    l1129 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1130 = s_i32_0;
    ops::i64_store(vm, 0, l1130, 0u32, l1128)?;
    ops::i64_store(vm, 0, l1130, 8u32, l1129)?;
    vm.set_mapped_i32(g_map, 384usize, l1130)?;
    l1131 = 1i64;
    l1132 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1133 = s_i32_0;
    ops::i64_store(vm, 0, l1133, 0u32, l1131)?;
    ops::i64_store(vm, 0, l1133, 8u32, l1132)?;
    vm.set_mapped_i32(g_map, 385usize, l1133)?;
    l1134 = -1i64;
    l1135 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1136 = s_i32_0;
    ops::i64_store(vm, 0, l1136, 0u32, l1134)?;
    ops::i64_store(vm, 0, l1136, 8u32, l1135)?;
    vm.set_mapped_i32(g_map, 386usize, l1136)?;
    vm.set_mapped_i32(g_map, 387usize, 5i32)?;
    vm.set_mapped_i32(g_map, 388usize, 8i32)?;
    vm.set_mapped_i32(g_map, 389usize, 9i32)?;
    vm.set_mapped_i32(g_map, 390usize, 10i32)?;
    l1137 = 2228224i64;
    l1138 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1139 = s_i32_0;
    ops::i64_store(vm, 0, l1139, 0u32, l1137)?;
    ops::i64_store(vm, 0, l1139, 8u32, l1138)?;
    vm.set_mapped_i32(g_map, 391usize, l1139)?;
    l1140 = 2228225i64;
    l1141 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1142 = s_i32_0;
    ops::i64_store(vm, 0, l1142, 0u32, l1140)?;
    ops::i64_store(vm, 0, l1142, 8u32, l1141)?;
    vm.set_mapped_i32(g_map, 392usize, l1142)?;
    l1143 = 2228226i64;
    l1144 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1145 = s_i32_0;
    ops::i64_store(vm, 0, l1145, 0u32, l1143)?;
    ops::i64_store(vm, 0, l1145, 8u32, l1144)?;
    vm.set_mapped_i32(g_map, 393usize, l1145)?;
    l1146 = 2228227i64;
    l1147 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1148 = s_i32_0;
    ops::i64_store(vm, 0, l1148, 0u32, l1146)?;
    ops::i64_store(vm, 0, l1148, 8u32, l1147)?;
    vm.set_mapped_i32(g_map, 394usize, l1148)?;
    l1149 = 2228228i64;
    l1150 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1151 = s_i32_0;
    ops::i64_store(vm, 0, l1151, 0u32, l1149)?;
    ops::i64_store(vm, 0, l1151, 8u32, l1150)?;
    vm.set_mapped_i32(g_map, 395usize, l1151)?;
    l1152 = 2228229i64;
    l1153 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1154 = s_i32_0;
    ops::i64_store(vm, 0, l1154, 0u32, l1152)?;
    ops::i64_store(vm, 0, l1154, 8u32, l1153)?;
    vm.set_mapped_i32(g_map, 396usize, l1154)?;
    l1155 = 2228230i64;
    l1156 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1157 = s_i32_0;
    ops::i64_store(vm, 0, l1157, 0u32, l1155)?;
    ops::i64_store(vm, 0, l1157, 8u32, l1156)?;
    vm.set_mapped_i32(g_map, 397usize, l1157)?;
    l1158 = 2228231i64;
    l1159 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1160 = s_i32_0;
    ops::i64_store(vm, 0, l1160, 0u32, l1158)?;
    ops::i64_store(vm, 0, l1160, 8u32, l1159)?;
    vm.set_mapped_i32(g_map, 398usize, l1160)?;
    l1161 = 2228232i64;
    l1162 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1163 = s_i32_0;
    ops::i64_store(vm, 0, l1163, 0u32, l1161)?;
    ops::i64_store(vm, 0, l1163, 8u32, l1162)?;
    vm.set_mapped_i32(g_map, 399usize, l1163)?;
    l1164 = 2228233i64;
    l1165 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1166 = s_i32_0;
    ops::i64_store(vm, 0, l1166, 0u32, l1164)?;
    ops::i64_store(vm, 0, l1166, 8u32, l1165)?;
    vm.set_mapped_i32(g_map, 400usize, l1166)?;
    l1167 = 2228234i64;
    l1168 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1169 = s_i32_0;
    ops::i64_store(vm, 0, l1169, 0u32, l1167)?;
    ops::i64_store(vm, 0, l1169, 8u32, l1168)?;
    vm.set_mapped_i32(g_map, 401usize, l1169)?;
    l1170 = 2228235i64;
    l1171 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1172 = s_i32_0;
    ops::i64_store(vm, 0, l1172, 0u32, l1170)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1172, 8u32, l1171)?;
    vm.set_mapped_i32(g_map, 402usize, l1172)?;
    l1173 = 2228236i64;
    l1174 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1175 = s_i32_0;
    ops::i64_store(vm, 0, l1175, 0u32, l1173)?;
    ops::i64_store(vm, 0, l1175, 8u32, l1174)?;
    vm.set_mapped_i32(g_map, 403usize, l1175)?;
    l1176 = 2228237i64;
    l1177 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1178 = s_i32_0;
    ops::i64_store(vm, 0, l1178, 0u32, l1176)?;
    ops::i64_store(vm, 0, l1178, 8u32, l1177)?;
    vm.set_mapped_i32(g_map, 404usize, l1178)?;
    l1179 = 2228238i64;
    l1180 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1181 = s_i32_0;
    ops::i64_store(vm, 0, l1181, 0u32, l1179)?;
    ops::i64_store(vm, 0, l1181, 8u32, l1180)?;
    vm.set_mapped_i32(g_map, 405usize, l1181)?;
    l1182 = 2228239i64;
    l1183 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1184 = s_i32_0;
    ops::i64_store(vm, 0, l1184, 0u32, l1182)?;
    ops::i64_store(vm, 0, l1184, 8u32, l1183)?;
    vm.set_mapped_i32(g_map, 406usize, l1184)?;
    l1185 = 2228240i64;
    l1186 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1187 = s_i32_0;
    ops::i64_store(vm, 0, l1187, 0u32, l1185)?;
    ops::i64_store(vm, 0, l1187, 8u32, l1186)?;
    vm.set_mapped_i32(g_map, 407usize, l1187)?;
    l1188 = 2228241i64;
    l1189 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1190 = s_i32_0;
    ops::i64_store(vm, 0, l1190, 0u32, l1188)?;
    ops::i64_store(vm, 0, l1190, 8u32, l1189)?;
    vm.set_mapped_i32(g_map, 408usize, l1190)?;
    l1191 = 2228242i64;
    l1192 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1193 = s_i32_0;
    ops::i64_store(vm, 0, l1193, 0u32, l1191)?;
    ops::i64_store(vm, 0, l1193, 8u32, l1192)?;
    vm.set_mapped_i32(g_map, 409usize, l1193)?;
    l1194 = 2228243i64;
    l1195 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1196 = s_i32_0;
    ops::i64_store(vm, 0, l1196, 0u32, l1194)?;
    ops::i64_store(vm, 0, l1196, 8u32, l1195)?;
    vm.set_mapped_i32(g_map, 410usize, l1196)?;
    l1197 = 2228244i64;
    l1198 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1199 = s_i32_0;
    ops::i64_store(vm, 0, l1199, 0u32, l1197)?;
    ops::i64_store(vm, 0, l1199, 8u32, l1198)?;
    vm.set_mapped_i32(g_map, 411usize, l1199)?;
    l1200 = 2228245i64;
    l1201 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1202 = s_i32_0;
    ops::i64_store(vm, 0, l1202, 0u32, l1200)?;
    ops::i64_store(vm, 0, l1202, 8u32, l1201)?;
    vm.set_mapped_i32(g_map, 412usize, l1202)?;
    l1203 = 2228246i64;
    l1204 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1205 = s_i32_0;
    ops::i64_store(vm, 0, l1205, 0u32, l1203)?;
    ops::i64_store(vm, 0, l1205, 8u32, l1204)?;
    vm.set_mapped_i32(g_map, 413usize, l1205)?;
    l1206 = 2228247i64;
    l1207 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1208 = s_i32_0;
    ops::i64_store(vm, 0, l1208, 0u32, l1206)?;
    ops::i64_store(vm, 0, l1208, 8u32, l1207)?;
    vm.set_mapped_i32(g_map, 414usize, l1208)?;
    l1209 = 2228248i64;
    l1210 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1211 = s_i32_0;
    ops::i64_store(vm, 0, l1211, 0u32, l1209)?;
    ops::i64_store(vm, 0, l1211, 8u32, l1210)?;
    vm.set_mapped_i32(g_map, 415usize, l1211)?;
    l1212 = 2228249i64;
    l1213 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1214 = s_i32_0;
    ops::i64_store(vm, 0, l1214, 0u32, l1212)?;
    ops::i64_store(vm, 0, l1214, 8u32, l1213)?;
    vm.set_mapped_i32(g_map, 416usize, l1214)?;
    l1215 = 2228250i64;
    l1216 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1217 = s_i32_0;
    ops::i64_store(vm, 0, l1217, 0u32, l1215)?;
    ops::i64_store(vm, 0, l1217, 8u32, l1216)?;
    vm.set_mapped_i32(g_map, 417usize, l1217)?;
    l1218 = 2228251i64;
    l1219 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1220 = s_i32_0;
    ops::i64_store(vm, 0, l1220, 0u32, l1218)?;
    ops::i64_store(vm, 0, l1220, 8u32, l1219)?;
    vm.set_mapped_i32(g_map, 418usize, l1220)?;
    l1221 = 2228252i64;
    l1222 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1223 = s_i32_0;
    ops::i64_store(vm, 0, l1223, 0u32, l1221)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1223, 8u32, l1222)?;
    vm.set_mapped_i32(g_map, 419usize, l1223)?;
    l1224 = 2228253i64;
    l1225 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1226 = s_i32_0;
    ops::i64_store(vm, 0, l1226, 0u32, l1224)?;
    ops::i64_store(vm, 0, l1226, 8u32, l1225)?;
    vm.set_mapped_i32(g_map, 420usize, l1226)?;
    l1227 = 2228254i64;
    l1228 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1229 = s_i32_0;
    ops::i64_store(vm, 0, l1229, 0u32, l1227)?;
    ops::i64_store(vm, 0, l1229, 8u32, l1228)?;
    vm.set_mapped_i32(g_map, 421usize, l1229)?;
    l1230 = 2228255i64;
    l1231 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1232 = s_i32_0;
    ops::i64_store(vm, 0, l1232, 0u32, l1230)?;
    ops::i64_store(vm, 0, l1232, 8u32, l1231)?;
    vm.set_mapped_i32(g_map, 422usize, l1232)?;
    l1233 = 2228256i64;
    l1234 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1235 = s_i32_0;
    ops::i64_store(vm, 0, l1235, 0u32, l1233)?;
    ops::i64_store(vm, 0, l1235, 8u32, l1234)?;
    vm.set_mapped_i32(g_map, 423usize, l1235)?;
    l1236 = 2228257i64;
    l1237 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1238 = s_i32_0;
    ops::i64_store(vm, 0, l1238, 0u32, l1236)?;
    ops::i64_store(vm, 0, l1238, 8u32, l1237)?;
    vm.set_mapped_i32(g_map, 424usize, l1238)?;
    l1239 = 2228258i64;
    l1240 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1241 = s_i32_0;
    ops::i64_store(vm, 0, l1241, 0u32, l1239)?;
    ops::i64_store(vm, 0, l1241, 8u32, l1240)?;
    vm.set_mapped_i32(g_map, 425usize, l1241)?;
    l1242 = 2228259i64;
    l1243 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1244 = s_i32_0;
    ops::i64_store(vm, 0, l1244, 0u32, l1242)?;
    ops::i64_store(vm, 0, l1244, 8u32, l1243)?;
    vm.set_mapped_i32(g_map, 426usize, l1244)?;
    l1245 = 2228260i64;
    l1246 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1247 = s_i32_0;
    ops::i64_store(vm, 0, l1247, 0u32, l1245)?;
    ops::i64_store(vm, 0, l1247, 8u32, l1246)?;
    vm.set_mapped_i32(g_map, 427usize, l1247)?;
    l1248 = 2228261i64;
    l1249 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1250 = s_i32_0;
    ops::i64_store(vm, 0, l1250, 0u32, l1248)?;
    ops::i64_store(vm, 0, l1250, 8u32, l1249)?;
    vm.set_mapped_i32(g_map, 428usize, l1250)?;
    l1251 = 2228262i64;
    l1252 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1253 = s_i32_0;
    ops::i64_store(vm, 0, l1253, 0u32, l1251)?;
    ops::i64_store(vm, 0, l1253, 8u32, l1252)?;
    vm.set_mapped_i32(g_map, 429usize, l1253)?;
    l1254 = 2228263i64;
    l1255 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1256 = s_i32_0;
    ops::i64_store(vm, 0, l1256, 0u32, l1254)?;
    ops::i64_store(vm, 0, l1256, 8u32, l1255)?;
    vm.set_mapped_i32(g_map, 430usize, l1256)?;
    l1257 = 2228264i64;
    l1258 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1259 = s_i32_0;
    ops::i64_store(vm, 0, l1259, 0u32, l1257)?;
    ops::i64_store(vm, 0, l1259, 8u32, l1258)?;
    vm.set_mapped_i32(g_map, 431usize, l1259)?;
    l1260 = 2228265i64;
    l1261 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1262 = s_i32_0;
    ops::i64_store(vm, 0, l1262, 0u32, l1260)?;
    ops::i64_store(vm, 0, l1262, 8u32, l1261)?;
    vm.set_mapped_i32(g_map, 432usize, l1262)?;
    l1263 = 2228266i64;
    l1264 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1265 = s_i32_0;
    ops::i64_store(vm, 0, l1265, 0u32, l1263)?;
    ops::i64_store(vm, 0, l1265, 8u32, l1264)?;
    vm.set_mapped_i32(g_map, 433usize, l1265)?;
    l1266 = 2228267i64;
    l1267 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1268 = s_i32_0;
    ops::i64_store(vm, 0, l1268, 0u32, l1266)?;
    ops::i64_store(vm, 0, l1268, 8u32, l1267)?;
    vm.set_mapped_i32(g_map, 434usize, l1268)?;
    l1269 = 2228268i64;
    l1270 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1271 = s_i32_0;
    ops::i64_store(vm, 0, l1271, 0u32, l1269)?;
    ops::i64_store(vm, 0, l1271, 8u32, l1270)?;
    vm.set_mapped_i32(g_map, 435usize, l1271)?;
    l1272 = 2228269i64;
    l1273 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1274 = s_i32_0;
    ops::i64_store(vm, 0, l1274, 0u32, l1272)?;
    ops::i64_store(vm, 0, l1274, 8u32, l1273)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 436usize, l1274)?;
    l1275 = 2228270i64;
    l1276 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1277 = s_i32_0;
    ops::i64_store(vm, 0, l1277, 0u32, l1275)?;
    ops::i64_store(vm, 0, l1277, 8u32, l1276)?;
    vm.set_mapped_i32(g_map, 437usize, l1277)?;
    l1278 = 2228271i64;
    l1279 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1280 = s_i32_0;
    ops::i64_store(vm, 0, l1280, 0u32, l1278)?;
    ops::i64_store(vm, 0, l1280, 8u32, l1279)?;
    vm.set_mapped_i32(g_map, 438usize, l1280)?;
    l1281 = 2228272i64;
    l1282 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1283 = s_i32_0;
    ops::i64_store(vm, 0, l1283, 0u32, l1281)?;
    ops::i64_store(vm, 0, l1283, 8u32, l1282)?;
    vm.set_mapped_i32(g_map, 439usize, l1283)?;
    l1284 = 2228273i64;
    l1285 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1286 = s_i32_0;
    ops::i64_store(vm, 0, l1286, 0u32, l1284)?;
    ops::i64_store(vm, 0, l1286, 8u32, l1285)?;
    vm.set_mapped_i32(g_map, 440usize, l1286)?;
    l1287 = 2228274i64;
    l1288 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1289 = s_i32_0;
    ops::i64_store(vm, 0, l1289, 0u32, l1287)?;
    ops::i64_store(vm, 0, l1289, 8u32, l1288)?;
    vm.set_mapped_i32(g_map, 441usize, l1289)?;
    l1290 = 2228275i64;
    l1291 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1292 = s_i32_0;
    ops::i64_store(vm, 0, l1292, 0u32, l1290)?;
    ops::i64_store(vm, 0, l1292, 8u32, l1291)?;
    vm.set_mapped_i32(g_map, 442usize, l1292)?;
    l1293 = 2228276i64;
    l1294 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1295 = s_i32_0;
    ops::i64_store(vm, 0, l1295, 0u32, l1293)?;
    ops::i64_store(vm, 0, l1295, 8u32, l1294)?;
    vm.set_mapped_i32(g_map, 443usize, l1295)?;
    l1296 = 2228277i64;
    l1297 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1298 = s_i32_0;
    ops::i64_store(vm, 0, l1298, 0u32, l1296)?;
    ops::i64_store(vm, 0, l1298, 8u32, l1297)?;
    vm.set_mapped_i32(g_map, 444usize, l1298)?;
    l1299 = 2228278i64;
    l1300 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1301 = s_i32_0;
    ops::i64_store(vm, 0, l1301, 0u32, l1299)?;
    ops::i64_store(vm, 0, l1301, 8u32, l1300)?;
    vm.set_mapped_i32(g_map, 445usize, l1301)?;
    l1302 = 2228279i64;
    l1303 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1304 = s_i32_0;
    ops::i64_store(vm, 0, l1304, 0u32, l1302)?;
    ops::i64_store(vm, 0, l1304, 8u32, l1303)?;
    vm.set_mapped_i32(g_map, 446usize, l1304)?;
    l1305 = 2228280i64;
    l1306 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1307 = s_i32_0;
    ops::i64_store(vm, 0, l1307, 0u32, l1305)?;
    ops::i64_store(vm, 0, l1307, 8u32, l1306)?;
    vm.set_mapped_i32(g_map, 447usize, l1307)?;
    l1308 = 2228281i64;
    l1309 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1310 = s_i32_0;
    ops::i64_store(vm, 0, l1310, 0u32, l1308)?;
    ops::i64_store(vm, 0, l1310, 8u32, l1309)?;
    vm.set_mapped_i32(g_map, 448usize, l1310)?;
    l1311 = 2228282i64;
    l1312 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1313 = s_i32_0;
    ops::i64_store(vm, 0, l1313, 0u32, l1311)?;
    ops::i64_store(vm, 0, l1313, 8u32, l1312)?;
    vm.set_mapped_i32(g_map, 449usize, l1313)?;
    l1314 = 2228283i64;
    l1315 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1316 = s_i32_0;
    ops::i64_store(vm, 0, l1316, 0u32, l1314)?;
    ops::i64_store(vm, 0, l1316, 8u32, l1315)?;
    vm.set_mapped_i32(g_map, 450usize, l1316)?;
    l1317 = 2228284i64;
    l1318 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1319 = s_i32_0;
    ops::i64_store(vm, 0, l1319, 0u32, l1317)?;
    ops::i64_store(vm, 0, l1319, 8u32, l1318)?;
    vm.set_mapped_i32(g_map, 451usize, l1319)?;
    l1320 = 2228285i64;
    l1321 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1322 = s_i32_0;
    ops::i64_store(vm, 0, l1322, 0u32, l1320)?;
    ops::i64_store(vm, 0, l1322, 8u32, l1321)?;
    vm.set_mapped_i32(g_map, 452usize, l1322)?;
    l1323 = 2228286i64;
    l1324 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1325 = s_i32_0;
    ops::i64_store(vm, 0, l1325, 0u32, l1323)?;
    ops::i64_store(vm, 0, l1325, 8u32, l1324)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 453usize, l1325)?;
    l1326 = 2228287i64;
    l1327 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1328 = s_i32_0;
    ops::i64_store(vm, 0, l1328, 0u32, l1326)?;
    ops::i64_store(vm, 0, l1328, 8u32, l1327)?;
    vm.set_mapped_i32(g_map, 454usize, l1328)?;
    l1329 = 2228288i64;
    l1330 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1331 = s_i32_0;
    ops::i64_store(vm, 0, l1331, 0u32, l1329)?;
    ops::i64_store(vm, 0, l1331, 8u32, l1330)?;
    vm.set_mapped_i32(g_map, 455usize, l1331)?;
    l1332 = 2228289i64;
    l1333 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1334 = s_i32_0;
    ops::i64_store(vm, 0, l1334, 0u32, l1332)?;
    ops::i64_store(vm, 0, l1334, 8u32, l1333)?;
    vm.set_mapped_i32(g_map, 456usize, l1334)?;
    l1335 = 2228290i64;
    l1336 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1337 = s_i32_0;
    ops::i64_store(vm, 0, l1337, 0u32, l1335)?;
    ops::i64_store(vm, 0, l1337, 8u32, l1336)?;
    vm.set_mapped_i32(g_map, 457usize, l1337)?;
    l1338 = 2228291i64;
    l1339 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1340 = s_i32_0;
    ops::i64_store(vm, 0, l1340, 0u32, l1338)?;
    ops::i64_store(vm, 0, l1340, 8u32, l1339)?;
    vm.set_mapped_i32(g_map, 458usize, l1340)?;
    l1341 = 2228292i64;
    l1342 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1343 = s_i32_0;
    ops::i64_store(vm, 0, l1343, 0u32, l1341)?;
    ops::i64_store(vm, 0, l1343, 8u32, l1342)?;
    vm.set_mapped_i32(g_map, 459usize, l1343)?;
    l1344 = 2228293i64;
    l1345 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1346 = s_i32_0;
    ops::i64_store(vm, 0, l1346, 0u32, l1344)?;
    ops::i64_store(vm, 0, l1346, 8u32, l1345)?;
    vm.set_mapped_i32(g_map, 460usize, l1346)?;
    l1347 = 2228294i64;
    l1348 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1349 = s_i32_0;
    ops::i64_store(vm, 0, l1349, 0u32, l1347)?;
    ops::i64_store(vm, 0, l1349, 8u32, l1348)?;
    vm.set_mapped_i32(g_map, 461usize, l1349)?;
    l1350 = 2228295i64;
    l1351 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1352 = s_i32_0;
    ops::i64_store(vm, 0, l1352, 0u32, l1350)?;
    ops::i64_store(vm, 0, l1352, 8u32, l1351)?;
    vm.set_mapped_i32(g_map, 462usize, l1352)?;
    l1353 = 2228296i64;
    l1354 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1355 = s_i32_0;
    ops::i64_store(vm, 0, l1355, 0u32, l1353)?;
    ops::i64_store(vm, 0, l1355, 8u32, l1354)?;
    vm.set_mapped_i32(g_map, 463usize, l1355)?;
    l1356 = 2228297i64;
    l1357 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1358 = s_i32_0;
    ops::i64_store(vm, 0, l1358, 0u32, l1356)?;
    ops::i64_store(vm, 0, l1358, 8u32, l1357)?;
    vm.set_mapped_i32(g_map, 464usize, l1358)?;
    l1359 = 2228298i64;
    l1360 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1361 = s_i32_0;
    ops::i64_store(vm, 0, l1361, 0u32, l1359)?;
    ops::i64_store(vm, 0, l1361, 8u32, l1360)?;
    vm.set_mapped_i32(g_map, 465usize, l1361)?;
    l1362 = 2228299i64;
    l1363 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1364 = s_i32_0;
    ops::i64_store(vm, 0, l1364, 0u32, l1362)?;
    ops::i64_store(vm, 0, l1364, 8u32, l1363)?;
    vm.set_mapped_i32(g_map, 466usize, l1364)?;
    l1365 = 2228300i64;
    l1366 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1367 = s_i32_0;
    ops::i64_store(vm, 0, l1367, 0u32, l1365)?;
    ops::i64_store(vm, 0, l1367, 8u32, l1366)?;
    vm.set_mapped_i32(g_map, 467usize, l1367)?;
    l1368 = 2228301i64;
    l1369 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1370 = s_i32_0;
    ops::i64_store(vm, 0, l1370, 0u32, l1368)?;
    ops::i64_store(vm, 0, l1370, 8u32, l1369)?;
    vm.set_mapped_i32(g_map, 468usize, l1370)?;
    l1371 = 2228302i64;
    l1372 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1373 = s_i32_0;
    ops::i64_store(vm, 0, l1373, 0u32, l1371)?;
    ops::i64_store(vm, 0, l1373, 8u32, l1372)?;
    vm.set_mapped_i32(g_map, 469usize, l1373)?;
    l1374 = 2228303i64;
    l1375 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1376 = s_i32_0;
    ops::i64_store(vm, 0, l1376, 0u32, l1374)?;
    ops::i64_store(vm, 0, l1376, 8u32, l1375)?;
    vm.set_mapped_i32(g_map, 470usize, l1376)?;
    vm.deduct_1(host)?;
    l1377 = 2228304i64;
    l1378 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1379 = s_i32_0;
    ops::i64_store(vm, 0, l1379, 0u32, l1377)?;
    ops::i64_store(vm, 0, l1379, 8u32, l1378)?;
    vm.set_mapped_i32(g_map, 471usize, l1379)?;
    l1380 = 2228305i64;
    l1381 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1382 = s_i32_0;
    ops::i64_store(vm, 0, l1382, 0u32, l1380)?;
    ops::i64_store(vm, 0, l1382, 8u32, l1381)?;
    vm.set_mapped_i32(g_map, 472usize, l1382)?;
    l1383 = 2228306i64;
    l1384 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1385 = s_i32_0;
    ops::i64_store(vm, 0, l1385, 0u32, l1383)?;
    ops::i64_store(vm, 0, l1385, 8u32, l1384)?;
    vm.set_mapped_i32(g_map, 473usize, l1385)?;
    l1386 = 2228307i64;
    l1387 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1388 = s_i32_0;
    ops::i64_store(vm, 0, l1388, 0u32, l1386)?;
    ops::i64_store(vm, 0, l1388, 8u32, l1387)?;
    vm.set_mapped_i32(g_map, 474usize, l1388)?;
    l1389 = 2228308i64;
    l1390 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1391 = s_i32_0;
    ops::i64_store(vm, 0, l1391, 0u32, l1389)?;
    ops::i64_store(vm, 0, l1391, 8u32, l1390)?;
    vm.set_mapped_i32(g_map, 475usize, l1391)?;
    l1392 = 2228309i64;
    l1393 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1394 = s_i32_0;
    ops::i64_store(vm, 0, l1394, 0u32, l1392)?;
    ops::i64_store(vm, 0, l1394, 8u32, l1393)?;
    vm.set_mapped_i32(g_map, 476usize, l1394)?;
    l1395 = 2228310i64;
    l1396 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1397 = s_i32_0;
    ops::i64_store(vm, 0, l1397, 0u32, l1395)?;
    ops::i64_store(vm, 0, l1397, 8u32, l1396)?;
    vm.set_mapped_i32(g_map, 477usize, l1397)?;
    l1398 = 2228311i64;
    l1399 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1400 = s_i32_0;
    ops::i64_store(vm, 0, l1400, 0u32, l1398)?;
    ops::i64_store(vm, 0, l1400, 8u32, l1399)?;
    vm.set_mapped_i32(g_map, 478usize, l1400)?;
    l1401 = 2228312i64;
    l1402 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1403 = s_i32_0;
    ops::i64_store(vm, 0, l1403, 0u32, l1401)?;
    ops::i64_store(vm, 0, l1403, 8u32, l1402)?;
    vm.set_mapped_i32(g_map, 479usize, l1403)?;
    l1404 = 2228313i64;
    l1405 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1406 = s_i32_0;
    ops::i64_store(vm, 0, l1406, 0u32, l1404)?;
    ops::i64_store(vm, 0, l1406, 8u32, l1405)?;
    vm.set_mapped_i32(g_map, 480usize, l1406)?;
    l1407 = 2228314i64;
    l1408 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1409 = s_i32_0;
    ops::i64_store(vm, 0, l1409, 0u32, l1407)?;
    ops::i64_store(vm, 0, l1409, 8u32, l1408)?;
    vm.set_mapped_i32(g_map, 481usize, l1409)?;
    l1410 = 2228315i64;
    l1411 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1412 = s_i32_0;
    ops::i64_store(vm, 0, l1412, 0u32, l1410)?;
    ops::i64_store(vm, 0, l1412, 8u32, l1411)?;
    vm.set_mapped_i32(g_map, 482usize, l1412)?;
    l1413 = 2228316i64;
    l1414 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1415 = s_i32_0;
    ops::i64_store(vm, 0, l1415, 0u32, l1413)?;
    ops::i64_store(vm, 0, l1415, 8u32, l1414)?;
    vm.set_mapped_i32(g_map, 483usize, l1415)?;
    l1416 = 2228317i64;
    l1417 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1418 = s_i32_0;
    ops::i64_store(vm, 0, l1418, 0u32, l1416)?;
    ops::i64_store(vm, 0, l1418, 8u32, l1417)?;
    vm.set_mapped_i32(g_map, 484usize, l1418)?;
    l1419 = 2228318i64;
    l1420 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1421 = s_i32_0;
    ops::i64_store(vm, 0, l1421, 0u32, l1419)?;
    ops::i64_store(vm, 0, l1421, 8u32, l1420)?;
    vm.set_mapped_i32(g_map, 485usize, l1421)?;
    l1422 = 2228319i64;
    l1423 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1424 = s_i32_0;
    ops::i64_store(vm, 0, l1424, 0u32, l1422)?;
    ops::i64_store(vm, 0, l1424, 8u32, l1423)?;
    vm.set_mapped_i32(g_map, 486usize, l1424)?;
    l1425 = 2228320i64;
    l1426 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1427 = s_i32_0;
    ops::i64_store(vm, 0, l1427, 0u32, l1425)?;
    ops::i64_store(vm, 0, l1427, 8u32, l1426)?;
    vm.set_mapped_i32(g_map, 487usize, l1427)?;
    vm.deduct_1(host)?;
    l1428 = 2228321i64;
    l1429 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1430 = s_i32_0;
    ops::i64_store(vm, 0, l1430, 0u32, l1428)?;
    ops::i64_store(vm, 0, l1430, 8u32, l1429)?;
    vm.set_mapped_i32(g_map, 488usize, l1430)?;
    l1431 = 2228322i64;
    l1432 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1433 = s_i32_0;
    ops::i64_store(vm, 0, l1433, 0u32, l1431)?;
    ops::i64_store(vm, 0, l1433, 8u32, l1432)?;
    vm.set_mapped_i32(g_map, 489usize, l1433)?;
    l1434 = 2228323i64;
    l1435 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1436 = s_i32_0;
    ops::i64_store(vm, 0, l1436, 0u32, l1434)?;
    ops::i64_store(vm, 0, l1436, 8u32, l1435)?;
    vm.set_mapped_i32(g_map, 490usize, l1436)?;
    l1437 = 2228324i64;
    l1438 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1439 = s_i32_0;
    ops::i64_store(vm, 0, l1439, 0u32, l1437)?;
    ops::i64_store(vm, 0, l1439, 8u32, l1438)?;
    vm.set_mapped_i32(g_map, 491usize, l1439)?;
    l1440 = 2228325i64;
    l1441 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1442 = s_i32_0;
    ops::i64_store(vm, 0, l1442, 0u32, l1440)?;
    ops::i64_store(vm, 0, l1442, 8u32, l1441)?;
    vm.set_mapped_i32(g_map, 492usize, l1442)?;
    l1443 = 2228326i64;
    l1444 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1445 = s_i32_0;
    ops::i64_store(vm, 0, l1445, 0u32, l1443)?;
    ops::i64_store(vm, 0, l1445, 8u32, l1444)?;
    vm.set_mapped_i32(g_map, 493usize, l1445)?;
    l1446 = 2228327i64;
    l1447 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1448 = s_i32_0;
    ops::i64_store(vm, 0, l1448, 0u32, l1446)?;
    ops::i64_store(vm, 0, l1448, 8u32, l1447)?;
    vm.set_mapped_i32(g_map, 494usize, l1448)?;
    l1449 = 2228328i64;
    l1450 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1451 = s_i32_0;
    ops::i64_store(vm, 0, l1451, 0u32, l1449)?;
    ops::i64_store(vm, 0, l1451, 8u32, l1450)?;
    vm.set_mapped_i32(g_map, 495usize, l1451)?;
    l1452 = 2228329i64;
    l1453 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1454 = s_i32_0;
    ops::i64_store(vm, 0, l1454, 0u32, l1452)?;
    ops::i64_store(vm, 0, l1454, 8u32, l1453)?;
    vm.set_mapped_i32(g_map, 496usize, l1454)?;
    l1455 = 2228330i64;
    l1456 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1457 = s_i32_0;
    ops::i64_store(vm, 0, l1457, 0u32, l1455)?;
    ops::i64_store(vm, 0, l1457, 8u32, l1456)?;
    vm.set_mapped_i32(g_map, 497usize, l1457)?;
    l1458 = 2228331i64;
    l1459 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1460 = s_i32_0;
    ops::i64_store(vm, 0, l1460, 0u32, l1458)?;
    ops::i64_store(vm, 0, l1460, 8u32, l1459)?;
    vm.set_mapped_i32(g_map, 498usize, l1460)?;
    l1461 = 2228332i64;
    l1462 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1463 = s_i32_0;
    ops::i64_store(vm, 0, l1463, 0u32, l1461)?;
    ops::i64_store(vm, 0, l1463, 8u32, l1462)?;
    vm.set_mapped_i32(g_map, 499usize, l1463)?;
    l1464 = 2228333i64;
    l1465 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1466 = s_i32_0;
    ops::i64_store(vm, 0, l1466, 0u32, l1464)?;
    ops::i64_store(vm, 0, l1466, 8u32, l1465)?;
    vm.set_mapped_i32(g_map, 500usize, l1466)?;
    l1467 = 2228334i64;
    l1468 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1469 = s_i32_0;
    ops::i64_store(vm, 0, l1469, 0u32, l1467)?;
    ops::i64_store(vm, 0, l1469, 8u32, l1468)?;
    vm.set_mapped_i32(g_map, 501usize, l1469)?;
    l1470 = 2228335i64;
    l1471 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1472 = s_i32_0;
    ops::i64_store(vm, 0, l1472, 0u32, l1470)?;
    ops::i64_store(vm, 0, l1472, 8u32, l1471)?;
    vm.set_mapped_i32(g_map, 502usize, l1472)?;
    l1473 = 2228336i64;
    l1474 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1475 = s_i32_0;
    ops::i64_store(vm, 0, l1475, 0u32, l1473)?;
    ops::i64_store(vm, 0, l1475, 8u32, l1474)?;
    vm.set_mapped_i32(g_map, 503usize, l1475)?;
    l1476 = 2228337i64;
    l1477 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1478 = s_i32_0;
    ops::i64_store(vm, 0, l1478, 0u32, l1476)?;
    ops::i64_store(vm, 0, l1478, 8u32, l1477)?;
    vm.set_mapped_i32(g_map, 504usize, l1478)?;
    l1479 = 2228338i64;
    vm.deduct_1(host)?;
    l1480 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1481 = s_i32_0;
    ops::i64_store(vm, 0, l1481, 0u32, l1479)?;
    ops::i64_store(vm, 0, l1481, 8u32, l1480)?;
    vm.set_mapped_i32(g_map, 505usize, l1481)?;
    l1482 = 2228339i64;
    l1483 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1484 = s_i32_0;
    ops::i64_store(vm, 0, l1484, 0u32, l1482)?;
    ops::i64_store(vm, 0, l1484, 8u32, l1483)?;
    vm.set_mapped_i32(g_map, 506usize, l1484)?;
    l1485 = 2228340i64;
    l1486 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1487 = s_i32_0;
    ops::i64_store(vm, 0, l1487, 0u32, l1485)?;
    ops::i64_store(vm, 0, l1487, 8u32, l1486)?;
    vm.set_mapped_i32(g_map, 507usize, l1487)?;
    l1488 = 2228341i64;
    l1489 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1490 = s_i32_0;
    ops::i64_store(vm, 0, l1490, 0u32, l1488)?;
    ops::i64_store(vm, 0, l1490, 8u32, l1489)?;
    vm.set_mapped_i32(g_map, 508usize, l1490)?;
    l1491 = 2228342i64;
    l1492 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1493 = s_i32_0;
    ops::i64_store(vm, 0, l1493, 0u32, l1491)?;
    ops::i64_store(vm, 0, l1493, 8u32, l1492)?;
    vm.set_mapped_i32(g_map, 509usize, l1493)?;
    l1494 = 2228343i64;
    l1495 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1496 = s_i32_0;
    ops::i64_store(vm, 0, l1496, 0u32, l1494)?;
    ops::i64_store(vm, 0, l1496, 8u32, l1495)?;
    vm.set_mapped_i32(g_map, 510usize, l1496)?;
    l1497 = 2228344i64;
    l1498 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1499 = s_i32_0;
    ops::i64_store(vm, 0, l1499, 0u32, l1497)?;
    ops::i64_store(vm, 0, l1499, 8u32, l1498)?;
    vm.set_mapped_i32(g_map, 511usize, l1499)?;
    l1500 = 2228345i64;
    l1501 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1502 = s_i32_0;
    ops::i64_store(vm, 0, l1502, 0u32, l1500)?;
    ops::i64_store(vm, 0, l1502, 8u32, l1501)?;
    vm.set_mapped_i32(g_map, 512usize, l1502)?;
    l1503 = 2228346i64;
    l1504 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1505 = s_i32_0;
    ops::i64_store(vm, 0, l1505, 0u32, l1503)?;
    ops::i64_store(vm, 0, l1505, 8u32, l1504)?;
    vm.set_mapped_i32(g_map, 513usize, l1505)?;
    l1506 = 2228347i64;
    l1507 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1508 = s_i32_0;
    ops::i64_store(vm, 0, l1508, 0u32, l1506)?;
    ops::i64_store(vm, 0, l1508, 8u32, l1507)?;
    vm.set_mapped_i32(g_map, 514usize, l1508)?;
    l1509 = 2228348i64;
    l1510 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1511 = s_i32_0;
    ops::i64_store(vm, 0, l1511, 0u32, l1509)?;
    ops::i64_store(vm, 0, l1511, 8u32, l1510)?;
    vm.set_mapped_i32(g_map, 515usize, l1511)?;
    l1512 = 2228349i64;
    l1513 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1514 = s_i32_0;
    ops::i64_store(vm, 0, l1514, 0u32, l1512)?;
    ops::i64_store(vm, 0, l1514, 8u32, l1513)?;
    vm.set_mapped_i32(g_map, 516usize, l1514)?;
    l1515 = 2228350i64;
    l1516 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1517 = s_i32_0;
    ops::i64_store(vm, 0, l1517, 0u32, l1515)?;
    ops::i64_store(vm, 0, l1517, 8u32, l1516)?;
    vm.set_mapped_i32(g_map, 517usize, l1517)?;
    l1518 = 2228351i64;
    l1519 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1520 = s_i32_0;
    ops::i64_store(vm, 0, l1520, 0u32, l1518)?;
    ops::i64_store(vm, 0, l1520, 8u32, l1519)?;
    vm.set_mapped_i32(g_map, 518usize, l1520)?;
    l1521 = 2228352i64;
    l1522 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1523 = s_i32_0;
    ops::i64_store(vm, 0, l1523, 0u32, l1521)?;
    ops::i64_store(vm, 0, l1523, 8u32, l1522)?;
    vm.set_mapped_i32(g_map, 519usize, l1523)?;
    l1524 = 2228353i64;
    l1525 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1526 = s_i32_0;
    ops::i64_store(vm, 0, l1526, 0u32, l1524)?;
    ops::i64_store(vm, 0, l1526, 8u32, l1525)?;
    vm.set_mapped_i32(g_map, 520usize, l1526)?;
    l1527 = 2228354i64;
    l1528 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1529 = s_i32_0;
    ops::i64_store(vm, 0, l1529, 0u32, l1527)?;
    ops::i64_store(vm, 0, l1529, 8u32, l1528)?;
    vm.set_mapped_i32(g_map, 521usize, l1529)?;
    l1530 = 2228355i64;
    vm.deduct_1(host)?;
    l1531 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1532 = s_i32_0;
    ops::i64_store(vm, 0, l1532, 0u32, l1530)?;
    ops::i64_store(vm, 0, l1532, 8u32, l1531)?;
    vm.set_mapped_i32(g_map, 522usize, l1532)?;
    l1533 = 2228356i64;
    l1534 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1535 = s_i32_0;
    ops::i64_store(vm, 0, l1535, 0u32, l1533)?;
    ops::i64_store(vm, 0, l1535, 8u32, l1534)?;
    vm.set_mapped_i32(g_map, 523usize, l1535)?;
    l1536 = 2228357i64;
    l1537 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1538 = s_i32_0;
    ops::i64_store(vm, 0, l1538, 0u32, l1536)?;
    ops::i64_store(vm, 0, l1538, 8u32, l1537)?;
    vm.set_mapped_i32(g_map, 524usize, l1538)?;
    l1539 = 2228358i64;
    l1540 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1541 = s_i32_0;
    ops::i64_store(vm, 0, l1541, 0u32, l1539)?;
    ops::i64_store(vm, 0, l1541, 8u32, l1540)?;
    vm.set_mapped_i32(g_map, 525usize, l1541)?;
    l1542 = 2228359i64;
    l1543 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1544 = s_i32_0;
    ops::i64_store(vm, 0, l1544, 0u32, l1542)?;
    ops::i64_store(vm, 0, l1544, 8u32, l1543)?;
    vm.set_mapped_i32(g_map, 526usize, l1544)?;
    l1545 = 2228360i64;
    l1546 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1547 = s_i32_0;
    ops::i64_store(vm, 0, l1547, 0u32, l1545)?;
    ops::i64_store(vm, 0, l1547, 8u32, l1546)?;
    vm.set_mapped_i32(g_map, 527usize, l1547)?;
    l1548 = 2228361i64;
    l1549 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1550 = s_i32_0;
    ops::i64_store(vm, 0, l1550, 0u32, l1548)?;
    ops::i64_store(vm, 0, l1550, 8u32, l1549)?;
    vm.set_mapped_i32(g_map, 528usize, l1550)?;
    l1551 = 2228362i64;
    l1552 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1553 = s_i32_0;
    ops::i64_store(vm, 0, l1553, 0u32, l1551)?;
    ops::i64_store(vm, 0, l1553, 8u32, l1552)?;
    vm.set_mapped_i32(g_map, 529usize, l1553)?;
    l1554 = 2228363i64;
    l1555 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1556 = s_i32_0;
    ops::i64_store(vm, 0, l1556, 0u32, l1554)?;
    ops::i64_store(vm, 0, l1556, 8u32, l1555)?;
    vm.set_mapped_i32(g_map, 530usize, l1556)?;
    l1557 = 2228364i64;
    l1558 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1559 = s_i32_0;
    ops::i64_store(vm, 0, l1559, 0u32, l1557)?;
    ops::i64_store(vm, 0, l1559, 8u32, l1558)?;
    vm.set_mapped_i32(g_map, 531usize, l1559)?;
    l1560 = 2228365i64;
    l1561 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1562 = s_i32_0;
    ops::i64_store(vm, 0, l1562, 0u32, l1560)?;
    ops::i64_store(vm, 0, l1562, 8u32, l1561)?;
    vm.set_mapped_i32(g_map, 532usize, l1562)?;
    l1563 = 2228366i64;
    l1564 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1565 = s_i32_0;
    ops::i64_store(vm, 0, l1565, 0u32, l1563)?;
    ops::i64_store(vm, 0, l1565, 8u32, l1564)?;
    vm.set_mapped_i32(g_map, 533usize, l1565)?;
    l1566 = 2228367i64;
    l1567 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1568 = s_i32_0;
    ops::i64_store(vm, 0, l1568, 0u32, l1566)?;
    ops::i64_store(vm, 0, l1568, 8u32, l1567)?;
    vm.set_mapped_i32(g_map, 534usize, l1568)?;
    l1569 = 2228368i64;
    l1570 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1571 = s_i32_0;
    ops::i64_store(vm, 0, l1571, 0u32, l1569)?;
    ops::i64_store(vm, 0, l1571, 8u32, l1570)?;
    vm.set_mapped_i32(g_map, 535usize, l1571)?;
    l1572 = 2228369i64;
    l1573 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1574 = s_i32_0;
    ops::i64_store(vm, 0, l1574, 0u32, l1572)?;
    ops::i64_store(vm, 0, l1574, 8u32, l1573)?;
    vm.set_mapped_i32(g_map, 536usize, l1574)?;
    l1575 = 2228370i64;
    l1576 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1577 = s_i32_0;
    ops::i64_store(vm, 0, l1577, 0u32, l1575)?;
    ops::i64_store(vm, 0, l1577, 8u32, l1576)?;
    vm.set_mapped_i32(g_map, 537usize, l1577)?;
    l1578 = 2228371i64;
    l1579 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1580 = s_i32_0;
    ops::i64_store(vm, 0, l1580, 0u32, l1578)?;
    ops::i64_store(vm, 0, l1580, 8u32, l1579)?;
    vm.set_mapped_i32(g_map, 538usize, l1580)?;
    l1581 = 2228372i64;
    l1582 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1583 = s_i32_0;
    ops::i64_store(vm, 0, l1583, 0u32, l1581)?;
    ops::i64_store(vm, 0, l1583, 8u32, l1582)?;
    vm.set_mapped_i32(g_map, 539usize, l1583)?;
    l1584 = 2228373i64;
    l1585 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1586 = s_i32_0;
    ops::i64_store(vm, 0, l1586, 0u32, l1584)?;
    ops::i64_store(vm, 0, l1586, 8u32, l1585)?;
    vm.set_mapped_i32(g_map, 540usize, l1586)?;
    l1587 = 2228374i64;
    l1588 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1589 = s_i32_0;
    ops::i64_store(vm, 0, l1589, 0u32, l1587)?;
    ops::i64_store(vm, 0, l1589, 8u32, l1588)?;
    vm.set_mapped_i32(g_map, 541usize, l1589)?;
    l1590 = 2228375i64;
    l1591 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1592 = s_i32_0;
    ops::i64_store(vm, 0, l1592, 0u32, l1590)?;
    ops::i64_store(vm, 0, l1592, 8u32, l1591)?;
    vm.set_mapped_i32(g_map, 542usize, l1592)?;
    l1593 = 2228376i64;
    l1594 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1595 = s_i32_0;
    ops::i64_store(vm, 0, l1595, 0u32, l1593)?;
    ops::i64_store(vm, 0, l1595, 8u32, l1594)?;
    vm.set_mapped_i32(g_map, 543usize, l1595)?;
    l1596 = 2228377i64;
    l1597 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1598 = s_i32_0;
    ops::i64_store(vm, 0, l1598, 0u32, l1596)?;
    ops::i64_store(vm, 0, l1598, 8u32, l1597)?;
    vm.set_mapped_i32(g_map, 544usize, l1598)?;
    l1599 = 2228378i64;
    l1600 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1601 = s_i32_0;
    ops::i64_store(vm, 0, l1601, 0u32, l1599)?;
    ops::i64_store(vm, 0, l1601, 8u32, l1600)?;
    vm.set_mapped_i32(g_map, 545usize, l1601)?;
    l1602 = 2228379i64;
    l1603 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1604 = s_i32_0;
    ops::i64_store(vm, 0, l1604, 0u32, l1602)?;
    ops::i64_store(vm, 0, l1604, 8u32, l1603)?;
    vm.set_mapped_i32(g_map, 546usize, l1604)?;
    l1605 = 2228380i64;
    l1606 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1607 = s_i32_0;
    ops::i64_store(vm, 0, l1607, 0u32, l1605)?;
    ops::i64_store(vm, 0, l1607, 8u32, l1606)?;
    vm.set_mapped_i32(g_map, 547usize, l1607)?;
    l1608 = 2228381i64;
    l1609 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1610 = s_i32_0;
    ops::i64_store(vm, 0, l1610, 0u32, l1608)?;
    ops::i64_store(vm, 0, l1610, 8u32, l1609)?;
    vm.set_mapped_i32(g_map, 548usize, l1610)?;
    l1611 = 2228382i64;
    l1612 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1613 = s_i32_0;
    ops::i64_store(vm, 0, l1613, 0u32, l1611)?;
    ops::i64_store(vm, 0, l1613, 8u32, l1612)?;
    vm.set_mapped_i32(g_map, 549usize, l1613)?;
    l1614 = 2228383i64;
    l1615 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1616 = s_i32_0;
    ops::i64_store(vm, 0, l1616, 0u32, l1614)?;
    ops::i64_store(vm, 0, l1616, 8u32, l1615)?;
    vm.set_mapped_i32(g_map, 550usize, l1616)?;
    l1617 = 2228384i64;
    l1618 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1619 = s_i32_0;
    ops::i64_store(vm, 0, l1619, 0u32, l1617)?;
    ops::i64_store(vm, 0, l1619, 8u32, l1618)?;
    vm.set_mapped_i32(g_map, 551usize, l1619)?;
    l1620 = 2228385i64;
    l1621 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1622 = s_i32_0;
    ops::i64_store(vm, 0, l1622, 0u32, l1620)?;
    ops::i64_store(vm, 0, l1622, 8u32, l1621)?;
    vm.set_mapped_i32(g_map, 552usize, l1622)?;
    l1623 = 2228386i64;
    l1624 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1625 = s_i32_0;
    ops::i64_store(vm, 0, l1625, 0u32, l1623)?;
    ops::i64_store(vm, 0, l1625, 8u32, l1624)?;
    vm.set_mapped_i32(g_map, 553usize, l1625)?;
    l1626 = 2228387i64;
    l1627 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1628 = s_i32_0;
    ops::i64_store(vm, 0, l1628, 0u32, l1626)?;
    ops::i64_store(vm, 0, l1628, 8u32, l1627)?;
    vm.set_mapped_i32(g_map, 554usize, l1628)?;
    l1629 = 2228388i64;
    l1630 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1631 = s_i32_0;
    ops::i64_store(vm, 0, l1631, 0u32, l1629)?;
    ops::i64_store(vm, 0, l1631, 8u32, l1630)?;
    vm.set_mapped_i32(g_map, 555usize, l1631)?;
    l1632 = 2228389i64;
    l1633 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1634 = s_i32_0;
    ops::i64_store(vm, 0, l1634, 0u32, l1632)?;
    ops::i64_store(vm, 0, l1634, 8u32, l1633)?;
    vm.set_mapped_i32(g_map, 556usize, l1634)?;
    l1635 = 2228390i64;
    l1636 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1637 = s_i32_0;
    ops::i64_store(vm, 0, l1637, 0u32, l1635)?;
    ops::i64_store(vm, 0, l1637, 8u32, l1636)?;
    vm.set_mapped_i32(g_map, 557usize, l1637)?;
    l1638 = 2228391i64;
    l1639 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1640 = s_i32_0;
    ops::i64_store(vm, 0, l1640, 0u32, l1638)?;
    ops::i64_store(vm, 0, l1640, 8u32, l1639)?;
    vm.set_mapped_i32(g_map, 558usize, l1640)?;
    l1641 = 2228392i64;
    l1642 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1643 = s_i32_0;
    ops::i64_store(vm, 0, l1643, 0u32, l1641)?;
    ops::i64_store(vm, 0, l1643, 8u32, l1642)?;
    vm.set_mapped_i32(g_map, 559usize, l1643)?;
    l1644 = 2228393i64;
    l1645 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1646 = s_i32_0;
    ops::i64_store(vm, 0, l1646, 0u32, l1644)?;
    ops::i64_store(vm, 0, l1646, 8u32, l1645)?;
    vm.set_mapped_i32(g_map, 560usize, l1646)?;
    l1647 = 2228394i64;
    l1648 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1649 = s_i32_0;
    ops::i64_store(vm, 0, l1649, 0u32, l1647)?;
    ops::i64_store(vm, 0, l1649, 8u32, l1648)?;
    vm.set_mapped_i32(g_map, 561usize, l1649)?;
    l1650 = 2228395i64;
    l1651 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1652 = s_i32_0;
    ops::i64_store(vm, 0, l1652, 0u32, l1650)?;
    ops::i64_store(vm, 0, l1652, 8u32, l1651)?;
    vm.set_mapped_i32(g_map, 562usize, l1652)?;
    l1653 = 2228396i64;
    l1654 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1655 = s_i32_0;
    ops::i64_store(vm, 0, l1655, 0u32, l1653)?;
    ops::i64_store(vm, 0, l1655, 8u32, l1654)?;
    vm.set_mapped_i32(g_map, 563usize, l1655)?;
    l1656 = 2228397i64;
    l1657 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1658 = s_i32_0;
    ops::i64_store(vm, 0, l1658, 0u32, l1656)?;
    ops::i64_store(vm, 0, l1658, 8u32, l1657)?;
    vm.set_mapped_i32(g_map, 564usize, l1658)?;
    l1659 = 2228398i64;
    l1660 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1661 = s_i32_0;
    ops::i64_store(vm, 0, l1661, 0u32, l1659)?;
    ops::i64_store(vm, 0, l1661, 8u32, l1660)?;
    vm.set_mapped_i32(g_map, 565usize, l1661)?;
    l1662 = 2228399i64;
    l1663 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1664 = s_i32_0;
    ops::i64_store(vm, 0, l1664, 0u32, l1662)?;
    ops::i64_store(vm, 0, l1664, 8u32, l1663)?;
    vm.set_mapped_i32(g_map, 566usize, l1664)?;
    l1665 = 2228400i64;
    l1666 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1667 = s_i32_0;
    ops::i64_store(vm, 0, l1667, 0u32, l1665)?;
    ops::i64_store(vm, 0, l1667, 8u32, l1666)?;
    vm.set_mapped_i32(g_map, 567usize, l1667)?;
    l1668 = 2228401i64;
    l1669 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1670 = s_i32_0;
    ops::i64_store(vm, 0, l1670, 0u32, l1668)?;
    ops::i64_store(vm, 0, l1670, 8u32, l1669)?;
    vm.set_mapped_i32(g_map, 568usize, l1670)?;
    l1671 = 2228402i64;
    l1672 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1673 = s_i32_0;
    ops::i64_store(vm, 0, l1673, 0u32, l1671)?;
    ops::i64_store(vm, 0, l1673, 8u32, l1672)?;
    vm.set_mapped_i32(g_map, 569usize, l1673)?;
    l1674 = 2228403i64;
    l1675 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1676 = s_i32_0;
    ops::i64_store(vm, 0, l1676, 0u32, l1674)?;
    ops::i64_store(vm, 0, l1676, 8u32, l1675)?;
    vm.set_mapped_i32(g_map, 570usize, l1676)?;
    l1677 = 2228404i64;
    l1678 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1679 = s_i32_0;
    ops::i64_store(vm, 0, l1679, 0u32, l1677)?;
    ops::i64_store(vm, 0, l1679, 8u32, l1678)?;
    vm.set_mapped_i32(g_map, 571usize, l1679)?;
    l1680 = 2228405i64;
    l1681 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1682 = s_i32_0;
    ops::i64_store(vm, 0, l1682, 0u32, l1680)?;
    ops::i64_store(vm, 0, l1682, 8u32, l1681)?;
    vm.set_mapped_i32(g_map, 572usize, l1682)?;
    l1683 = 2228406i64;
    l1684 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l1685 = s_i32_0;
    ops::i64_store(vm, 0, l1685, 0u32, l1683)?;
    ops::i64_store(vm, 0, l1685, 8u32, l1684)?;
    vm.set_mapped_i32(g_map, 573usize, l1685)?;
    l1686 = 2228407i64;
    l1687 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1688 = s_i32_0;
    ops::i64_store(vm, 0, l1688, 0u32, l1686)?;
    ops::i64_store(vm, 0, l1688, 8u32, l1687)?;
    vm.set_mapped_i32(g_map, 574usize, l1688)?;
    l1689 = 2228408i64;
    l1690 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1691 = s_i32_0;
    ops::i64_store(vm, 0, l1691, 0u32, l1689)?;
    ops::i64_store(vm, 0, l1691, 8u32, l1690)?;
    vm.set_mapped_i32(g_map, 575usize, l1691)?;
    l1692 = 2228409i64;
    l1693 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1694 = s_i32_0;
    ops::i64_store(vm, 0, l1694, 0u32, l1692)?;
    ops::i64_store(vm, 0, l1694, 8u32, l1693)?;
    vm.set_mapped_i32(g_map, 576usize, l1694)?;
    l1695 = 2228410i64;
    l1696 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1697 = s_i32_0;
    ops::i64_store(vm, 0, l1697, 0u32, l1695)?;
    ops::i64_store(vm, 0, l1697, 8u32, l1696)?;
    vm.set_mapped_i32(g_map, 577usize, l1697)?;
    l1698 = 2228411i64;
    l1699 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1700 = s_i32_0;
    ops::i64_store(vm, 0, l1700, 0u32, l1698)?;
    ops::i64_store(vm, 0, l1700, 8u32, l1699)?;
    vm.set_mapped_i32(g_map, 578usize, l1700)?;
    l1701 = 2228412i64;
    l1702 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1703 = s_i32_0;
    ops::i64_store(vm, 0, l1703, 0u32, l1701)?;
    ops::i64_store(vm, 0, l1703, 8u32, l1702)?;
    vm.set_mapped_i32(g_map, 579usize, l1703)?;
    l1704 = 2228413i64;
    l1705 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1706 = s_i32_0;
    ops::i64_store(vm, 0, l1706, 0u32, l1704)?;
    ops::i64_store(vm, 0, l1706, 8u32, l1705)?;
    vm.set_mapped_i32(g_map, 580usize, l1706)?;
    l1707 = 2228414i64;
    l1708 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1709 = s_i32_0;
    ops::i64_store(vm, 0, l1709, 0u32, l1707)?;
    ops::i64_store(vm, 0, l1709, 8u32, l1708)?;
    vm.set_mapped_i32(g_map, 581usize, l1709)?;
    l1710 = 2228415i64;
    l1711 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1712 = s_i32_0;
    ops::i64_store(vm, 0, l1712, 0u32, l1710)?;
    ops::i64_store(vm, 0, l1712, 8u32, l1711)?;
    vm.set_mapped_i32(g_map, 582usize, l1712)?;
    l1713 = 2228416i64;
    l1714 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1715 = s_i32_0;
    ops::i64_store(vm, 0, l1715, 0u32, l1713)?;
    ops::i64_store(vm, 0, l1715, 8u32, l1714)?;
    vm.set_mapped_i32(g_map, 583usize, l1715)?;
    l1716 = 2228417i64;
    l1717 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1718 = s_i32_0;
    ops::i64_store(vm, 0, l1718, 0u32, l1716)?;
    ops::i64_store(vm, 0, l1718, 8u32, l1717)?;
    vm.set_mapped_i32(g_map, 584usize, l1718)?;
    l1719 = 2228418i64;
    l1720 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1721 = s_i32_0;
    ops::i64_store(vm, 0, l1721, 0u32, l1719)?;
    ops::i64_store(vm, 0, l1721, 8u32, l1720)?;
    vm.set_mapped_i32(g_map, 585usize, l1721)?;
    l1722 = 2228419i64;
    l1723 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1724 = s_i32_0;
    ops::i64_store(vm, 0, l1724, 0u32, l1722)?;
    ops::i64_store(vm, 0, l1724, 8u32, l1723)?;
    vm.set_mapped_i32(g_map, 586usize, l1724)?;
    l1725 = 2228420i64;
    l1726 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1727 = s_i32_0;
    ops::i64_store(vm, 0, l1727, 0u32, l1725)?;
    ops::i64_store(vm, 0, l1727, 8u32, l1726)?;
    vm.set_mapped_i32(g_map, 587usize, l1727)?;
    l1728 = 2228421i64;
    l1729 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1730 = s_i32_0;
    ops::i64_store(vm, 0, l1730, 0u32, l1728)?;
    ops::i64_store(vm, 0, l1730, 8u32, l1729)?;
    vm.set_mapped_i32(g_map, 588usize, l1730)?;
    l1731 = 2228422i64;
    l1732 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1733 = s_i32_0;
    ops::i64_store(vm, 0, l1733, 0u32, l1731)?;
    ops::i64_store(vm, 0, l1733, 8u32, l1732)?;
    vm.set_mapped_i32(g_map, 589usize, l1733)?;
    l1734 = 2228423i64;
    l1735 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1736 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1736, 0u32, l1734)?;
    ops::i64_store(vm, 0, l1736, 8u32, l1735)?;
    vm.set_mapped_i32(g_map, 590usize, l1736)?;
    l1737 = 2228424i64;
    l1738 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1739 = s_i32_0;
    ops::i64_store(vm, 0, l1739, 0u32, l1737)?;
    ops::i64_store(vm, 0, l1739, 8u32, l1738)?;
    vm.set_mapped_i32(g_map, 591usize, l1739)?;
    l1740 = 2228425i64;
    l1741 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1742 = s_i32_0;
    ops::i64_store(vm, 0, l1742, 0u32, l1740)?;
    ops::i64_store(vm, 0, l1742, 8u32, l1741)?;
    vm.set_mapped_i32(g_map, 592usize, l1742)?;
    l1743 = 2228426i64;
    l1744 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1745 = s_i32_0;
    ops::i64_store(vm, 0, l1745, 0u32, l1743)?;
    ops::i64_store(vm, 0, l1745, 8u32, l1744)?;
    vm.set_mapped_i32(g_map, 593usize, l1745)?;
    l1746 = 2228427i64;
    l1747 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1748 = s_i32_0;
    ops::i64_store(vm, 0, l1748, 0u32, l1746)?;
    ops::i64_store(vm, 0, l1748, 8u32, l1747)?;
    vm.set_mapped_i32(g_map, 594usize, l1748)?;
    l1749 = 2228428i64;
    l1750 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1751 = s_i32_0;
    ops::i64_store(vm, 0, l1751, 0u32, l1749)?;
    ops::i64_store(vm, 0, l1751, 8u32, l1750)?;
    vm.set_mapped_i32(g_map, 595usize, l1751)?;
    l1752 = 2228429i64;
    l1753 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1754 = s_i32_0;
    ops::i64_store(vm, 0, l1754, 0u32, l1752)?;
    ops::i64_store(vm, 0, l1754, 8u32, l1753)?;
    vm.set_mapped_i32(g_map, 596usize, l1754)?;
    l1755 = 2228430i64;
    l1756 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1757 = s_i32_0;
    ops::i64_store(vm, 0, l1757, 0u32, l1755)?;
    ops::i64_store(vm, 0, l1757, 8u32, l1756)?;
    vm.set_mapped_i32(g_map, 597usize, l1757)?;
    l1758 = 2228431i64;
    l1759 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1760 = s_i32_0;
    ops::i64_store(vm, 0, l1760, 0u32, l1758)?;
    ops::i64_store(vm, 0, l1760, 8u32, l1759)?;
    vm.set_mapped_i32(g_map, 598usize, l1760)?;
    l1761 = 2228432i64;
    l1762 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1763 = s_i32_0;
    ops::i64_store(vm, 0, l1763, 0u32, l1761)?;
    ops::i64_store(vm, 0, l1763, 8u32, l1762)?;
    vm.set_mapped_i32(g_map, 599usize, l1763)?;
    l1764 = 2228433i64;
    l1765 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1766 = s_i32_0;
    ops::i64_store(vm, 0, l1766, 0u32, l1764)?;
    ops::i64_store(vm, 0, l1766, 8u32, l1765)?;
    vm.set_mapped_i32(g_map, 600usize, l1766)?;
    l1767 = 2228434i64;
    l1768 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1769 = s_i32_0;
    ops::i64_store(vm, 0, l1769, 0u32, l1767)?;
    ops::i64_store(vm, 0, l1769, 8u32, l1768)?;
    vm.set_mapped_i32(g_map, 601usize, l1769)?;
    l1770 = 2228435i64;
    l1771 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1772 = s_i32_0;
    ops::i64_store(vm, 0, l1772, 0u32, l1770)?;
    ops::i64_store(vm, 0, l1772, 8u32, l1771)?;
    vm.set_mapped_i32(g_map, 602usize, l1772)?;
    l1773 = 2228436i64;
    l1774 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1775 = s_i32_0;
    ops::i64_store(vm, 0, l1775, 0u32, l1773)?;
    ops::i64_store(vm, 0, l1775, 8u32, l1774)?;
    vm.set_mapped_i32(g_map, 603usize, l1775)?;
    l1776 = 2228437i64;
    l1777 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1778 = s_i32_0;
    ops::i64_store(vm, 0, l1778, 0u32, l1776)?;
    ops::i64_store(vm, 0, l1778, 8u32, l1777)?;
    vm.set_mapped_i32(g_map, 604usize, l1778)?;
    l1779 = 2228438i64;
    l1780 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1781 = s_i32_0;
    ops::i64_store(vm, 0, l1781, 0u32, l1779)?;
    ops::i64_store(vm, 0, l1781, 8u32, l1780)?;
    vm.set_mapped_i32(g_map, 605usize, l1781)?;
    l1782 = 2228439i64;
    l1783 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1784 = s_i32_0;
    ops::i64_store(vm, 0, l1784, 0u32, l1782)?;
    ops::i64_store(vm, 0, l1784, 8u32, l1783)?;
    vm.set_mapped_i32(g_map, 606usize, l1784)?;
    l1785 = 2228440i64;
    l1786 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1787 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1787, 0u32, l1785)?;
    ops::i64_store(vm, 0, l1787, 8u32, l1786)?;
    vm.set_mapped_i32(g_map, 607usize, l1787)?;
    l1788 = 2228441i64;
    l1789 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1790 = s_i32_0;
    ops::i64_store(vm, 0, l1790, 0u32, l1788)?;
    ops::i64_store(vm, 0, l1790, 8u32, l1789)?;
    vm.set_mapped_i32(g_map, 608usize, l1790)?;
    l1791 = 2228442i64;
    l1792 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1793 = s_i32_0;
    ops::i64_store(vm, 0, l1793, 0u32, l1791)?;
    ops::i64_store(vm, 0, l1793, 8u32, l1792)?;
    vm.set_mapped_i32(g_map, 609usize, l1793)?;
    l1794 = 2228443i64;
    l1795 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1796 = s_i32_0;
    ops::i64_store(vm, 0, l1796, 0u32, l1794)?;
    ops::i64_store(vm, 0, l1796, 8u32, l1795)?;
    vm.set_mapped_i32(g_map, 610usize, l1796)?;
    l1797 = 2228444i64;
    l1798 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1799 = s_i32_0;
    ops::i64_store(vm, 0, l1799, 0u32, l1797)?;
    ops::i64_store(vm, 0, l1799, 8u32, l1798)?;
    vm.set_mapped_i32(g_map, 611usize, l1799)?;
    l1800 = 2228445i64;
    l1801 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1802 = s_i32_0;
    ops::i64_store(vm, 0, l1802, 0u32, l1800)?;
    ops::i64_store(vm, 0, l1802, 8u32, l1801)?;
    vm.set_mapped_i32(g_map, 612usize, l1802)?;
    l1803 = 2228446i64;
    l1804 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1805 = s_i32_0;
    ops::i64_store(vm, 0, l1805, 0u32, l1803)?;
    ops::i64_store(vm, 0, l1805, 8u32, l1804)?;
    vm.set_mapped_i32(g_map, 613usize, l1805)?;
    l1806 = 2228447i64;
    l1807 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1808 = s_i32_0;
    ops::i64_store(vm, 0, l1808, 0u32, l1806)?;
    ops::i64_store(vm, 0, l1808, 8u32, l1807)?;
    vm.set_mapped_i32(g_map, 614usize, l1808)?;
    l1809 = 2228448i64;
    l1810 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1811 = s_i32_0;
    ops::i64_store(vm, 0, l1811, 0u32, l1809)?;
    ops::i64_store(vm, 0, l1811, 8u32, l1810)?;
    vm.set_mapped_i32(g_map, 615usize, l1811)?;
    l1812 = 2228449i64;
    l1813 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1814 = s_i32_0;
    ops::i64_store(vm, 0, l1814, 0u32, l1812)?;
    ops::i64_store(vm, 0, l1814, 8u32, l1813)?;
    vm.set_mapped_i32(g_map, 616usize, l1814)?;
    l1815 = 2228450i64;
    l1816 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1817 = s_i32_0;
    ops::i64_store(vm, 0, l1817, 0u32, l1815)?;
    ops::i64_store(vm, 0, l1817, 8u32, l1816)?;
    vm.set_mapped_i32(g_map, 617usize, l1817)?;
    l1818 = 2228451i64;
    l1819 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1820 = s_i32_0;
    ops::i64_store(vm, 0, l1820, 0u32, l1818)?;
    ops::i64_store(vm, 0, l1820, 8u32, l1819)?;
    vm.set_mapped_i32(g_map, 618usize, l1820)?;
    l1821 = 2228452i64;
    l1822 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1823 = s_i32_0;
    ops::i64_store(vm, 0, l1823, 0u32, l1821)?;
    ops::i64_store(vm, 0, l1823, 8u32, l1822)?;
    vm.set_mapped_i32(g_map, 619usize, l1823)?;
    l1824 = 2228453i64;
    l1825 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1826 = s_i32_0;
    ops::i64_store(vm, 0, l1826, 0u32, l1824)?;
    ops::i64_store(vm, 0, l1826, 8u32, l1825)?;
    vm.set_mapped_i32(g_map, 620usize, l1826)?;
    l1827 = 2228454i64;
    l1828 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1829 = s_i32_0;
    ops::i64_store(vm, 0, l1829, 0u32, l1827)?;
    ops::i64_store(vm, 0, l1829, 8u32, l1828)?;
    vm.set_mapped_i32(g_map, 621usize, l1829)?;
    l1830 = 2228455i64;
    l1831 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1832 = s_i32_0;
    ops::i64_store(vm, 0, l1832, 0u32, l1830)?;
    ops::i64_store(vm, 0, l1832, 8u32, l1831)?;
    vm.set_mapped_i32(g_map, 622usize, l1832)?;
    l1833 = 2228456i64;
    l1834 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1835 = s_i32_0;
    ops::i64_store(vm, 0, l1835, 0u32, l1833)?;
    ops::i64_store(vm, 0, l1835, 8u32, l1834)?;
    vm.set_mapped_i32(g_map, 623usize, l1835)?;
    l1836 = 2228457i64;
    l1837 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1838 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1838, 0u32, l1836)?;
    ops::i64_store(vm, 0, l1838, 8u32, l1837)?;
    vm.set_mapped_i32(g_map, 624usize, l1838)?;
    l1839 = 2228458i64;
    l1840 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1841 = s_i32_0;
    ops::i64_store(vm, 0, l1841, 0u32, l1839)?;
    ops::i64_store(vm, 0, l1841, 8u32, l1840)?;
    vm.set_mapped_i32(g_map, 625usize, l1841)?;
    l1842 = 2228459i64;
    l1843 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1844 = s_i32_0;
    ops::i64_store(vm, 0, l1844, 0u32, l1842)?;
    ops::i64_store(vm, 0, l1844, 8u32, l1843)?;
    vm.set_mapped_i32(g_map, 626usize, l1844)?;
    l1845 = 2228460i64;
    l1846 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1847 = s_i32_0;
    ops::i64_store(vm, 0, l1847, 0u32, l1845)?;
    ops::i64_store(vm, 0, l1847, 8u32, l1846)?;
    vm.set_mapped_i32(g_map, 627usize, l1847)?;
    l1848 = 2228461i64;
    l1849 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1850 = s_i32_0;
    ops::i64_store(vm, 0, l1850, 0u32, l1848)?;
    ops::i64_store(vm, 0, l1850, 8u32, l1849)?;
    vm.set_mapped_i32(g_map, 628usize, l1850)?;
    l1851 = 2228462i64;
    l1852 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1853 = s_i32_0;
    ops::i64_store(vm, 0, l1853, 0u32, l1851)?;
    ops::i64_store(vm, 0, l1853, 8u32, l1852)?;
    vm.set_mapped_i32(g_map, 629usize, l1853)?;
    l1854 = 2228463i64;
    l1855 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1856 = s_i32_0;
    ops::i64_store(vm, 0, l1856, 0u32, l1854)?;
    ops::i64_store(vm, 0, l1856, 8u32, l1855)?;
    vm.set_mapped_i32(g_map, 630usize, l1856)?;
    l1857 = 2228464i64;
    l1858 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1859 = s_i32_0;
    ops::i64_store(vm, 0, l1859, 0u32, l1857)?;
    ops::i64_store(vm, 0, l1859, 8u32, l1858)?;
    vm.set_mapped_i32(g_map, 631usize, l1859)?;
    l1860 = 2228465i64;
    l1861 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1862 = s_i32_0;
    ops::i64_store(vm, 0, l1862, 0u32, l1860)?;
    ops::i64_store(vm, 0, l1862, 8u32, l1861)?;
    vm.set_mapped_i32(g_map, 632usize, l1862)?;
    l1863 = 2228466i64;
    l1864 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1865 = s_i32_0;
    ops::i64_store(vm, 0, l1865, 0u32, l1863)?;
    ops::i64_store(vm, 0, l1865, 8u32, l1864)?;
    vm.set_mapped_i32(g_map, 633usize, l1865)?;
    l1866 = 2228467i64;
    l1867 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1868 = s_i32_0;
    ops::i64_store(vm, 0, l1868, 0u32, l1866)?;
    ops::i64_store(vm, 0, l1868, 8u32, l1867)?;
    vm.set_mapped_i32(g_map, 634usize, l1868)?;
    l1869 = 2228468i64;
    l1870 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1871 = s_i32_0;
    ops::i64_store(vm, 0, l1871, 0u32, l1869)?;
    ops::i64_store(vm, 0, l1871, 8u32, l1870)?;
    vm.set_mapped_i32(g_map, 635usize, l1871)?;
    l1872 = 2228469i64;
    l1873 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1874 = s_i32_0;
    ops::i64_store(vm, 0, l1874, 0u32, l1872)?;
    ops::i64_store(vm, 0, l1874, 8u32, l1873)?;
    vm.set_mapped_i32(g_map, 636usize, l1874)?;
    l1875 = 2228470i64;
    l1876 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1877 = s_i32_0;
    ops::i64_store(vm, 0, l1877, 0u32, l1875)?;
    ops::i64_store(vm, 0, l1877, 8u32, l1876)?;
    vm.set_mapped_i32(g_map, 637usize, l1877)?;
    l1878 = 2228471i64;
    l1879 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1880 = s_i32_0;
    ops::i64_store(vm, 0, l1880, 0u32, l1878)?;
    ops::i64_store(vm, 0, l1880, 8u32, l1879)?;
    vm.set_mapped_i32(g_map, 638usize, l1880)?;
    l1881 = 2228472i64;
    l1882 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1883 = s_i32_0;
    ops::i64_store(vm, 0, l1883, 0u32, l1881)?;
    ops::i64_store(vm, 0, l1883, 8u32, l1882)?;
    vm.set_mapped_i32(g_map, 639usize, l1883)?;
    l1884 = 2228473i64;
    l1885 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1886 = s_i32_0;
    ops::i64_store(vm, 0, l1886, 0u32, l1884)?;
    ops::i64_store(vm, 0, l1886, 8u32, l1885)?;
    vm.set_mapped_i32(g_map, 640usize, l1886)?;
    l1887 = 2228474i64;
    l1888 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1889 = s_i32_0;
    ops::i64_store(vm, 0, l1889, 0u32, l1887)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1889, 8u32, l1888)?;
    vm.set_mapped_i32(g_map, 641usize, l1889)?;
    l1890 = 2228475i64;
    l1891 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1892 = s_i32_0;
    ops::i64_store(vm, 0, l1892, 0u32, l1890)?;
    ops::i64_store(vm, 0, l1892, 8u32, l1891)?;
    vm.set_mapped_i32(g_map, 642usize, l1892)?;
    l1893 = 2228476i64;
    l1894 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1895 = s_i32_0;
    ops::i64_store(vm, 0, l1895, 0u32, l1893)?;
    ops::i64_store(vm, 0, l1895, 8u32, l1894)?;
    vm.set_mapped_i32(g_map, 643usize, l1895)?;
    l1896 = 2228477i64;
    l1897 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1898 = s_i32_0;
    ops::i64_store(vm, 0, l1898, 0u32, l1896)?;
    ops::i64_store(vm, 0, l1898, 8u32, l1897)?;
    vm.set_mapped_i32(g_map, 644usize, l1898)?;
    l1899 = 2228478i64;
    l1900 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1901 = s_i32_0;
    ops::i64_store(vm, 0, l1901, 0u32, l1899)?;
    ops::i64_store(vm, 0, l1901, 8u32, l1900)?;
    vm.set_mapped_i32(g_map, 645usize, l1901)?;
    l1902 = 2228479i64;
    l1903 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1904 = s_i32_0;
    ops::i64_store(vm, 0, l1904, 0u32, l1902)?;
    ops::i64_store(vm, 0, l1904, 8u32, l1903)?;
    vm.set_mapped_i32(g_map, 646usize, l1904)?;
    l1905 = 2228480i64;
    l1906 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1907 = s_i32_0;
    ops::i64_store(vm, 0, l1907, 0u32, l1905)?;
    ops::i64_store(vm, 0, l1907, 8u32, l1906)?;
    vm.set_mapped_i32(g_map, 647usize, l1907)?;
    l1908 = 2228481i64;
    l1909 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1910 = s_i32_0;
    ops::i64_store(vm, 0, l1910, 0u32, l1908)?;
    ops::i64_store(vm, 0, l1910, 8u32, l1909)?;
    vm.set_mapped_i32(g_map, 648usize, l1910)?;
    l1911 = 2228482i64;
    l1912 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1913 = s_i32_0;
    ops::i64_store(vm, 0, l1913, 0u32, l1911)?;
    ops::i64_store(vm, 0, l1913, 8u32, l1912)?;
    vm.set_mapped_i32(g_map, 649usize, l1913)?;
    l1914 = 2228483i64;
    l1915 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1916 = s_i32_0;
    ops::i64_store(vm, 0, l1916, 0u32, l1914)?;
    ops::i64_store(vm, 0, l1916, 8u32, l1915)?;
    vm.set_mapped_i32(g_map, 650usize, l1916)?;
    l1917 = 2228484i64;
    l1918 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1919 = s_i32_0;
    ops::i64_store(vm, 0, l1919, 0u32, l1917)?;
    ops::i64_store(vm, 0, l1919, 8u32, l1918)?;
    vm.set_mapped_i32(g_map, 651usize, l1919)?;
    l1920 = 2228485i64;
    l1921 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1922 = s_i32_0;
    ops::i64_store(vm, 0, l1922, 0u32, l1920)?;
    ops::i64_store(vm, 0, l1922, 8u32, l1921)?;
    vm.set_mapped_i32(g_map, 652usize, l1922)?;
    l1923 = 2228486i64;
    l1924 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1925 = s_i32_0;
    ops::i64_store(vm, 0, l1925, 0u32, l1923)?;
    ops::i64_store(vm, 0, l1925, 8u32, l1924)?;
    vm.set_mapped_i32(g_map, 653usize, l1925)?;
    l1926 = 2228487i64;
    l1927 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1928 = s_i32_0;
    ops::i64_store(vm, 0, l1928, 0u32, l1926)?;
    ops::i64_store(vm, 0, l1928, 8u32, l1927)?;
    vm.set_mapped_i32(g_map, 654usize, l1928)?;
    l1929 = 2228488i64;
    l1930 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1931 = s_i32_0;
    ops::i64_store(vm, 0, l1931, 0u32, l1929)?;
    ops::i64_store(vm, 0, l1931, 8u32, l1930)?;
    vm.set_mapped_i32(g_map, 655usize, l1931)?;
    l1932 = 2228489i64;
    l1933 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1934 = s_i32_0;
    ops::i64_store(vm, 0, l1934, 0u32, l1932)?;
    ops::i64_store(vm, 0, l1934, 8u32, l1933)?;
    vm.set_mapped_i32(g_map, 656usize, l1934)?;
    l1935 = 2228490i64;
    l1936 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1937 = s_i32_0;
    ops::i64_store(vm, 0, l1937, 0u32, l1935)?;
    ops::i64_store(vm, 0, l1937, 8u32, l1936)?;
    vm.set_mapped_i32(g_map, 657usize, l1937)?;
    l1938 = 2228491i64;
    l1939 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1940 = s_i32_0;
    ops::i64_store(vm, 0, l1940, 0u32, l1938)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1940, 8u32, l1939)?;
    vm.set_mapped_i32(g_map, 658usize, l1940)?;
    l1941 = 2228492i64;
    l1942 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1943 = s_i32_0;
    ops::i64_store(vm, 0, l1943, 0u32, l1941)?;
    ops::i64_store(vm, 0, l1943, 8u32, l1942)?;
    vm.set_mapped_i32(g_map, 659usize, l1943)?;
    l1944 = 2228493i64;
    l1945 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1946 = s_i32_0;
    ops::i64_store(vm, 0, l1946, 0u32, l1944)?;
    ops::i64_store(vm, 0, l1946, 8u32, l1945)?;
    vm.set_mapped_i32(g_map, 660usize, l1946)?;
    l1947 = 2228494i64;
    l1948 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1949 = s_i32_0;
    ops::i64_store(vm, 0, l1949, 0u32, l1947)?;
    ops::i64_store(vm, 0, l1949, 8u32, l1948)?;
    vm.set_mapped_i32(g_map, 661usize, l1949)?;
    l1950 = 2228495i64;
    l1951 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1952 = s_i32_0;
    ops::i64_store(vm, 0, l1952, 0u32, l1950)?;
    ops::i64_store(vm, 0, l1952, 8u32, l1951)?;
    vm.set_mapped_i32(g_map, 662usize, l1952)?;
    l1953 = 2228496i64;
    l1954 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1955 = s_i32_0;
    ops::i64_store(vm, 0, l1955, 0u32, l1953)?;
    ops::i64_store(vm, 0, l1955, 8u32, l1954)?;
    vm.set_mapped_i32(g_map, 663usize, l1955)?;
    l1956 = 2228497i64;
    l1957 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1958 = s_i32_0;
    ops::i64_store(vm, 0, l1958, 0u32, l1956)?;
    ops::i64_store(vm, 0, l1958, 8u32, l1957)?;
    vm.set_mapped_i32(g_map, 664usize, l1958)?;
    l1959 = 2228498i64;
    l1960 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1961 = s_i32_0;
    ops::i64_store(vm, 0, l1961, 0u32, l1959)?;
    ops::i64_store(vm, 0, l1961, 8u32, l1960)?;
    vm.set_mapped_i32(g_map, 665usize, l1961)?;
    l1962 = 2228499i64;
    l1963 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1964 = s_i32_0;
    ops::i64_store(vm, 0, l1964, 0u32, l1962)?;
    ops::i64_store(vm, 0, l1964, 8u32, l1963)?;
    vm.set_mapped_i32(g_map, 666usize, l1964)?;
    l1965 = 2228500i64;
    l1966 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1967 = s_i32_0;
    ops::i64_store(vm, 0, l1967, 0u32, l1965)?;
    ops::i64_store(vm, 0, l1967, 8u32, l1966)?;
    vm.set_mapped_i32(g_map, 667usize, l1967)?;
    l1968 = 2228501i64;
    l1969 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1970 = s_i32_0;
    ops::i64_store(vm, 0, l1970, 0u32, l1968)?;
    ops::i64_store(vm, 0, l1970, 8u32, l1969)?;
    vm.set_mapped_i32(g_map, 668usize, l1970)?;
    l1971 = 2228502i64;
    l1972 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1973 = s_i32_0;
    ops::i64_store(vm, 0, l1973, 0u32, l1971)?;
    ops::i64_store(vm, 0, l1973, 8u32, l1972)?;
    vm.set_mapped_i32(g_map, 669usize, l1973)?;
    l1974 = 2228503i64;
    l1975 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1976 = s_i32_0;
    ops::i64_store(vm, 0, l1976, 0u32, l1974)?;
    ops::i64_store(vm, 0, l1976, 8u32, l1975)?;
    vm.set_mapped_i32(g_map, 670usize, l1976)?;
    l1977 = 2228504i64;
    l1978 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1979 = s_i32_0;
    ops::i64_store(vm, 0, l1979, 0u32, l1977)?;
    ops::i64_store(vm, 0, l1979, 8u32, l1978)?;
    vm.set_mapped_i32(g_map, 671usize, l1979)?;
    l1980 = 2228505i64;
    l1981 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1982 = s_i32_0;
    ops::i64_store(vm, 0, l1982, 0u32, l1980)?;
    ops::i64_store(vm, 0, l1982, 8u32, l1981)?;
    vm.set_mapped_i32(g_map, 672usize, l1982)?;
    l1983 = 2228506i64;
    l1984 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1985 = s_i32_0;
    ops::i64_store(vm, 0, l1985, 0u32, l1983)?;
    ops::i64_store(vm, 0, l1985, 8u32, l1984)?;
    vm.set_mapped_i32(g_map, 673usize, l1985)?;
    l1986 = 2228507i64;
    l1987 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1988 = s_i32_0;
    ops::i64_store(vm, 0, l1988, 0u32, l1986)?;
    ops::i64_store(vm, 0, l1988, 8u32, l1987)?;
    vm.set_mapped_i32(g_map, 674usize, l1988)?;
    l1989 = 2228508i64;
    l1990 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1991 = s_i32_0;
    ops::i64_store(vm, 0, l1991, 0u32, l1989)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1991, 8u32, l1990)?;
    vm.set_mapped_i32(g_map, 675usize, l1991)?;
    l1992 = 2228509i64;
    l1993 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1994 = s_i32_0;
    ops::i64_store(vm, 0, l1994, 0u32, l1992)?;
    ops::i64_store(vm, 0, l1994, 8u32, l1993)?;
    vm.set_mapped_i32(g_map, 676usize, l1994)?;
    l1995 = 2228510i64;
    l1996 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1997 = s_i32_0;
    ops::i64_store(vm, 0, l1997, 0u32, l1995)?;
    ops::i64_store(vm, 0, l1997, 8u32, l1996)?;
    vm.set_mapped_i32(g_map, 677usize, l1997)?;
    l1998 = 2228511i64;
    l1999 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2000 = s_i32_0;
    ops::i64_store(vm, 0, l2000, 0u32, l1998)?;
    ops::i64_store(vm, 0, l2000, 8u32, l1999)?;
    vm.set_mapped_i32(g_map, 678usize, l2000)?;
    l2001 = 2228512i64;
    l2002 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2003 = s_i32_0;
    ops::i64_store(vm, 0, l2003, 0u32, l2001)?;
    ops::i64_store(vm, 0, l2003, 8u32, l2002)?;
    vm.set_mapped_i32(g_map, 679usize, l2003)?;
    l2004 = 2228513i64;
    l2005 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2006 = s_i32_0;
    ops::i64_store(vm, 0, l2006, 0u32, l2004)?;
    ops::i64_store(vm, 0, l2006, 8u32, l2005)?;
    vm.set_mapped_i32(g_map, 680usize, l2006)?;
    l2007 = 2228514i64;
    l2008 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2009 = s_i32_0;
    ops::i64_store(vm, 0, l2009, 0u32, l2007)?;
    ops::i64_store(vm, 0, l2009, 8u32, l2008)?;
    vm.set_mapped_i32(g_map, 681usize, l2009)?;
    l2010 = 2228515i64;
    l2011 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2012 = s_i32_0;
    ops::i64_store(vm, 0, l2012, 0u32, l2010)?;
    ops::i64_store(vm, 0, l2012, 8u32, l2011)?;
    vm.set_mapped_i32(g_map, 682usize, l2012)?;
    l2013 = 2228516i64;
    l2014 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2015 = s_i32_0;
    ops::i64_store(vm, 0, l2015, 0u32, l2013)?;
    ops::i64_store(vm, 0, l2015, 8u32, l2014)?;
    vm.set_mapped_i32(g_map, 683usize, l2015)?;
    l2016 = 2228517i64;
    l2017 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2018 = s_i32_0;
    ops::i64_store(vm, 0, l2018, 0u32, l2016)?;
    ops::i64_store(vm, 0, l2018, 8u32, l2017)?;
    vm.set_mapped_i32(g_map, 684usize, l2018)?;
    l2019 = 2228518i64;
    l2020 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2021 = s_i32_0;
    ops::i64_store(vm, 0, l2021, 0u32, l2019)?;
    ops::i64_store(vm, 0, l2021, 8u32, l2020)?;
    vm.set_mapped_i32(g_map, 685usize, l2021)?;
    l2022 = 2228519i64;
    l2023 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2024 = s_i32_0;
    ops::i64_store(vm, 0, l2024, 0u32, l2022)?;
    ops::i64_store(vm, 0, l2024, 8u32, l2023)?;
    vm.set_mapped_i32(g_map, 686usize, l2024)?;
    l2025 = 2228520i64;
    l2026 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2027 = s_i32_0;
    ops::i64_store(vm, 0, l2027, 0u32, l2025)?;
    ops::i64_store(vm, 0, l2027, 8u32, l2026)?;
    vm.set_mapped_i32(g_map, 687usize, l2027)?;
    l2028 = 2228521i64;
    l2029 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2030 = s_i32_0;
    ops::i64_store(vm, 0, l2030, 0u32, l2028)?;
    ops::i64_store(vm, 0, l2030, 8u32, l2029)?;
    vm.set_mapped_i32(g_map, 688usize, l2030)?;
    l2031 = 2228522i64;
    l2032 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2033 = s_i32_0;
    ops::i64_store(vm, 0, l2033, 0u32, l2031)?;
    ops::i64_store(vm, 0, l2033, 8u32, l2032)?;
    vm.set_mapped_i32(g_map, 689usize, l2033)?;
    l2034 = 2228523i64;
    l2035 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2036 = s_i32_0;
    ops::i64_store(vm, 0, l2036, 0u32, l2034)?;
    ops::i64_store(vm, 0, l2036, 8u32, l2035)?;
    vm.set_mapped_i32(g_map, 690usize, l2036)?;
    l2037 = 2228524i64;
    l2038 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2039 = s_i32_0;
    ops::i64_store(vm, 0, l2039, 0u32, l2037)?;
    ops::i64_store(vm, 0, l2039, 8u32, l2038)?;
    vm.set_mapped_i32(g_map, 691usize, l2039)?;
    l2040 = 2228525i64;
    l2041 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2042 = s_i32_0;
    ops::i64_store(vm, 0, l2042, 0u32, l2040)?;
    ops::i64_store(vm, 0, l2042, 8u32, l2041)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 692usize, l2042)?;
    l2043 = 2228526i64;
    l2044 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2045 = s_i32_0;
    ops::i64_store(vm, 0, l2045, 0u32, l2043)?;
    ops::i64_store(vm, 0, l2045, 8u32, l2044)?;
    vm.set_mapped_i32(g_map, 693usize, l2045)?;
    l2046 = 2228527i64;
    l2047 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2048 = s_i32_0;
    ops::i64_store(vm, 0, l2048, 0u32, l2046)?;
    ops::i64_store(vm, 0, l2048, 8u32, l2047)?;
    vm.set_mapped_i32(g_map, 694usize, l2048)?;
    l2049 = 2228528i64;
    l2050 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2051 = s_i32_0;
    ops::i64_store(vm, 0, l2051, 0u32, l2049)?;
    ops::i64_store(vm, 0, l2051, 8u32, l2050)?;
    vm.set_mapped_i32(g_map, 695usize, l2051)?;
    l2052 = 2228529i64;
    l2053 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2054 = s_i32_0;
    ops::i64_store(vm, 0, l2054, 0u32, l2052)?;
    ops::i64_store(vm, 0, l2054, 8u32, l2053)?;
    vm.set_mapped_i32(g_map, 696usize, l2054)?;
    l2055 = 2228530i64;
    l2056 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2057 = s_i32_0;
    ops::i64_store(vm, 0, l2057, 0u32, l2055)?;
    ops::i64_store(vm, 0, l2057, 8u32, l2056)?;
    vm.set_mapped_i32(g_map, 697usize, l2057)?;
    l2058 = 2228531i64;
    l2059 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2060 = s_i32_0;
    ops::i64_store(vm, 0, l2060, 0u32, l2058)?;
    ops::i64_store(vm, 0, l2060, 8u32, l2059)?;
    vm.set_mapped_i32(g_map, 698usize, l2060)?;
    l2061 = 2228532i64;
    l2062 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2063 = s_i32_0;
    ops::i64_store(vm, 0, l2063, 0u32, l2061)?;
    ops::i64_store(vm, 0, l2063, 8u32, l2062)?;
    vm.set_mapped_i32(g_map, 699usize, l2063)?;
    l2064 = 2228533i64;
    l2065 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2066 = s_i32_0;
    ops::i64_store(vm, 0, l2066, 0u32, l2064)?;
    ops::i64_store(vm, 0, l2066, 8u32, l2065)?;
    vm.set_mapped_i32(g_map, 700usize, l2066)?;
    l2067 = 2228534i64;
    l2068 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2069 = s_i32_0;
    ops::i64_store(vm, 0, l2069, 0u32, l2067)?;
    ops::i64_store(vm, 0, l2069, 8u32, l2068)?;
    vm.set_mapped_i32(g_map, 701usize, l2069)?;
    l2070 = 2228535i64;
    l2071 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2072 = s_i32_0;
    ops::i64_store(vm, 0, l2072, 0u32, l2070)?;
    ops::i64_store(vm, 0, l2072, 8u32, l2071)?;
    vm.set_mapped_i32(g_map, 702usize, l2072)?;
    l2073 = 2228536i64;
    l2074 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2075 = s_i32_0;
    ops::i64_store(vm, 0, l2075, 0u32, l2073)?;
    ops::i64_store(vm, 0, l2075, 8u32, l2074)?;
    vm.set_mapped_i32(g_map, 703usize, l2075)?;
    l2076 = 2228537i64;
    l2077 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2078 = s_i32_0;
    ops::i64_store(vm, 0, l2078, 0u32, l2076)?;
    ops::i64_store(vm, 0, l2078, 8u32, l2077)?;
    vm.set_mapped_i32(g_map, 704usize, l2078)?;
    l2079 = 2228538i64;
    l2080 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2081 = s_i32_0;
    ops::i64_store(vm, 0, l2081, 0u32, l2079)?;
    ops::i64_store(vm, 0, l2081, 8u32, l2080)?;
    vm.set_mapped_i32(g_map, 705usize, l2081)?;
    l2082 = 2228539i64;
    l2083 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2084 = s_i32_0;
    ops::i64_store(vm, 0, l2084, 0u32, l2082)?;
    ops::i64_store(vm, 0, l2084, 8u32, l2083)?;
    vm.set_mapped_i32(g_map, 706usize, l2084)?;
    l2085 = 2228540i64;
    l2086 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2087 = s_i32_0;
    ops::i64_store(vm, 0, l2087, 0u32, l2085)?;
    ops::i64_store(vm, 0, l2087, 8u32, l2086)?;
    vm.set_mapped_i32(g_map, 707usize, l2087)?;
    l2088 = 2228541i64;
    l2089 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2090 = s_i32_0;
    ops::i64_store(vm, 0, l2090, 0u32, l2088)?;
    ops::i64_store(vm, 0, l2090, 8u32, l2089)?;
    vm.set_mapped_i32(g_map, 708usize, l2090)?;
    l2091 = 2228542i64;
    l2092 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2093 = s_i32_0;
    ops::i64_store(vm, 0, l2093, 0u32, l2091)?;
    ops::i64_store(vm, 0, l2093, 8u32, l2092)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 709usize, l2093)?;
    l2094 = 2228543i64;
    l2095 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2096 = s_i32_0;
    ops::i64_store(vm, 0, l2096, 0u32, l2094)?;
    ops::i64_store(vm, 0, l2096, 8u32, l2095)?;
    vm.set_mapped_i32(g_map, 710usize, l2096)?;
    l2097 = 2228544i64;
    l2098 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2099 = s_i32_0;
    ops::i64_store(vm, 0, l2099, 0u32, l2097)?;
    ops::i64_store(vm, 0, l2099, 8u32, l2098)?;
    vm.set_mapped_i32(g_map, 711usize, l2099)?;
    l2100 = 2228545i64;
    l2101 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2102 = s_i32_0;
    ops::i64_store(vm, 0, l2102, 0u32, l2100)?;
    ops::i64_store(vm, 0, l2102, 8u32, l2101)?;
    vm.set_mapped_i32(g_map, 712usize, l2102)?;
    l2103 = 2228546i64;
    l2104 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2105 = s_i32_0;
    ops::i64_store(vm, 0, l2105, 0u32, l2103)?;
    ops::i64_store(vm, 0, l2105, 8u32, l2104)?;
    vm.set_mapped_i32(g_map, 713usize, l2105)?;
    l2106 = 2228547i64;
    l2107 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2108 = s_i32_0;
    ops::i64_store(vm, 0, l2108, 0u32, l2106)?;
    ops::i64_store(vm, 0, l2108, 8u32, l2107)?;
    vm.set_mapped_i32(g_map, 714usize, l2108)?;
    l2109 = 2228548i64;
    l2110 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2111 = s_i32_0;
    ops::i64_store(vm, 0, l2111, 0u32, l2109)?;
    ops::i64_store(vm, 0, l2111, 8u32, l2110)?;
    vm.set_mapped_i32(g_map, 715usize, l2111)?;
    l2112 = 2228549i64;
    l2113 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2114 = s_i32_0;
    ops::i64_store(vm, 0, l2114, 0u32, l2112)?;
    ops::i64_store(vm, 0, l2114, 8u32, l2113)?;
    vm.set_mapped_i32(g_map, 716usize, l2114)?;
    l2115 = 2228550i64;
    l2116 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2117 = s_i32_0;
    ops::i64_store(vm, 0, l2117, 0u32, l2115)?;
    ops::i64_store(vm, 0, l2117, 8u32, l2116)?;
    vm.set_mapped_i32(g_map, 717usize, l2117)?;
    l2118 = 2228551i64;
    l2119 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2120 = s_i32_0;
    ops::i64_store(vm, 0, l2120, 0u32, l2118)?;
    ops::i64_store(vm, 0, l2120, 8u32, l2119)?;
    vm.set_mapped_i32(g_map, 718usize, l2120)?;
    l2121 = 2228552i64;
    l2122 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2123 = s_i32_0;
    ops::i64_store(vm, 0, l2123, 0u32, l2121)?;
    ops::i64_store(vm, 0, l2123, 8u32, l2122)?;
    vm.set_mapped_i32(g_map, 719usize, l2123)?;
    l2124 = 2228553i64;
    l2125 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2126 = s_i32_0;
    ops::i64_store(vm, 0, l2126, 0u32, l2124)?;
    ops::i64_store(vm, 0, l2126, 8u32, l2125)?;
    vm.set_mapped_i32(g_map, 720usize, l2126)?;
    l2127 = 2228554i64;
    l2128 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2129 = s_i32_0;
    ops::i64_store(vm, 0, l2129, 0u32, l2127)?;
    ops::i64_store(vm, 0, l2129, 8u32, l2128)?;
    vm.set_mapped_i32(g_map, 721usize, l2129)?;
    l2130 = 2228555i64;
    l2131 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2132 = s_i32_0;
    ops::i64_store(vm, 0, l2132, 0u32, l2130)?;
    ops::i64_store(vm, 0, l2132, 8u32, l2131)?;
    vm.set_mapped_i32(g_map, 722usize, l2132)?;
    l2133 = 2228556i64;
    l2134 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2135 = s_i32_0;
    ops::i64_store(vm, 0, l2135, 0u32, l2133)?;
    ops::i64_store(vm, 0, l2135, 8u32, l2134)?;
    vm.set_mapped_i32(g_map, 723usize, l2135)?;
    l2136 = 2228557i64;
    l2137 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2138 = s_i32_0;
    ops::i64_store(vm, 0, l2138, 0u32, l2136)?;
    ops::i64_store(vm, 0, l2138, 8u32, l2137)?;
    vm.set_mapped_i32(g_map, 724usize, l2138)?;
    l2139 = 2228558i64;
    l2140 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2141 = s_i32_0;
    ops::i64_store(vm, 0, l2141, 0u32, l2139)?;
    ops::i64_store(vm, 0, l2141, 8u32, l2140)?;
    vm.set_mapped_i32(g_map, 725usize, l2141)?;
    l2142 = 2228559i64;
    l2143 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2144 = s_i32_0;
    ops::i64_store(vm, 0, l2144, 0u32, l2142)?;
    ops::i64_store(vm, 0, l2144, 8u32, l2143)?;
    vm.set_mapped_i32(g_map, 726usize, l2144)?;
    vm.deduct_1(host)?;
    l2145 = 2228560i64;
    l2146 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2147 = s_i32_0;
    ops::i64_store(vm, 0, l2147, 0u32, l2145)?;
    ops::i64_store(vm, 0, l2147, 8u32, l2146)?;
    vm.set_mapped_i32(g_map, 727usize, l2147)?;
    l2148 = 2228561i64;
    l2149 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2150 = s_i32_0;
    ops::i64_store(vm, 0, l2150, 0u32, l2148)?;
    ops::i64_store(vm, 0, l2150, 8u32, l2149)?;
    vm.set_mapped_i32(g_map, 728usize, l2150)?;
    l2151 = 2228562i64;
    l2152 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2153 = s_i32_0;
    ops::i64_store(vm, 0, l2153, 0u32, l2151)?;
    ops::i64_store(vm, 0, l2153, 8u32, l2152)?;
    vm.set_mapped_i32(g_map, 729usize, l2153)?;
    l2154 = 2228563i64;
    l2155 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2156 = s_i32_0;
    ops::i64_store(vm, 0, l2156, 0u32, l2154)?;
    ops::i64_store(vm, 0, l2156, 8u32, l2155)?;
    vm.set_mapped_i32(g_map, 730usize, l2156)?;
    l2157 = 2228564i64;
    l2158 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2159 = s_i32_0;
    ops::i64_store(vm, 0, l2159, 0u32, l2157)?;
    ops::i64_store(vm, 0, l2159, 8u32, l2158)?;
    vm.set_mapped_i32(g_map, 731usize, l2159)?;
    l2160 = 2228565i64;
    l2161 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2162 = s_i32_0;
    ops::i64_store(vm, 0, l2162, 0u32, l2160)?;
    ops::i64_store(vm, 0, l2162, 8u32, l2161)?;
    vm.set_mapped_i32(g_map, 732usize, l2162)?;
    l2163 = 2228566i64;
    l2164 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2165 = s_i32_0;
    ops::i64_store(vm, 0, l2165, 0u32, l2163)?;
    ops::i64_store(vm, 0, l2165, 8u32, l2164)?;
    vm.set_mapped_i32(g_map, 733usize, l2165)?;
    l2166 = 2228567i64;
    l2167 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2168 = s_i32_0;
    ops::i64_store(vm, 0, l2168, 0u32, l2166)?;
    ops::i64_store(vm, 0, l2168, 8u32, l2167)?;
    vm.set_mapped_i32(g_map, 734usize, l2168)?;
    l2169 = 2228568i64;
    l2170 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2171 = s_i32_0;
    ops::i64_store(vm, 0, l2171, 0u32, l2169)?;
    ops::i64_store(vm, 0, l2171, 8u32, l2170)?;
    vm.set_mapped_i32(g_map, 735usize, l2171)?;
    l2172 = 2228569i64;
    l2173 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2174 = s_i32_0;
    ops::i64_store(vm, 0, l2174, 0u32, l2172)?;
    ops::i64_store(vm, 0, l2174, 8u32, l2173)?;
    vm.set_mapped_i32(g_map, 736usize, l2174)?;
    l2175 = 2228570i64;
    l2176 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2177 = s_i32_0;
    ops::i64_store(vm, 0, l2177, 0u32, l2175)?;
    ops::i64_store(vm, 0, l2177, 8u32, l2176)?;
    vm.set_mapped_i32(g_map, 737usize, l2177)?;
    l2178 = 2228571i64;
    l2179 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2180 = s_i32_0;
    ops::i64_store(vm, 0, l2180, 0u32, l2178)?;
    ops::i64_store(vm, 0, l2180, 8u32, l2179)?;
    vm.set_mapped_i32(g_map, 738usize, l2180)?;
    l2181 = 2228572i64;
    l2182 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2183 = s_i32_0;
    ops::i64_store(vm, 0, l2183, 0u32, l2181)?;
    ops::i64_store(vm, 0, l2183, 8u32, l2182)?;
    vm.set_mapped_i32(g_map, 739usize, l2183)?;
    l2184 = 2228573i64;
    l2185 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2186 = s_i32_0;
    ops::i64_store(vm, 0, l2186, 0u32, l2184)?;
    ops::i64_store(vm, 0, l2186, 8u32, l2185)?;
    vm.set_mapped_i32(g_map, 740usize, l2186)?;
    l2187 = 2228574i64;
    l2188 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2189 = s_i32_0;
    ops::i64_store(vm, 0, l2189, 0u32, l2187)?;
    ops::i64_store(vm, 0, l2189, 8u32, l2188)?;
    vm.set_mapped_i32(g_map, 741usize, l2189)?;
    l2190 = 2228575i64;
    l2191 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2192 = s_i32_0;
    ops::i64_store(vm, 0, l2192, 0u32, l2190)?;
    ops::i64_store(vm, 0, l2192, 8u32, l2191)?;
    vm.set_mapped_i32(g_map, 742usize, l2192)?;
    l2193 = 2228576i64;
    l2194 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2195 = s_i32_0;
    ops::i64_store(vm, 0, l2195, 0u32, l2193)?;
    ops::i64_store(vm, 0, l2195, 8u32, l2194)?;
    vm.set_mapped_i32(g_map, 743usize, l2195)?;
    vm.deduct_1(host)?;
    l2196 = 2228577i64;
    l2197 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2198 = s_i32_0;
    ops::i64_store(vm, 0, l2198, 0u32, l2196)?;
    ops::i64_store(vm, 0, l2198, 8u32, l2197)?;
    vm.set_mapped_i32(g_map, 744usize, l2198)?;
    l2199 = 2228578i64;
    l2200 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2201 = s_i32_0;
    ops::i64_store(vm, 0, l2201, 0u32, l2199)?;
    ops::i64_store(vm, 0, l2201, 8u32, l2200)?;
    vm.set_mapped_i32(g_map, 745usize, l2201)?;
    l2202 = 2228579i64;
    l2203 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2204 = s_i32_0;
    ops::i64_store(vm, 0, l2204, 0u32, l2202)?;
    ops::i64_store(vm, 0, l2204, 8u32, l2203)?;
    vm.set_mapped_i32(g_map, 746usize, l2204)?;
    l2205 = 2228580i64;
    l2206 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2207 = s_i32_0;
    ops::i64_store(vm, 0, l2207, 0u32, l2205)?;
    ops::i64_store(vm, 0, l2207, 8u32, l2206)?;
    vm.set_mapped_i32(g_map, 747usize, l2207)?;
    l2208 = 2228581i64;
    l2209 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2210 = s_i32_0;
    ops::i64_store(vm, 0, l2210, 0u32, l2208)?;
    ops::i64_store(vm, 0, l2210, 8u32, l2209)?;
    vm.set_mapped_i32(g_map, 748usize, l2210)?;
    l2211 = 2228582i64;
    l2212 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2213 = s_i32_0;
    ops::i64_store(vm, 0, l2213, 0u32, l2211)?;
    ops::i64_store(vm, 0, l2213, 8u32, l2212)?;
    vm.set_mapped_i32(g_map, 749usize, l2213)?;
    l2214 = 2228583i64;
    l2215 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2216 = s_i32_0;
    ops::i64_store(vm, 0, l2216, 0u32, l2214)?;
    ops::i64_store(vm, 0, l2216, 8u32, l2215)?;
    vm.set_mapped_i32(g_map, 750usize, l2216)?;
    l2217 = 2228584i64;
    l2218 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2219 = s_i32_0;
    ops::i64_store(vm, 0, l2219, 0u32, l2217)?;
    ops::i64_store(vm, 0, l2219, 8u32, l2218)?;
    vm.set_mapped_i32(g_map, 751usize, l2219)?;
    l2220 = 2228585i64;
    l2221 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2222 = s_i32_0;
    ops::i64_store(vm, 0, l2222, 0u32, l2220)?;
    ops::i64_store(vm, 0, l2222, 8u32, l2221)?;
    vm.set_mapped_i32(g_map, 752usize, l2222)?;
    l2223 = 2228586i64;
    l2224 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2225 = s_i32_0;
    ops::i64_store(vm, 0, l2225, 0u32, l2223)?;
    ops::i64_store(vm, 0, l2225, 8u32, l2224)?;
    vm.set_mapped_i32(g_map, 753usize, l2225)?;
    l2226 = 2228587i64;
    l2227 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2228 = s_i32_0;
    ops::i64_store(vm, 0, l2228, 0u32, l2226)?;
    ops::i64_store(vm, 0, l2228, 8u32, l2227)?;
    vm.set_mapped_i32(g_map, 754usize, l2228)?;
    l2229 = 2228588i64;
    l2230 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2231 = s_i32_0;
    ops::i64_store(vm, 0, l2231, 0u32, l2229)?;
    ops::i64_store(vm, 0, l2231, 8u32, l2230)?;
    vm.set_mapped_i32(g_map, 755usize, l2231)?;
    l2232 = 2228589i64;
    l2233 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2234 = s_i32_0;
    ops::i64_store(vm, 0, l2234, 0u32, l2232)?;
    ops::i64_store(vm, 0, l2234, 8u32, l2233)?;
    vm.set_mapped_i32(g_map, 756usize, l2234)?;
    l2235 = 2228590i64;
    l2236 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2237 = s_i32_0;
    ops::i64_store(vm, 0, l2237, 0u32, l2235)?;
    ops::i64_store(vm, 0, l2237, 8u32, l2236)?;
    vm.set_mapped_i32(g_map, 757usize, l2237)?;
    l2238 = 2228591i64;
    l2239 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2240 = s_i32_0;
    ops::i64_store(vm, 0, l2240, 0u32, l2238)?;
    ops::i64_store(vm, 0, l2240, 8u32, l2239)?;
    vm.set_mapped_i32(g_map, 758usize, l2240)?;
    l2241 = 2228592i64;
    l2242 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2243 = s_i32_0;
    ops::i64_store(vm, 0, l2243, 0u32, l2241)?;
    ops::i64_store(vm, 0, l2243, 8u32, l2242)?;
    vm.set_mapped_i32(g_map, 759usize, l2243)?;
    l2244 = 2228593i64;
    l2245 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2246 = s_i32_0;
    ops::i64_store(vm, 0, l2246, 0u32, l2244)?;
    ops::i64_store(vm, 0, l2246, 8u32, l2245)?;
    vm.set_mapped_i32(g_map, 760usize, l2246)?;
    l2247 = 2228594i64;
    vm.deduct_1(host)?;
    l2248 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2249 = s_i32_0;
    ops::i64_store(vm, 0, l2249, 0u32, l2247)?;
    ops::i64_store(vm, 0, l2249, 8u32, l2248)?;
    vm.set_mapped_i32(g_map, 761usize, l2249)?;
    l2250 = 2228595i64;
    l2251 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2252 = s_i32_0;
    ops::i64_store(vm, 0, l2252, 0u32, l2250)?;
    ops::i64_store(vm, 0, l2252, 8u32, l2251)?;
    vm.set_mapped_i32(g_map, 762usize, l2252)?;
    l2253 = 2228596i64;
    l2254 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2255 = s_i32_0;
    ops::i64_store(vm, 0, l2255, 0u32, l2253)?;
    ops::i64_store(vm, 0, l2255, 8u32, l2254)?;
    vm.set_mapped_i32(g_map, 763usize, l2255)?;
    l2256 = 2228597i64;
    l2257 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2258 = s_i32_0;
    ops::i64_store(vm, 0, l2258, 0u32, l2256)?;
    ops::i64_store(vm, 0, l2258, 8u32, l2257)?;
    vm.set_mapped_i32(g_map, 764usize, l2258)?;
    l2259 = 2228598i64;
    l2260 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2261 = s_i32_0;
    ops::i64_store(vm, 0, l2261, 0u32, l2259)?;
    ops::i64_store(vm, 0, l2261, 8u32, l2260)?;
    vm.set_mapped_i32(g_map, 765usize, l2261)?;
    l2262 = 2228599i64;
    l2263 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2264 = s_i32_0;
    ops::i64_store(vm, 0, l2264, 0u32, l2262)?;
    ops::i64_store(vm, 0, l2264, 8u32, l2263)?;
    vm.set_mapped_i32(g_map, 766usize, l2264)?;
    l2265 = 2228600i64;
    l2266 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2267 = s_i32_0;
    ops::i64_store(vm, 0, l2267, 0u32, l2265)?;
    ops::i64_store(vm, 0, l2267, 8u32, l2266)?;
    vm.set_mapped_i32(g_map, 767usize, l2267)?;
    l2268 = 2228601i64;
    l2269 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2270 = s_i32_0;
    ops::i64_store(vm, 0, l2270, 0u32, l2268)?;
    ops::i64_store(vm, 0, l2270, 8u32, l2269)?;
    vm.set_mapped_i32(g_map, 768usize, l2270)?;
    l2271 = 2228602i64;
    l2272 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2273 = s_i32_0;
    ops::i64_store(vm, 0, l2273, 0u32, l2271)?;
    ops::i64_store(vm, 0, l2273, 8u32, l2272)?;
    vm.set_mapped_i32(g_map, 769usize, l2273)?;
    l2274 = 2228603i64;
    l2275 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2276 = s_i32_0;
    ops::i64_store(vm, 0, l2276, 0u32, l2274)?;
    ops::i64_store(vm, 0, l2276, 8u32, l2275)?;
    vm.set_mapped_i32(g_map, 770usize, l2276)?;
    l2277 = 2228604i64;
    l2278 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2279 = s_i32_0;
    ops::i64_store(vm, 0, l2279, 0u32, l2277)?;
    ops::i64_store(vm, 0, l2279, 8u32, l2278)?;
    vm.set_mapped_i32(g_map, 771usize, l2279)?;
    l2280 = 2228605i64;
    l2281 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2282 = s_i32_0;
    ops::i64_store(vm, 0, l2282, 0u32, l2280)?;
    ops::i64_store(vm, 0, l2282, 8u32, l2281)?;
    vm.set_mapped_i32(g_map, 772usize, l2282)?;
    l2283 = 2228606i64;
    l2284 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2285 = s_i32_0;
    ops::i64_store(vm, 0, l2285, 0u32, l2283)?;
    ops::i64_store(vm, 0, l2285, 8u32, l2284)?;
    vm.set_mapped_i32(g_map, 773usize, l2285)?;
    l2286 = 2228607i64;
    l2287 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2288 = s_i32_0;
    ops::i64_store(vm, 0, l2288, 0u32, l2286)?;
    ops::i64_store(vm, 0, l2288, 8u32, l2287)?;
    vm.set_mapped_i32(g_map, 774usize, l2288)?;
    l2289 = 2228608i64;
    l2290 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2291 = s_i32_0;
    ops::i64_store(vm, 0, l2291, 0u32, l2289)?;
    ops::i64_store(vm, 0, l2291, 8u32, l2290)?;
    vm.set_mapped_i32(g_map, 775usize, l2291)?;
    l2292 = 2228609i64;
    l2293 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2294 = s_i32_0;
    ops::i64_store(vm, 0, l2294, 0u32, l2292)?;
    ops::i64_store(vm, 0, l2294, 8u32, l2293)?;
    vm.set_mapped_i32(g_map, 776usize, l2294)?;
    l2295 = 2228610i64;
    l2296 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2297 = s_i32_0;
    ops::i64_store(vm, 0, l2297, 0u32, l2295)?;
    ops::i64_store(vm, 0, l2297, 8u32, l2296)?;
    vm.set_mapped_i32(g_map, 777usize, l2297)?;
    l2298 = 2228611i64;
    vm.deduct_1(host)?;
    l2299 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2300 = s_i32_0;
    ops::i64_store(vm, 0, l2300, 0u32, l2298)?;
    ops::i64_store(vm, 0, l2300, 8u32, l2299)?;
    vm.set_mapped_i32(g_map, 778usize, l2300)?;
    l2301 = 2228612i64;
    l2302 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2303 = s_i32_0;
    ops::i64_store(vm, 0, l2303, 0u32, l2301)?;
    ops::i64_store(vm, 0, l2303, 8u32, l2302)?;
    vm.set_mapped_i32(g_map, 779usize, l2303)?;
    l2304 = 2228613i64;
    l2305 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2306 = s_i32_0;
    ops::i64_store(vm, 0, l2306, 0u32, l2304)?;
    ops::i64_store(vm, 0, l2306, 8u32, l2305)?;
    vm.set_mapped_i32(g_map, 780usize, l2306)?;
    l2307 = 2228614i64;
    l2308 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2309 = s_i32_0;
    ops::i64_store(vm, 0, l2309, 0u32, l2307)?;
    ops::i64_store(vm, 0, l2309, 8u32, l2308)?;
    vm.set_mapped_i32(g_map, 781usize, l2309)?;
    l2310 = 2228615i64;
    l2311 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2312 = s_i32_0;
    ops::i64_store(vm, 0, l2312, 0u32, l2310)?;
    ops::i64_store(vm, 0, l2312, 8u32, l2311)?;
    vm.set_mapped_i32(g_map, 782usize, l2312)?;
    l2313 = 2228616i64;
    l2314 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2315 = s_i32_0;
    ops::i64_store(vm, 0, l2315, 0u32, l2313)?;
    ops::i64_store(vm, 0, l2315, 8u32, l2314)?;
    vm.set_mapped_i32(g_map, 783usize, l2315)?;
    l2316 = 2228617i64;
    l2317 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2318 = s_i32_0;
    ops::i64_store(vm, 0, l2318, 0u32, l2316)?;
    ops::i64_store(vm, 0, l2318, 8u32, l2317)?;
    vm.set_mapped_i32(g_map, 784usize, l2318)?;
    l2319 = 2228618i64;
    l2320 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2321 = s_i32_0;
    ops::i64_store(vm, 0, l2321, 0u32, l2319)?;
    ops::i64_store(vm, 0, l2321, 8u32, l2320)?;
    vm.set_mapped_i32(g_map, 785usize, l2321)?;
    l2322 = 2228619i64;
    l2323 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2324 = s_i32_0;
    ops::i64_store(vm, 0, l2324, 0u32, l2322)?;
    ops::i64_store(vm, 0, l2324, 8u32, l2323)?;
    vm.set_mapped_i32(g_map, 786usize, l2324)?;
    l2325 = 2228620i64;
    l2326 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2327 = s_i32_0;
    ops::i64_store(vm, 0, l2327, 0u32, l2325)?;
    ops::i64_store(vm, 0, l2327, 8u32, l2326)?;
    vm.set_mapped_i32(g_map, 787usize, l2327)?;
    l2328 = 2228621i64;
    l2329 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2330 = s_i32_0;
    ops::i64_store(vm, 0, l2330, 0u32, l2328)?;
    ops::i64_store(vm, 0, l2330, 8u32, l2329)?;
    vm.set_mapped_i32(g_map, 788usize, l2330)?;
    l2331 = 2228622i64;
    l2332 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2333 = s_i32_0;
    ops::i64_store(vm, 0, l2333, 0u32, l2331)?;
    ops::i64_store(vm, 0, l2333, 8u32, l2332)?;
    vm.set_mapped_i32(g_map, 789usize, l2333)?;
    l2334 = 2228623i64;
    l2335 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2336 = s_i32_0;
    ops::i64_store(vm, 0, l2336, 0u32, l2334)?;
    ops::i64_store(vm, 0, l2336, 8u32, l2335)?;
    vm.set_mapped_i32(g_map, 790usize, l2336)?;
    l2337 = 2228624i64;
    l2338 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2339 = s_i32_0;
    ops::i64_store(vm, 0, l2339, 0u32, l2337)?;
    ops::i64_store(vm, 0, l2339, 8u32, l2338)?;
    vm.set_mapped_i32(g_map, 791usize, l2339)?;
    l2340 = 2228625i64;
    l2341 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2342 = s_i32_0;
    ops::i64_store(vm, 0, l2342, 0u32, l2340)?;
    ops::i64_store(vm, 0, l2342, 8u32, l2341)?;
    vm.set_mapped_i32(g_map, 792usize, l2342)?;
    l2343 = 2228626i64;
    l2344 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2345 = s_i32_0;
    ops::i64_store(vm, 0, l2345, 0u32, l2343)?;
    ops::i64_store(vm, 0, l2345, 8u32, l2344)?;
    vm.set_mapped_i32(g_map, 793usize, l2345)?;
    l2346 = 2228627i64;
    l2347 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2348 = s_i32_0;
    ops::i64_store(vm, 0, l2348, 0u32, l2346)?;
    ops::i64_store(vm, 0, l2348, 8u32, l2347)?;
    vm.set_mapped_i32(g_map, 794usize, l2348)?;
    l2349 = 2228628i64;
    l2350 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2351 = s_i32_0;
    ops::i64_store(vm, 0, l2351, 0u32, l2349)?;
    ops::i64_store(vm, 0, l2351, 8u32, l2350)?;
    vm.set_mapped_i32(g_map, 795usize, l2351)?;
    l2352 = 2228629i64;
    l2353 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2354 = s_i32_0;
    ops::i64_store(vm, 0, l2354, 0u32, l2352)?;
    ops::i64_store(vm, 0, l2354, 8u32, l2353)?;
    vm.set_mapped_i32(g_map, 796usize, l2354)?;
    l2355 = 2228630i64;
    l2356 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2357 = s_i32_0;
    ops::i64_store(vm, 0, l2357, 0u32, l2355)?;
    ops::i64_store(vm, 0, l2357, 8u32, l2356)?;
    vm.set_mapped_i32(g_map, 797usize, l2357)?;
    l2358 = 2228631i64;
    l2359 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2360 = s_i32_0;
    ops::i64_store(vm, 0, l2360, 0u32, l2358)?;
    ops::i64_store(vm, 0, l2360, 8u32, l2359)?;
    vm.set_mapped_i32(g_map, 798usize, l2360)?;
    l2361 = 2228632i64;
    l2362 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2363 = s_i32_0;
    ops::i64_store(vm, 0, l2363, 0u32, l2361)?;
    ops::i64_store(vm, 0, l2363, 8u32, l2362)?;
    vm.set_mapped_i32(g_map, 799usize, l2363)?;
    l2364 = 2228633i64;
    l2365 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2366 = s_i32_0;
    ops::i64_store(vm, 0, l2366, 0u32, l2364)?;
    ops::i64_store(vm, 0, l2366, 8u32, l2365)?;
    vm.set_mapped_i32(g_map, 800usize, l2366)?;
    l2367 = 2228634i64;
    l2368 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2369 = s_i32_0;
    ops::i64_store(vm, 0, l2369, 0u32, l2367)?;
    ops::i64_store(vm, 0, l2369, 8u32, l2368)?;
    vm.set_mapped_i32(g_map, 801usize, l2369)?;
    l2370 = 2228635i64;
    l2371 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2372 = s_i32_0;
    ops::i64_store(vm, 0, l2372, 0u32, l2370)?;
    ops::i64_store(vm, 0, l2372, 8u32, l2371)?;
    vm.set_mapped_i32(g_map, 802usize, l2372)?;
    l2373 = 2228636i64;
    l2374 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2375 = s_i32_0;
    ops::i64_store(vm, 0, l2375, 0u32, l2373)?;
    ops::i64_store(vm, 0, l2375, 8u32, l2374)?;
    vm.set_mapped_i32(g_map, 803usize, l2375)?;
    l2376 = 2228637i64;
    l2377 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2378 = s_i32_0;
    ops::i64_store(vm, 0, l2378, 0u32, l2376)?;
    ops::i64_store(vm, 0, l2378, 8u32, l2377)?;
    vm.set_mapped_i32(g_map, 804usize, l2378)?;
    l2379 = 2228638i64;
    l2380 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2381 = s_i32_0;
    ops::i64_store(vm, 0, l2381, 0u32, l2379)?;
    ops::i64_store(vm, 0, l2381, 8u32, l2380)?;
    vm.set_mapped_i32(g_map, 805usize, l2381)?;
    l2382 = 2228639i64;
    l2383 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2384 = s_i32_0;
    ops::i64_store(vm, 0, l2384, 0u32, l2382)?;
    ops::i64_store(vm, 0, l2384, 8u32, l2383)?;
    vm.set_mapped_i32(g_map, 806usize, l2384)?;
    l2385 = 2228640i64;
    l2386 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2387 = s_i32_0;
    ops::i64_store(vm, 0, l2387, 0u32, l2385)?;
    ops::i64_store(vm, 0, l2387, 8u32, l2386)?;
    vm.set_mapped_i32(g_map, 807usize, l2387)?;
    l2388 = 2228641i64;
    l2389 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2390 = s_i32_0;
    ops::i64_store(vm, 0, l2390, 0u32, l2388)?;
    ops::i64_store(vm, 0, l2390, 8u32, l2389)?;
    vm.set_mapped_i32(g_map, 808usize, l2390)?;
    l2391 = 2228642i64;
    l2392 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2393 = s_i32_0;
    ops::i64_store(vm, 0, l2393, 0u32, l2391)?;
    ops::i64_store(vm, 0, l2393, 8u32, l2392)?;
    vm.set_mapped_i32(g_map, 809usize, l2393)?;
    l2394 = 2228643i64;
    l2395 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2396 = s_i32_0;
    ops::i64_store(vm, 0, l2396, 0u32, l2394)?;
    ops::i64_store(vm, 0, l2396, 8u32, l2395)?;
    vm.set_mapped_i32(g_map, 810usize, l2396)?;
    l2397 = 2228644i64;
    l2398 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2399 = s_i32_0;
    ops::i64_store(vm, 0, l2399, 0u32, l2397)?;
    ops::i64_store(vm, 0, l2399, 8u32, l2398)?;
    vm.set_mapped_i32(g_map, 811usize, l2399)?;
    l2400 = 2228645i64;
    l2401 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2402 = s_i32_0;
    ops::i64_store(vm, 0, l2402, 0u32, l2400)?;
    ops::i64_store(vm, 0, l2402, 8u32, l2401)?;
    vm.set_mapped_i32(g_map, 812usize, l2402)?;
    l2403 = 2228646i64;
    l2404 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2405 = s_i32_0;
    ops::i64_store(vm, 0, l2405, 0u32, l2403)?;
    ops::i64_store(vm, 0, l2405, 8u32, l2404)?;
    vm.set_mapped_i32(g_map, 813usize, l2405)?;
    l2406 = 2228647i64;
    l2407 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2408 = s_i32_0;
    ops::i64_store(vm, 0, l2408, 0u32, l2406)?;
    ops::i64_store(vm, 0, l2408, 8u32, l2407)?;
    vm.set_mapped_i32(g_map, 814usize, l2408)?;
    l2409 = 2228648i64;
    l2410 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2411 = s_i32_0;
    ops::i64_store(vm, 0, l2411, 0u32, l2409)?;
    ops::i64_store(vm, 0, l2411, 8u32, l2410)?;
    vm.set_mapped_i32(g_map, 815usize, l2411)?;
    l2412 = 2228649i64;
    l2413 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2414 = s_i32_0;
    ops::i64_store(vm, 0, l2414, 0u32, l2412)?;
    ops::i64_store(vm, 0, l2414, 8u32, l2413)?;
    vm.set_mapped_i32(g_map, 816usize, l2414)?;
    l2415 = 2228650i64;
    l2416 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2417 = s_i32_0;
    ops::i64_store(vm, 0, l2417, 0u32, l2415)?;
    ops::i64_store(vm, 0, l2417, 8u32, l2416)?;
    vm.set_mapped_i32(g_map, 817usize, l2417)?;
    l2418 = 2228651i64;
    l2419 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2420 = s_i32_0;
    ops::i64_store(vm, 0, l2420, 0u32, l2418)?;
    ops::i64_store(vm, 0, l2420, 8u32, l2419)?;
    vm.set_mapped_i32(g_map, 818usize, l2420)?;
    l2421 = 2228652i64;
    l2422 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2423 = s_i32_0;
    ops::i64_store(vm, 0, l2423, 0u32, l2421)?;
    ops::i64_store(vm, 0, l2423, 8u32, l2422)?;
    vm.set_mapped_i32(g_map, 819usize, l2423)?;
    l2424 = 2228653i64;
    l2425 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2426 = s_i32_0;
    ops::i64_store(vm, 0, l2426, 0u32, l2424)?;
    ops::i64_store(vm, 0, l2426, 8u32, l2425)?;
    vm.set_mapped_i32(g_map, 820usize, l2426)?;
    l2427 = 2228654i64;
    l2428 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2429 = s_i32_0;
    ops::i64_store(vm, 0, l2429, 0u32, l2427)?;
    ops::i64_store(vm, 0, l2429, 8u32, l2428)?;
    vm.set_mapped_i32(g_map, 821usize, l2429)?;
    l2430 = 2228655i64;
    l2431 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2432 = s_i32_0;
    ops::i64_store(vm, 0, l2432, 0u32, l2430)?;
    ops::i64_store(vm, 0, l2432, 8u32, l2431)?;
    vm.set_mapped_i32(g_map, 822usize, l2432)?;
    l2433 = 2228656i64;
    l2434 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2435 = s_i32_0;
    ops::i64_store(vm, 0, l2435, 0u32, l2433)?;
    ops::i64_store(vm, 0, l2435, 8u32, l2434)?;
    vm.set_mapped_i32(g_map, 823usize, l2435)?;
    l2436 = 2228657i64;
    l2437 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2438 = s_i32_0;
    ops::i64_store(vm, 0, l2438, 0u32, l2436)?;
    ops::i64_store(vm, 0, l2438, 8u32, l2437)?;
    vm.set_mapped_i32(g_map, 824usize, l2438)?;
    l2439 = 2228658i64;
    l2440 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2441 = s_i32_0;
    ops::i64_store(vm, 0, l2441, 0u32, l2439)?;
    ops::i64_store(vm, 0, l2441, 8u32, l2440)?;
    vm.set_mapped_i32(g_map, 825usize, l2441)?;
    l2442 = 2228659i64;
    l2443 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2444 = s_i32_0;
    ops::i64_store(vm, 0, l2444, 0u32, l2442)?;
    ops::i64_store(vm, 0, l2444, 8u32, l2443)?;
    vm.set_mapped_i32(g_map, 826usize, l2444)?;
    l2445 = 2228660i64;
    l2446 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2447 = s_i32_0;
    ops::i64_store(vm, 0, l2447, 0u32, l2445)?;
    ops::i64_store(vm, 0, l2447, 8u32, l2446)?;
    vm.set_mapped_i32(g_map, 827usize, l2447)?;
    l2448 = 2228661i64;
    l2449 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2450 = s_i32_0;
    ops::i64_store(vm, 0, l2450, 0u32, l2448)?;
    ops::i64_store(vm, 0, l2450, 8u32, l2449)?;
    vm.set_mapped_i32(g_map, 828usize, l2450)?;
    l2451 = 2228662i64;
    l2452 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l2453 = s_i32_0;
    ops::i64_store(vm, 0, l2453, 0u32, l2451)?;
    ops::i64_store(vm, 0, l2453, 8u32, l2452)?;
    vm.set_mapped_i32(g_map, 829usize, l2453)?;
    l2454 = 2228663i64;
    l2455 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2456 = s_i32_0;
    ops::i64_store(vm, 0, l2456, 0u32, l2454)?;
    ops::i64_store(vm, 0, l2456, 8u32, l2455)?;
    vm.set_mapped_i32(g_map, 830usize, l2456)?;
    l2457 = 2228664i64;
    l2458 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2459 = s_i32_0;
    ops::i64_store(vm, 0, l2459, 0u32, l2457)?;
    ops::i64_store(vm, 0, l2459, 8u32, l2458)?;
    vm.set_mapped_i32(g_map, 831usize, l2459)?;
    l2460 = 2228665i64;
    l2461 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2462 = s_i32_0;
    ops::i64_store(vm, 0, l2462, 0u32, l2460)?;
    ops::i64_store(vm, 0, l2462, 8u32, l2461)?;
    vm.set_mapped_i32(g_map, 832usize, l2462)?;
    l2463 = 2228666i64;
    l2464 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2465 = s_i32_0;
    ops::i64_store(vm, 0, l2465, 0u32, l2463)?;
    ops::i64_store(vm, 0, l2465, 8u32, l2464)?;
    vm.set_mapped_i32(g_map, 833usize, l2465)?;
    l2466 = 2228667i64;
    l2467 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2468 = s_i32_0;
    ops::i64_store(vm, 0, l2468, 0u32, l2466)?;
    ops::i64_store(vm, 0, l2468, 8u32, l2467)?;
    vm.set_mapped_i32(g_map, 834usize, l2468)?;
    l2469 = 2228668i64;
    l2470 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2471 = s_i32_0;
    ops::i64_store(vm, 0, l2471, 0u32, l2469)?;
    ops::i64_store(vm, 0, l2471, 8u32, l2470)?;
    vm.set_mapped_i32(g_map, 835usize, l2471)?;
    l2472 = 2228669i64;
    l2473 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2474 = s_i32_0;
    ops::i64_store(vm, 0, l2474, 0u32, l2472)?;
    ops::i64_store(vm, 0, l2474, 8u32, l2473)?;
    vm.set_mapped_i32(g_map, 836usize, l2474)?;
    l2475 = 2228670i64;
    l2476 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2477 = s_i32_0;
    ops::i64_store(vm, 0, l2477, 0u32, l2475)?;
    ops::i64_store(vm, 0, l2477, 8u32, l2476)?;
    vm.set_mapped_i32(g_map, 837usize, l2477)?;
    l2478 = 2228671i64;
    l2479 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2480 = s_i32_0;
    ops::i64_store(vm, 0, l2480, 0u32, l2478)?;
    ops::i64_store(vm, 0, l2480, 8u32, l2479)?;
    vm.set_mapped_i32(g_map, 838usize, l2480)?;
    l2481 = 2228672i64;
    l2482 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2483 = s_i32_0;
    ops::i64_store(vm, 0, l2483, 0u32, l2481)?;
    ops::i64_store(vm, 0, l2483, 8u32, l2482)?;
    vm.set_mapped_i32(g_map, 839usize, l2483)?;
    l2484 = 2228673i64;
    l2485 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2486 = s_i32_0;
    ops::i64_store(vm, 0, l2486, 0u32, l2484)?;
    ops::i64_store(vm, 0, l2486, 8u32, l2485)?;
    vm.set_mapped_i32(g_map, 840usize, l2486)?;
    l2487 = 2228674i64;
    l2488 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2489 = s_i32_0;
    ops::i64_store(vm, 0, l2489, 0u32, l2487)?;
    ops::i64_store(vm, 0, l2489, 8u32, l2488)?;
    vm.set_mapped_i32(g_map, 841usize, l2489)?;
    l2490 = 2228675i64;
    l2491 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2492 = s_i32_0;
    ops::i64_store(vm, 0, l2492, 0u32, l2490)?;
    ops::i64_store(vm, 0, l2492, 8u32, l2491)?;
    vm.set_mapped_i32(g_map, 842usize, l2492)?;
    l2493 = 2228676i64;
    l2494 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2495 = s_i32_0;
    ops::i64_store(vm, 0, l2495, 0u32, l2493)?;
    ops::i64_store(vm, 0, l2495, 8u32, l2494)?;
    vm.set_mapped_i32(g_map, 843usize, l2495)?;
    l2496 = 2228677i64;
    l2497 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2498 = s_i32_0;
    ops::i64_store(vm, 0, l2498, 0u32, l2496)?;
    ops::i64_store(vm, 0, l2498, 8u32, l2497)?;
    vm.set_mapped_i32(g_map, 844usize, l2498)?;
    l2499 = 2228678i64;
    l2500 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2501 = s_i32_0;
    ops::i64_store(vm, 0, l2501, 0u32, l2499)?;
    ops::i64_store(vm, 0, l2501, 8u32, l2500)?;
    vm.set_mapped_i32(g_map, 845usize, l2501)?;
    l2502 = 2228679i64;
    l2503 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2504 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2504, 0u32, l2502)?;
    ops::i64_store(vm, 0, l2504, 8u32, l2503)?;
    vm.set_mapped_i32(g_map, 846usize, l2504)?;
    l2505 = 2228680i64;
    l2506 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2507 = s_i32_0;
    ops::i64_store(vm, 0, l2507, 0u32, l2505)?;
    ops::i64_store(vm, 0, l2507, 8u32, l2506)?;
    vm.set_mapped_i32(g_map, 847usize, l2507)?;
    l2508 = 2228681i64;
    l2509 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2510 = s_i32_0;
    ops::i64_store(vm, 0, l2510, 0u32, l2508)?;
    ops::i64_store(vm, 0, l2510, 8u32, l2509)?;
    vm.set_mapped_i32(g_map, 848usize, l2510)?;
    l2511 = 2228682i64;
    l2512 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2513 = s_i32_0;
    ops::i64_store(vm, 0, l2513, 0u32, l2511)?;
    ops::i64_store(vm, 0, l2513, 8u32, l2512)?;
    vm.set_mapped_i32(g_map, 849usize, l2513)?;
    l2514 = 2228683i64;
    l2515 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2516 = s_i32_0;
    ops::i64_store(vm, 0, l2516, 0u32, l2514)?;
    ops::i64_store(vm, 0, l2516, 8u32, l2515)?;
    vm.set_mapped_i32(g_map, 850usize, l2516)?;
    l2517 = 2228684i64;
    l2518 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2519 = s_i32_0;
    ops::i64_store(vm, 0, l2519, 0u32, l2517)?;
    ops::i64_store(vm, 0, l2519, 8u32, l2518)?;
    vm.set_mapped_i32(g_map, 851usize, l2519)?;
    l2520 = 2228685i64;
    l2521 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2522 = s_i32_0;
    ops::i64_store(vm, 0, l2522, 0u32, l2520)?;
    ops::i64_store(vm, 0, l2522, 8u32, l2521)?;
    vm.set_mapped_i32(g_map, 852usize, l2522)?;
    l2523 = 2228686i64;
    l2524 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2525 = s_i32_0;
    ops::i64_store(vm, 0, l2525, 0u32, l2523)?;
    ops::i64_store(vm, 0, l2525, 8u32, l2524)?;
    vm.set_mapped_i32(g_map, 853usize, l2525)?;
    l2526 = 2228687i64;
    l2527 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2528 = s_i32_0;
    ops::i64_store(vm, 0, l2528, 0u32, l2526)?;
    ops::i64_store(vm, 0, l2528, 8u32, l2527)?;
    vm.set_mapped_i32(g_map, 854usize, l2528)?;
    l2529 = 2228688i64;
    l2530 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2531 = s_i32_0;
    ops::i64_store(vm, 0, l2531, 0u32, l2529)?;
    ops::i64_store(vm, 0, l2531, 8u32, l2530)?;
    vm.set_mapped_i32(g_map, 855usize, l2531)?;
    l2532 = 2228689i64;
    l2533 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2534 = s_i32_0;
    ops::i64_store(vm, 0, l2534, 0u32, l2532)?;
    ops::i64_store(vm, 0, l2534, 8u32, l2533)?;
    vm.set_mapped_i32(g_map, 856usize, l2534)?;
    l2535 = 2228690i64;
    l2536 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2537 = s_i32_0;
    ops::i64_store(vm, 0, l2537, 0u32, l2535)?;
    ops::i64_store(vm, 0, l2537, 8u32, l2536)?;
    vm.set_mapped_i32(g_map, 857usize, l2537)?;
    l2538 = 2228691i64;
    l2539 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2540 = s_i32_0;
    ops::i64_store(vm, 0, l2540, 0u32, l2538)?;
    ops::i64_store(vm, 0, l2540, 8u32, l2539)?;
    vm.set_mapped_i32(g_map, 858usize, l2540)?;
    l2541 = 2228692i64;
    l2542 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2543 = s_i32_0;
    ops::i64_store(vm, 0, l2543, 0u32, l2541)?;
    ops::i64_store(vm, 0, l2543, 8u32, l2542)?;
    vm.set_mapped_i32(g_map, 859usize, l2543)?;
    l2544 = 2228693i64;
    l2545 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2546 = s_i32_0;
    ops::i64_store(vm, 0, l2546, 0u32, l2544)?;
    ops::i64_store(vm, 0, l2546, 8u32, l2545)?;
    vm.set_mapped_i32(g_map, 860usize, l2546)?;
    l2547 = 2228694i64;
    l2548 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2549 = s_i32_0;
    ops::i64_store(vm, 0, l2549, 0u32, l2547)?;
    ops::i64_store(vm, 0, l2549, 8u32, l2548)?;
    vm.set_mapped_i32(g_map, 861usize, l2549)?;
    l2550 = 2228695i64;
    l2551 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2552 = s_i32_0;
    ops::i64_store(vm, 0, l2552, 0u32, l2550)?;
    ops::i64_store(vm, 0, l2552, 8u32, l2551)?;
    vm.set_mapped_i32(g_map, 862usize, l2552)?;
    l2553 = 2228696i64;
    l2554 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2555 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2555, 0u32, l2553)?;
    ops::i64_store(vm, 0, l2555, 8u32, l2554)?;
    vm.set_mapped_i32(g_map, 863usize, l2555)?;
    l2556 = 2228697i64;
    l2557 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2558 = s_i32_0;
    ops::i64_store(vm, 0, l2558, 0u32, l2556)?;
    ops::i64_store(vm, 0, l2558, 8u32, l2557)?;
    vm.set_mapped_i32(g_map, 864usize, l2558)?;
    l2559 = 2228698i64;
    l2560 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2561 = s_i32_0;
    ops::i64_store(vm, 0, l2561, 0u32, l2559)?;
    ops::i64_store(vm, 0, l2561, 8u32, l2560)?;
    vm.set_mapped_i32(g_map, 865usize, l2561)?;
    l2562 = 2228699i64;
    l2563 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2564 = s_i32_0;
    ops::i64_store(vm, 0, l2564, 0u32, l2562)?;
    ops::i64_store(vm, 0, l2564, 8u32, l2563)?;
    vm.set_mapped_i32(g_map, 866usize, l2564)?;
    l2565 = 2228700i64;
    l2566 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2567 = s_i32_0;
    ops::i64_store(vm, 0, l2567, 0u32, l2565)?;
    ops::i64_store(vm, 0, l2567, 8u32, l2566)?;
    vm.set_mapped_i32(g_map, 867usize, l2567)?;
    l2568 = 2228701i64;
    l2569 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2570 = s_i32_0;
    ops::i64_store(vm, 0, l2570, 0u32, l2568)?;
    ops::i64_store(vm, 0, l2570, 8u32, l2569)?;
    vm.set_mapped_i32(g_map, 868usize, l2570)?;
    l2571 = 2228702i64;
    l2572 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2573 = s_i32_0;
    ops::i64_store(vm, 0, l2573, 0u32, l2571)?;
    ops::i64_store(vm, 0, l2573, 8u32, l2572)?;
    vm.set_mapped_i32(g_map, 869usize, l2573)?;
    l2574 = 2228703i64;
    l2575 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2576 = s_i32_0;
    ops::i64_store(vm, 0, l2576, 0u32, l2574)?;
    ops::i64_store(vm, 0, l2576, 8u32, l2575)?;
    vm.set_mapped_i32(g_map, 870usize, l2576)?;
    l2577 = 2228704i64;
    l2578 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2579 = s_i32_0;
    ops::i64_store(vm, 0, l2579, 0u32, l2577)?;
    ops::i64_store(vm, 0, l2579, 8u32, l2578)?;
    vm.set_mapped_i32(g_map, 871usize, l2579)?;
    l2580 = 2228705i64;
    l2581 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2582 = s_i32_0;
    ops::i64_store(vm, 0, l2582, 0u32, l2580)?;
    ops::i64_store(vm, 0, l2582, 8u32, l2581)?;
    vm.set_mapped_i32(g_map, 872usize, l2582)?;
    l2583 = 2228706i64;
    l2584 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2585 = s_i32_0;
    ops::i64_store(vm, 0, l2585, 0u32, l2583)?;
    ops::i64_store(vm, 0, l2585, 8u32, l2584)?;
    vm.set_mapped_i32(g_map, 873usize, l2585)?;
    l2586 = 2228707i64;
    l2587 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2588 = s_i32_0;
    ops::i64_store(vm, 0, l2588, 0u32, l2586)?;
    ops::i64_store(vm, 0, l2588, 8u32, l2587)?;
    vm.set_mapped_i32(g_map, 874usize, l2588)?;
    l2589 = 2228708i64;
    l2590 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2591 = s_i32_0;
    ops::i64_store(vm, 0, l2591, 0u32, l2589)?;
    ops::i64_store(vm, 0, l2591, 8u32, l2590)?;
    vm.set_mapped_i32(g_map, 875usize, l2591)?;
    l2592 = 2228709i64;
    l2593 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2594 = s_i32_0;
    ops::i64_store(vm, 0, l2594, 0u32, l2592)?;
    ops::i64_store(vm, 0, l2594, 8u32, l2593)?;
    vm.set_mapped_i32(g_map, 876usize, l2594)?;
    l2595 = 2228710i64;
    l2596 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2597 = s_i32_0;
    ops::i64_store(vm, 0, l2597, 0u32, l2595)?;
    ops::i64_store(vm, 0, l2597, 8u32, l2596)?;
    vm.set_mapped_i32(g_map, 877usize, l2597)?;
    l2598 = 2228711i64;
    l2599 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2600 = s_i32_0;
    ops::i64_store(vm, 0, l2600, 0u32, l2598)?;
    ops::i64_store(vm, 0, l2600, 8u32, l2599)?;
    vm.set_mapped_i32(g_map, 878usize, l2600)?;
    l2601 = 2228712i64;
    l2602 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2603 = s_i32_0;
    ops::i64_store(vm, 0, l2603, 0u32, l2601)?;
    ops::i64_store(vm, 0, l2603, 8u32, l2602)?;
    vm.set_mapped_i32(g_map, 879usize, l2603)?;
    l2604 = 2228713i64;
    l2605 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2606 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2606, 0u32, l2604)?;
    ops::i64_store(vm, 0, l2606, 8u32, l2605)?;
    vm.set_mapped_i32(g_map, 880usize, l2606)?;
    l2607 = 2228714i64;
    l2608 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2609 = s_i32_0;
    ops::i64_store(vm, 0, l2609, 0u32, l2607)?;
    ops::i64_store(vm, 0, l2609, 8u32, l2608)?;
    vm.set_mapped_i32(g_map, 881usize, l2609)?;
    l2610 = 2228715i64;
    l2611 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2612 = s_i32_0;
    ops::i64_store(vm, 0, l2612, 0u32, l2610)?;
    ops::i64_store(vm, 0, l2612, 8u32, l2611)?;
    vm.set_mapped_i32(g_map, 882usize, l2612)?;
    l2613 = 2228716i64;
    l2614 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2615 = s_i32_0;
    ops::i64_store(vm, 0, l2615, 0u32, l2613)?;
    ops::i64_store(vm, 0, l2615, 8u32, l2614)?;
    vm.set_mapped_i32(g_map, 883usize, l2615)?;
    l2616 = 2228717i64;
    l2617 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2618 = s_i32_0;
    ops::i64_store(vm, 0, l2618, 0u32, l2616)?;
    ops::i64_store(vm, 0, l2618, 8u32, l2617)?;
    vm.set_mapped_i32(g_map, 884usize, l2618)?;
    l2619 = 2228718i64;
    l2620 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2621 = s_i32_0;
    ops::i64_store(vm, 0, l2621, 0u32, l2619)?;
    ops::i64_store(vm, 0, l2621, 8u32, l2620)?;
    vm.set_mapped_i32(g_map, 885usize, l2621)?;
    l2622 = 2228719i64;
    l2623 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2624 = s_i32_0;
    ops::i64_store(vm, 0, l2624, 0u32, l2622)?;
    ops::i64_store(vm, 0, l2624, 8u32, l2623)?;
    vm.set_mapped_i32(g_map, 886usize, l2624)?;
    l2625 = 2228720i64;
    l2626 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2627 = s_i32_0;
    ops::i64_store(vm, 0, l2627, 0u32, l2625)?;
    ops::i64_store(vm, 0, l2627, 8u32, l2626)?;
    vm.set_mapped_i32(g_map, 887usize, l2627)?;
    l2628 = 2228721i64;
    l2629 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2630 = s_i32_0;
    ops::i64_store(vm, 0, l2630, 0u32, l2628)?;
    ops::i64_store(vm, 0, l2630, 8u32, l2629)?;
    vm.set_mapped_i32(g_map, 888usize, l2630)?;
    l2631 = 2228722i64;
    l2632 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2633 = s_i32_0;
    ops::i64_store(vm, 0, l2633, 0u32, l2631)?;
    ops::i64_store(vm, 0, l2633, 8u32, l2632)?;
    vm.set_mapped_i32(g_map, 889usize, l2633)?;
    l2634 = 2228723i64;
    l2635 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2636 = s_i32_0;
    ops::i64_store(vm, 0, l2636, 0u32, l2634)?;
    ops::i64_store(vm, 0, l2636, 8u32, l2635)?;
    vm.set_mapped_i32(g_map, 890usize, l2636)?;
    l2637 = 2228724i64;
    l2638 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2639 = s_i32_0;
    ops::i64_store(vm, 0, l2639, 0u32, l2637)?;
    ops::i64_store(vm, 0, l2639, 8u32, l2638)?;
    vm.set_mapped_i32(g_map, 891usize, l2639)?;
    l2640 = 2228725i64;
    l2641 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2642 = s_i32_0;
    ops::i64_store(vm, 0, l2642, 0u32, l2640)?;
    ops::i64_store(vm, 0, l2642, 8u32, l2641)?;
    vm.set_mapped_i32(g_map, 892usize, l2642)?;
    l2643 = 2228726i64;
    l2644 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2645 = s_i32_0;
    ops::i64_store(vm, 0, l2645, 0u32, l2643)?;
    ops::i64_store(vm, 0, l2645, 8u32, l2644)?;
    vm.set_mapped_i32(g_map, 893usize, l2645)?;
    l2646 = 2228727i64;
    l2647 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2648 = s_i32_0;
    ops::i64_store(vm, 0, l2648, 0u32, l2646)?;
    ops::i64_store(vm, 0, l2648, 8u32, l2647)?;
    vm.set_mapped_i32(g_map, 894usize, l2648)?;
    l2649 = 2228728i64;
    l2650 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2651 = s_i32_0;
    ops::i64_store(vm, 0, l2651, 0u32, l2649)?;
    ops::i64_store(vm, 0, l2651, 8u32, l2650)?;
    vm.set_mapped_i32(g_map, 895usize, l2651)?;
    l2652 = 2228729i64;
    l2653 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2654 = s_i32_0;
    ops::i64_store(vm, 0, l2654, 0u32, l2652)?;
    ops::i64_store(vm, 0, l2654, 8u32, l2653)?;
    vm.set_mapped_i32(g_map, 896usize, l2654)?;
    l2655 = 2228730i64;
    l2656 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2657 = s_i32_0;
    ops::i64_store(vm, 0, l2657, 0u32, l2655)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2657, 8u32, l2656)?;
    vm.set_mapped_i32(g_map, 897usize, l2657)?;
    l2658 = 2228731i64;
    l2659 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2660 = s_i32_0;
    ops::i64_store(vm, 0, l2660, 0u32, l2658)?;
    ops::i64_store(vm, 0, l2660, 8u32, l2659)?;
    vm.set_mapped_i32(g_map, 898usize, l2660)?;
    l2661 = 2228732i64;
    l2662 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2663 = s_i32_0;
    ops::i64_store(vm, 0, l2663, 0u32, l2661)?;
    ops::i64_store(vm, 0, l2663, 8u32, l2662)?;
    vm.set_mapped_i32(g_map, 899usize, l2663)?;
    l2664 = 2228733i64;
    l2665 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2666 = s_i32_0;
    ops::i64_store(vm, 0, l2666, 0u32, l2664)?;
    ops::i64_store(vm, 0, l2666, 8u32, l2665)?;
    vm.set_mapped_i32(g_map, 900usize, l2666)?;
    l2667 = 2228734i64;
    l2668 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2669 = s_i32_0;
    ops::i64_store(vm, 0, l2669, 0u32, l2667)?;
    ops::i64_store(vm, 0, l2669, 8u32, l2668)?;
    vm.set_mapped_i32(g_map, 901usize, l2669)?;
    l2670 = 2228735i64;
    l2671 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2672 = s_i32_0;
    ops::i64_store(vm, 0, l2672, 0u32, l2670)?;
    ops::i64_store(vm, 0, l2672, 8u32, l2671)?;
    vm.set_mapped_i32(g_map, 902usize, l2672)?;
    l2673 = 2228736i64;
    l2674 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2675 = s_i32_0;
    ops::i64_store(vm, 0, l2675, 0u32, l2673)?;
    ops::i64_store(vm, 0, l2675, 8u32, l2674)?;
    vm.set_mapped_i32(g_map, 903usize, l2675)?;
    l2676 = 2228737i64;
    l2677 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2678 = s_i32_0;
    ops::i64_store(vm, 0, l2678, 0u32, l2676)?;
    ops::i64_store(vm, 0, l2678, 8u32, l2677)?;
    vm.set_mapped_i32(g_map, 904usize, l2678)?;
    l2679 = 2228738i64;
    l2680 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2681 = s_i32_0;
    ops::i64_store(vm, 0, l2681, 0u32, l2679)?;
    ops::i64_store(vm, 0, l2681, 8u32, l2680)?;
    vm.set_mapped_i32(g_map, 905usize, l2681)?;
    l2682 = 2228739i64;
    l2683 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2684 = s_i32_0;
    ops::i64_store(vm, 0, l2684, 0u32, l2682)?;
    ops::i64_store(vm, 0, l2684, 8u32, l2683)?;
    vm.set_mapped_i32(g_map, 906usize, l2684)?;
    l2685 = 2228740i64;
    l2686 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2687 = s_i32_0;
    ops::i64_store(vm, 0, l2687, 0u32, l2685)?;
    ops::i64_store(vm, 0, l2687, 8u32, l2686)?;
    vm.set_mapped_i32(g_map, 907usize, l2687)?;
    l2688 = 2228741i64;
    l2689 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2690 = s_i32_0;
    ops::i64_store(vm, 0, l2690, 0u32, l2688)?;
    ops::i64_store(vm, 0, l2690, 8u32, l2689)?;
    vm.set_mapped_i32(g_map, 908usize, l2690)?;
    l2691 = 2228742i64;
    l2692 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2693 = s_i32_0;
    ops::i64_store(vm, 0, l2693, 0u32, l2691)?;
    ops::i64_store(vm, 0, l2693, 8u32, l2692)?;
    vm.set_mapped_i32(g_map, 909usize, l2693)?;
    l2694 = 2228743i64;
    l2695 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2696 = s_i32_0;
    ops::i64_store(vm, 0, l2696, 0u32, l2694)?;
    ops::i64_store(vm, 0, l2696, 8u32, l2695)?;
    vm.set_mapped_i32(g_map, 910usize, l2696)?;
    l2697 = 2228744i64;
    l2698 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2699 = s_i32_0;
    ops::i64_store(vm, 0, l2699, 0u32, l2697)?;
    ops::i64_store(vm, 0, l2699, 8u32, l2698)?;
    vm.set_mapped_i32(g_map, 911usize, l2699)?;
    l2700 = 2228745i64;
    l2701 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2702 = s_i32_0;
    ops::i64_store(vm, 0, l2702, 0u32, l2700)?;
    ops::i64_store(vm, 0, l2702, 8u32, l2701)?;
    vm.set_mapped_i32(g_map, 912usize, l2702)?;
    l2703 = 2228746i64;
    l2704 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2705 = s_i32_0;
    ops::i64_store(vm, 0, l2705, 0u32, l2703)?;
    ops::i64_store(vm, 0, l2705, 8u32, l2704)?;
    vm.set_mapped_i32(g_map, 913usize, l2705)?;
    l2706 = 2228747i64;
    l2707 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2708 = s_i32_0;
    ops::i64_store(vm, 0, l2708, 0u32, l2706)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2708, 8u32, l2707)?;
    vm.set_mapped_i32(g_map, 914usize, l2708)?;
    l2709 = 2228748i64;
    l2710 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2711 = s_i32_0;
    ops::i64_store(vm, 0, l2711, 0u32, l2709)?;
    ops::i64_store(vm, 0, l2711, 8u32, l2710)?;
    vm.set_mapped_i32(g_map, 915usize, l2711)?;
    l2712 = 2228749i64;
    l2713 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2714 = s_i32_0;
    ops::i64_store(vm, 0, l2714, 0u32, l2712)?;
    ops::i64_store(vm, 0, l2714, 8u32, l2713)?;
    vm.set_mapped_i32(g_map, 916usize, l2714)?;
    l2715 = 2228750i64;
    l2716 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2717 = s_i32_0;
    ops::i64_store(vm, 0, l2717, 0u32, l2715)?;
    ops::i64_store(vm, 0, l2717, 8u32, l2716)?;
    vm.set_mapped_i32(g_map, 917usize, l2717)?;
    l2718 = 2228751i64;
    l2719 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2720 = s_i32_0;
    ops::i64_store(vm, 0, l2720, 0u32, l2718)?;
    ops::i64_store(vm, 0, l2720, 8u32, l2719)?;
    vm.set_mapped_i32(g_map, 918usize, l2720)?;
    l2721 = 2228752i64;
    l2722 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2723 = s_i32_0;
    ops::i64_store(vm, 0, l2723, 0u32, l2721)?;
    ops::i64_store(vm, 0, l2723, 8u32, l2722)?;
    vm.set_mapped_i32(g_map, 919usize, l2723)?;
    l2724 = 2228753i64;
    l2725 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2726 = s_i32_0;
    ops::i64_store(vm, 0, l2726, 0u32, l2724)?;
    ops::i64_store(vm, 0, l2726, 8u32, l2725)?;
    vm.set_mapped_i32(g_map, 920usize, l2726)?;
    l2727 = 2228754i64;
    l2728 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2729 = s_i32_0;
    ops::i64_store(vm, 0, l2729, 0u32, l2727)?;
    ops::i64_store(vm, 0, l2729, 8u32, l2728)?;
    vm.set_mapped_i32(g_map, 921usize, l2729)?;
    l2730 = 2228755i64;
    l2731 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2732 = s_i32_0;
    ops::i64_store(vm, 0, l2732, 0u32, l2730)?;
    ops::i64_store(vm, 0, l2732, 8u32, l2731)?;
    vm.set_mapped_i32(g_map, 922usize, l2732)?;
    l2733 = 2228756i64;
    l2734 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2735 = s_i32_0;
    ops::i64_store(vm, 0, l2735, 0u32, l2733)?;
    ops::i64_store(vm, 0, l2735, 8u32, l2734)?;
    vm.set_mapped_i32(g_map, 923usize, l2735)?;
    l2736 = 2228757i64;
    l2737 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2738 = s_i32_0;
    ops::i64_store(vm, 0, l2738, 0u32, l2736)?;
    ops::i64_store(vm, 0, l2738, 8u32, l2737)?;
    vm.set_mapped_i32(g_map, 924usize, l2738)?;
    l2739 = 2228758i64;
    l2740 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2741 = s_i32_0;
    ops::i64_store(vm, 0, l2741, 0u32, l2739)?;
    ops::i64_store(vm, 0, l2741, 8u32, l2740)?;
    vm.set_mapped_i32(g_map, 925usize, l2741)?;
    l2742 = 2228759i64;
    l2743 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2744 = s_i32_0;
    ops::i64_store(vm, 0, l2744, 0u32, l2742)?;
    ops::i64_store(vm, 0, l2744, 8u32, l2743)?;
    vm.set_mapped_i32(g_map, 926usize, l2744)?;
    l2745 = 2228760i64;
    l2746 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2747 = s_i32_0;
    ops::i64_store(vm, 0, l2747, 0u32, l2745)?;
    ops::i64_store(vm, 0, l2747, 8u32, l2746)?;
    vm.set_mapped_i32(g_map, 927usize, l2747)?;
    l2748 = 2228761i64;
    l2749 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2750 = s_i32_0;
    ops::i64_store(vm, 0, l2750, 0u32, l2748)?;
    ops::i64_store(vm, 0, l2750, 8u32, l2749)?;
    vm.set_mapped_i32(g_map, 928usize, l2750)?;
    l2751 = 2228762i64;
    l2752 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2753 = s_i32_0;
    ops::i64_store(vm, 0, l2753, 0u32, l2751)?;
    ops::i64_store(vm, 0, l2753, 8u32, l2752)?;
    vm.set_mapped_i32(g_map, 929usize, l2753)?;
    l2754 = 2228763i64;
    l2755 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2756 = s_i32_0;
    ops::i64_store(vm, 0, l2756, 0u32, l2754)?;
    ops::i64_store(vm, 0, l2756, 8u32, l2755)?;
    vm.set_mapped_i32(g_map, 930usize, l2756)?;
    l2757 = 2228764i64;
    l2758 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2759 = s_i32_0;
    ops::i64_store(vm, 0, l2759, 0u32, l2757)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2759, 8u32, l2758)?;
    vm.set_mapped_i32(g_map, 931usize, l2759)?;
    l2760 = 2228765i64;
    l2761 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2762 = s_i32_0;
    ops::i64_store(vm, 0, l2762, 0u32, l2760)?;
    ops::i64_store(vm, 0, l2762, 8u32, l2761)?;
    vm.set_mapped_i32(g_map, 932usize, l2762)?;
    l2763 = 2228766i64;
    l2764 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2765 = s_i32_0;
    ops::i64_store(vm, 0, l2765, 0u32, l2763)?;
    ops::i64_store(vm, 0, l2765, 8u32, l2764)?;
    vm.set_mapped_i32(g_map, 933usize, l2765)?;
    l2766 = 2228767i64;
    l2767 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2768 = s_i32_0;
    ops::i64_store(vm, 0, l2768, 0u32, l2766)?;
    ops::i64_store(vm, 0, l2768, 8u32, l2767)?;
    vm.set_mapped_i32(g_map, 934usize, l2768)?;
    l2769 = 2228768i64;
    l2770 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2771 = s_i32_0;
    ops::i64_store(vm, 0, l2771, 0u32, l2769)?;
    ops::i64_store(vm, 0, l2771, 8u32, l2770)?;
    vm.set_mapped_i32(g_map, 935usize, l2771)?;
    l2772 = 2228769i64;
    l2773 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2774 = s_i32_0;
    ops::i64_store(vm, 0, l2774, 0u32, l2772)?;
    ops::i64_store(vm, 0, l2774, 8u32, l2773)?;
    vm.set_mapped_i32(g_map, 936usize, l2774)?;
    l2775 = 2228770i64;
    l2776 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2777 = s_i32_0;
    ops::i64_store(vm, 0, l2777, 0u32, l2775)?;
    ops::i64_store(vm, 0, l2777, 8u32, l2776)?;
    vm.set_mapped_i32(g_map, 937usize, l2777)?;
    l2778 = 2228771i64;
    l2779 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2780 = s_i32_0;
    ops::i64_store(vm, 0, l2780, 0u32, l2778)?;
    ops::i64_store(vm, 0, l2780, 8u32, l2779)?;
    vm.set_mapped_i32(g_map, 938usize, l2780)?;
    l2781 = 2228772i64;
    l2782 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2783 = s_i32_0;
    ops::i64_store(vm, 0, l2783, 0u32, l2781)?;
    ops::i64_store(vm, 0, l2783, 8u32, l2782)?;
    vm.set_mapped_i32(g_map, 939usize, l2783)?;
    l2784 = 2228773i64;
    l2785 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2786 = s_i32_0;
    ops::i64_store(vm, 0, l2786, 0u32, l2784)?;
    ops::i64_store(vm, 0, l2786, 8u32, l2785)?;
    vm.set_mapped_i32(g_map, 940usize, l2786)?;
    l2787 = 2228774i64;
    l2788 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2789 = s_i32_0;
    ops::i64_store(vm, 0, l2789, 0u32, l2787)?;
    ops::i64_store(vm, 0, l2789, 8u32, l2788)?;
    vm.set_mapped_i32(g_map, 941usize, l2789)?;
    l2790 = 2228775i64;
    l2791 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2792 = s_i32_0;
    ops::i64_store(vm, 0, l2792, 0u32, l2790)?;
    ops::i64_store(vm, 0, l2792, 8u32, l2791)?;
    vm.set_mapped_i32(g_map, 942usize, l2792)?;
    l2793 = 2228776i64;
    l2794 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2795 = s_i32_0;
    ops::i64_store(vm, 0, l2795, 0u32, l2793)?;
    ops::i64_store(vm, 0, l2795, 8u32, l2794)?;
    vm.set_mapped_i32(g_map, 943usize, l2795)?;
    l2796 = 2228777i64;
    l2797 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2798 = s_i32_0;
    ops::i64_store(vm, 0, l2798, 0u32, l2796)?;
    ops::i64_store(vm, 0, l2798, 8u32, l2797)?;
    vm.set_mapped_i32(g_map, 944usize, l2798)?;
    l2799 = 2228778i64;
    l2800 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2801 = s_i32_0;
    ops::i64_store(vm, 0, l2801, 0u32, l2799)?;
    ops::i64_store(vm, 0, l2801, 8u32, l2800)?;
    vm.set_mapped_i32(g_map, 945usize, l2801)?;
    l2802 = 2228779i64;
    l2803 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2804 = s_i32_0;
    ops::i64_store(vm, 0, l2804, 0u32, l2802)?;
    ops::i64_store(vm, 0, l2804, 8u32, l2803)?;
    vm.set_mapped_i32(g_map, 946usize, l2804)?;
    l2805 = 2228780i64;
    l2806 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2807 = s_i32_0;
    ops::i64_store(vm, 0, l2807, 0u32, l2805)?;
    ops::i64_store(vm, 0, l2807, 8u32, l2806)?;
    vm.set_mapped_i32(g_map, 947usize, l2807)?;
    l2808 = 2228781i64;
    l2809 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2810 = s_i32_0;
    ops::i64_store(vm, 0, l2810, 0u32, l2808)?;
    ops::i64_store(vm, 0, l2810, 8u32, l2809)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 948usize, l2810)?;
    l2811 = 2228782i64;
    l2812 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2813 = s_i32_0;
    ops::i64_store(vm, 0, l2813, 0u32, l2811)?;
    ops::i64_store(vm, 0, l2813, 8u32, l2812)?;
    vm.set_mapped_i32(g_map, 949usize, l2813)?;
    l2814 = 2228783i64;
    l2815 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2816 = s_i32_0;
    ops::i64_store(vm, 0, l2816, 0u32, l2814)?;
    ops::i64_store(vm, 0, l2816, 8u32, l2815)?;
    vm.set_mapped_i32(g_map, 950usize, l2816)?;
    l2817 = 2228784i64;
    l2818 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2819 = s_i32_0;
    ops::i64_store(vm, 0, l2819, 0u32, l2817)?;
    ops::i64_store(vm, 0, l2819, 8u32, l2818)?;
    vm.set_mapped_i32(g_map, 951usize, l2819)?;
    l2820 = 2228785i64;
    l2821 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2822 = s_i32_0;
    ops::i64_store(vm, 0, l2822, 0u32, l2820)?;
    ops::i64_store(vm, 0, l2822, 8u32, l2821)?;
    vm.set_mapped_i32(g_map, 952usize, l2822)?;
    l2823 = 2228786i64;
    l2824 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2825 = s_i32_0;
    ops::i64_store(vm, 0, l2825, 0u32, l2823)?;
    ops::i64_store(vm, 0, l2825, 8u32, l2824)?;
    vm.set_mapped_i32(g_map, 953usize, l2825)?;
    l2826 = 2228787i64;
    l2827 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2828 = s_i32_0;
    ops::i64_store(vm, 0, l2828, 0u32, l2826)?;
    ops::i64_store(vm, 0, l2828, 8u32, l2827)?;
    vm.set_mapped_i32(g_map, 954usize, l2828)?;
    l2829 = 2228788i64;
    l2830 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2831 = s_i32_0;
    ops::i64_store(vm, 0, l2831, 0u32, l2829)?;
    ops::i64_store(vm, 0, l2831, 8u32, l2830)?;
    vm.set_mapped_i32(g_map, 955usize, l2831)?;
    l2832 = 2228789i64;
    l2833 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2834 = s_i32_0;
    ops::i64_store(vm, 0, l2834, 0u32, l2832)?;
    ops::i64_store(vm, 0, l2834, 8u32, l2833)?;
    vm.set_mapped_i32(g_map, 956usize, l2834)?;
    l2835 = 2228790i64;
    l2836 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2837 = s_i32_0;
    ops::i64_store(vm, 0, l2837, 0u32, l2835)?;
    ops::i64_store(vm, 0, l2837, 8u32, l2836)?;
    vm.set_mapped_i32(g_map, 957usize, l2837)?;
    l2838 = 2228791i64;
    l2839 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2840 = s_i32_0;
    ops::i64_store(vm, 0, l2840, 0u32, l2838)?;
    ops::i64_store(vm, 0, l2840, 8u32, l2839)?;
    vm.set_mapped_i32(g_map, 958usize, l2840)?;
    l2841 = 2228792i64;
    l2842 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2843 = s_i32_0;
    ops::i64_store(vm, 0, l2843, 0u32, l2841)?;
    ops::i64_store(vm, 0, l2843, 8u32, l2842)?;
    vm.set_mapped_i32(g_map, 959usize, l2843)?;
    l2844 = 2228793i64;
    l2845 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2846 = s_i32_0;
    ops::i64_store(vm, 0, l2846, 0u32, l2844)?;
    ops::i64_store(vm, 0, l2846, 8u32, l2845)?;
    vm.set_mapped_i32(g_map, 960usize, l2846)?;
    l2847 = 2228794i64;
    l2848 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2849 = s_i32_0;
    ops::i64_store(vm, 0, l2849, 0u32, l2847)?;
    ops::i64_store(vm, 0, l2849, 8u32, l2848)?;
    vm.set_mapped_i32(g_map, 961usize, l2849)?;
    l2850 = 2228795i64;
    l2851 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2852 = s_i32_0;
    ops::i64_store(vm, 0, l2852, 0u32, l2850)?;
    ops::i64_store(vm, 0, l2852, 8u32, l2851)?;
    vm.set_mapped_i32(g_map, 962usize, l2852)?;
    l2853 = 2228796i64;
    l2854 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2855 = s_i32_0;
    ops::i64_store(vm, 0, l2855, 0u32, l2853)?;
    ops::i64_store(vm, 0, l2855, 8u32, l2854)?;
    vm.set_mapped_i32(g_map, 963usize, l2855)?;
    l2856 = 2228797i64;
    l2857 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2858 = s_i32_0;
    ops::i64_store(vm, 0, l2858, 0u32, l2856)?;
    ops::i64_store(vm, 0, l2858, 8u32, l2857)?;
    vm.set_mapped_i32(g_map, 964usize, l2858)?;
    l2859 = 2228798i64;
    l2860 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2861 = s_i32_0;
    ops::i64_store(vm, 0, l2861, 0u32, l2859)?;
    ops::i64_store(vm, 0, l2861, 8u32, l2860)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 965usize, l2861)?;
    l2862 = 2228799i64;
    l2863 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2864 = s_i32_0;
    ops::i64_store(vm, 0, l2864, 0u32, l2862)?;
    ops::i64_store(vm, 0, l2864, 8u32, l2863)?;
    vm.set_mapped_i32(g_map, 966usize, l2864)?;
    l2865 = 2228800i64;
    l2866 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2867 = s_i32_0;
    ops::i64_store(vm, 0, l2867, 0u32, l2865)?;
    ops::i64_store(vm, 0, l2867, 8u32, l2866)?;
    vm.set_mapped_i32(g_map, 967usize, l2867)?;
    l2868 = 2228801i64;
    l2869 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2870 = s_i32_0;
    ops::i64_store(vm, 0, l2870, 0u32, l2868)?;
    ops::i64_store(vm, 0, l2870, 8u32, l2869)?;
    vm.set_mapped_i32(g_map, 968usize, l2870)?;
    l2871 = 2228802i64;
    l2872 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2873 = s_i32_0;
    ops::i64_store(vm, 0, l2873, 0u32, l2871)?;
    ops::i64_store(vm, 0, l2873, 8u32, l2872)?;
    vm.set_mapped_i32(g_map, 969usize, l2873)?;
    l2874 = 2228803i64;
    l2875 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2876 = s_i32_0;
    ops::i64_store(vm, 0, l2876, 0u32, l2874)?;
    ops::i64_store(vm, 0, l2876, 8u32, l2875)?;
    vm.set_mapped_i32(g_map, 970usize, l2876)?;
    l2877 = 2228804i64;
    l2878 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2879 = s_i32_0;
    ops::i64_store(vm, 0, l2879, 0u32, l2877)?;
    ops::i64_store(vm, 0, l2879, 8u32, l2878)?;
    vm.set_mapped_i32(g_map, 971usize, l2879)?;
    l2880 = 2228805i64;
    l2881 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2882 = s_i32_0;
    ops::i64_store(vm, 0, l2882, 0u32, l2880)?;
    ops::i64_store(vm, 0, l2882, 8u32, l2881)?;
    vm.set_mapped_i32(g_map, 972usize, l2882)?;
    l2883 = 2228806i64;
    l2884 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2885 = s_i32_0;
    ops::i64_store(vm, 0, l2885, 0u32, l2883)?;
    ops::i64_store(vm, 0, l2885, 8u32, l2884)?;
    vm.set_mapped_i32(g_map, 973usize, l2885)?;
    l2886 = 2228807i64;
    l2887 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2888 = s_i32_0;
    ops::i64_store(vm, 0, l2888, 0u32, l2886)?;
    ops::i64_store(vm, 0, l2888, 8u32, l2887)?;
    vm.set_mapped_i32(g_map, 974usize, l2888)?;
    l2889 = 2228808i64;
    l2890 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2891 = s_i32_0;
    ops::i64_store(vm, 0, l2891, 0u32, l2889)?;
    ops::i64_store(vm, 0, l2891, 8u32, l2890)?;
    vm.set_mapped_i32(g_map, 975usize, l2891)?;
    l2892 = 2228809i64;
    l2893 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2894 = s_i32_0;
    ops::i64_store(vm, 0, l2894, 0u32, l2892)?;
    ops::i64_store(vm, 0, l2894, 8u32, l2893)?;
    vm.set_mapped_i32(g_map, 976usize, l2894)?;
    l2895 = 2228810i64;
    l2896 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2897 = s_i32_0;
    ops::i64_store(vm, 0, l2897, 0u32, l2895)?;
    ops::i64_store(vm, 0, l2897, 8u32, l2896)?;
    vm.set_mapped_i32(g_map, 977usize, l2897)?;
    l2898 = 2228811i64;
    l2899 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2900 = s_i32_0;
    ops::i64_store(vm, 0, l2900, 0u32, l2898)?;
    ops::i64_store(vm, 0, l2900, 8u32, l2899)?;
    vm.set_mapped_i32(g_map, 978usize, l2900)?;
    l2901 = 2228812i64;
    l2902 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2903 = s_i32_0;
    ops::i64_store(vm, 0, l2903, 0u32, l2901)?;
    ops::i64_store(vm, 0, l2903, 8u32, l2902)?;
    vm.set_mapped_i32(g_map, 979usize, l2903)?;
    l2904 = 2228813i64;
    l2905 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2906 = s_i32_0;
    ops::i64_store(vm, 0, l2906, 0u32, l2904)?;
    ops::i64_store(vm, 0, l2906, 8u32, l2905)?;
    vm.set_mapped_i32(g_map, 980usize, l2906)?;
    l2907 = 2228814i64;
    l2908 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2909 = s_i32_0;
    ops::i64_store(vm, 0, l2909, 0u32, l2907)?;
    ops::i64_store(vm, 0, l2909, 8u32, l2908)?;
    vm.set_mapped_i32(g_map, 981usize, l2909)?;
    l2910 = 2228815i64;
    l2911 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2912 = s_i32_0;
    ops::i64_store(vm, 0, l2912, 0u32, l2910)?;
    ops::i64_store(vm, 0, l2912, 8u32, l2911)?;
    vm.set_mapped_i32(g_map, 982usize, l2912)?;
    vm.deduct_1(host)?;
    l2913 = 2228816i64;
    l2914 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2915 = s_i32_0;
    ops::i64_store(vm, 0, l2915, 0u32, l2913)?;
    ops::i64_store(vm, 0, l2915, 8u32, l2914)?;
    vm.set_mapped_i32(g_map, 983usize, l2915)?;
    l2916 = 2228817i64;
    l2917 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2918 = s_i32_0;
    ops::i64_store(vm, 0, l2918, 0u32, l2916)?;
    ops::i64_store(vm, 0, l2918, 8u32, l2917)?;
    vm.set_mapped_i32(g_map, 984usize, l2918)?;
    l2919 = 2228818i64;
    l2920 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2921 = s_i32_0;
    ops::i64_store(vm, 0, l2921, 0u32, l2919)?;
    ops::i64_store(vm, 0, l2921, 8u32, l2920)?;
    vm.set_mapped_i32(g_map, 985usize, l2921)?;
    l2922 = 2228819i64;
    l2923 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2924 = s_i32_0;
    ops::i64_store(vm, 0, l2924, 0u32, l2922)?;
    ops::i64_store(vm, 0, l2924, 8u32, l2923)?;
    vm.set_mapped_i32(g_map, 986usize, l2924)?;
    l2925 = 2228820i64;
    l2926 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2927 = s_i32_0;
    ops::i64_store(vm, 0, l2927, 0u32, l2925)?;
    ops::i64_store(vm, 0, l2927, 8u32, l2926)?;
    vm.set_mapped_i32(g_map, 987usize, l2927)?;
    l2928 = 2228821i64;
    l2929 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2930 = s_i32_0;
    ops::i64_store(vm, 0, l2930, 0u32, l2928)?;
    ops::i64_store(vm, 0, l2930, 8u32, l2929)?;
    vm.set_mapped_i32(g_map, 988usize, l2930)?;
    l2931 = 2228822i64;
    l2932 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2933 = s_i32_0;
    ops::i64_store(vm, 0, l2933, 0u32, l2931)?;
    ops::i64_store(vm, 0, l2933, 8u32, l2932)?;
    vm.set_mapped_i32(g_map, 989usize, l2933)?;
    l2934 = 2228823i64;
    l2935 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2936 = s_i32_0;
    ops::i64_store(vm, 0, l2936, 0u32, l2934)?;
    ops::i64_store(vm, 0, l2936, 8u32, l2935)?;
    vm.set_mapped_i32(g_map, 990usize, l2936)?;
    l2937 = 2228824i64;
    l2938 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2939 = s_i32_0;
    ops::i64_store(vm, 0, l2939, 0u32, l2937)?;
    ops::i64_store(vm, 0, l2939, 8u32, l2938)?;
    vm.set_mapped_i32(g_map, 991usize, l2939)?;
    l2940 = 2228825i64;
    l2941 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2942 = s_i32_0;
    ops::i64_store(vm, 0, l2942, 0u32, l2940)?;
    ops::i64_store(vm, 0, l2942, 8u32, l2941)?;
    vm.set_mapped_i32(g_map, 992usize, l2942)?;
    l2943 = 2228826i64;
    l2944 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2945 = s_i32_0;
    ops::i64_store(vm, 0, l2945, 0u32, l2943)?;
    ops::i64_store(vm, 0, l2945, 8u32, l2944)?;
    vm.set_mapped_i32(g_map, 993usize, l2945)?;
    l2946 = 2228827i64;
    l2947 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2948 = s_i32_0;
    ops::i64_store(vm, 0, l2948, 0u32, l2946)?;
    ops::i64_store(vm, 0, l2948, 8u32, l2947)?;
    vm.set_mapped_i32(g_map, 994usize, l2948)?;
    l2949 = 2228828i64;
    l2950 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2951 = s_i32_0;
    ops::i64_store(vm, 0, l2951, 0u32, l2949)?;
    ops::i64_store(vm, 0, l2951, 8u32, l2950)?;
    vm.set_mapped_i32(g_map, 995usize, l2951)?;
    l2952 = 2228829i64;
    l2953 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2954 = s_i32_0;
    ops::i64_store(vm, 0, l2954, 0u32, l2952)?;
    ops::i64_store(vm, 0, l2954, 8u32, l2953)?;
    vm.set_mapped_i32(g_map, 996usize, l2954)?;
    l2955 = 2228830i64;
    l2956 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2957 = s_i32_0;
    ops::i64_store(vm, 0, l2957, 0u32, l2955)?;
    ops::i64_store(vm, 0, l2957, 8u32, l2956)?;
    vm.set_mapped_i32(g_map, 997usize, l2957)?;
    l2958 = 2228831i64;
    l2959 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2960 = s_i32_0;
    ops::i64_store(vm, 0, l2960, 0u32, l2958)?;
    ops::i64_store(vm, 0, l2960, 8u32, l2959)?;
    vm.set_mapped_i32(g_map, 998usize, l2960)?;
    l2961 = 2228832i64;
    l2962 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2963 = s_i32_0;
    ops::i64_store(vm, 0, l2963, 0u32, l2961)?;
    ops::i64_store(vm, 0, l2963, 8u32, l2962)?;
    vm.set_mapped_i32(g_map, 999usize, l2963)?;
    vm.deduct_1(host)?;
    l2964 = 2228833i64;
    l2965 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2966 = s_i32_0;
    ops::i64_store(vm, 0, l2966, 0u32, l2964)?;
    ops::i64_store(vm, 0, l2966, 8u32, l2965)?;
    vm.set_mapped_i32(g_map, 1000usize, l2966)?;
    l2967 = 2228834i64;
    l2968 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2969 = s_i32_0;
    ops::i64_store(vm, 0, l2969, 0u32, l2967)?;
    ops::i64_store(vm, 0, l2969, 8u32, l2968)?;
    vm.set_mapped_i32(g_map, 1001usize, l2969)?;
    l2970 = 2228835i64;
    l2971 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2972 = s_i32_0;
    ops::i64_store(vm, 0, l2972, 0u32, l2970)?;
    ops::i64_store(vm, 0, l2972, 8u32, l2971)?;
    vm.set_mapped_i32(g_map, 1002usize, l2972)?;
    l2973 = 2228836i64;
    l2974 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2975 = s_i32_0;
    ops::i64_store(vm, 0, l2975, 0u32, l2973)?;
    ops::i64_store(vm, 0, l2975, 8u32, l2974)?;
    vm.set_mapped_i32(g_map, 1003usize, l2975)?;
    l2976 = 2228837i64;
    l2977 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2978 = s_i32_0;
    ops::i64_store(vm, 0, l2978, 0u32, l2976)?;
    ops::i64_store(vm, 0, l2978, 8u32, l2977)?;
    vm.set_mapped_i32(g_map, 1004usize, l2978)?;
    l2979 = 2228838i64;
    l2980 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2981 = s_i32_0;
    ops::i64_store(vm, 0, l2981, 0u32, l2979)?;
    ops::i64_store(vm, 0, l2981, 8u32, l2980)?;
    vm.set_mapped_i32(g_map, 1005usize, l2981)?;
    l2982 = 2228839i64;
    l2983 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2984 = s_i32_0;
    ops::i64_store(vm, 0, l2984, 0u32, l2982)?;
    ops::i64_store(vm, 0, l2984, 8u32, l2983)?;
    vm.set_mapped_i32(g_map, 1006usize, l2984)?;
    l2985 = 2228840i64;
    l2986 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2987 = s_i32_0;
    ops::i64_store(vm, 0, l2987, 0u32, l2985)?;
    ops::i64_store(vm, 0, l2987, 8u32, l2986)?;
    vm.set_mapped_i32(g_map, 1007usize, l2987)?;
    l2988 = 2228841i64;
    l2989 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2990 = s_i32_0;
    ops::i64_store(vm, 0, l2990, 0u32, l2988)?;
    ops::i64_store(vm, 0, l2990, 8u32, l2989)?;
    vm.set_mapped_i32(g_map, 1008usize, l2990)?;
    l2991 = 2228842i64;
    l2992 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2993 = s_i32_0;
    ops::i64_store(vm, 0, l2993, 0u32, l2991)?;
    ops::i64_store(vm, 0, l2993, 8u32, l2992)?;
    vm.set_mapped_i32(g_map, 1009usize, l2993)?;
    l2994 = 2228843i64;
    l2995 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2996 = s_i32_0;
    ops::i64_store(vm, 0, l2996, 0u32, l2994)?;
    ops::i64_store(vm, 0, l2996, 8u32, l2995)?;
    vm.set_mapped_i32(g_map, 1010usize, l2996)?;
    l2997 = 2228844i64;
    l2998 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2999 = s_i32_0;
    ops::i64_store(vm, 0, l2999, 0u32, l2997)?;
    ops::i64_store(vm, 0, l2999, 8u32, l2998)?;
    vm.set_mapped_i32(g_map, 1011usize, l2999)?;
    l3000 = 2228845i64;
    l3001 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3002 = s_i32_0;
    ops::i64_store(vm, 0, l3002, 0u32, l3000)?;
    ops::i64_store(vm, 0, l3002, 8u32, l3001)?;
    vm.set_mapped_i32(g_map, 1012usize, l3002)?;
    l3003 = 2228846i64;
    l3004 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3005 = s_i32_0;
    ops::i64_store(vm, 0, l3005, 0u32, l3003)?;
    ops::i64_store(vm, 0, l3005, 8u32, l3004)?;
    vm.set_mapped_i32(g_map, 1013usize, l3005)?;
    l3006 = 2228847i64;
    l3007 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3008 = s_i32_0;
    ops::i64_store(vm, 0, l3008, 0u32, l3006)?;
    ops::i64_store(vm, 0, l3008, 8u32, l3007)?;
    vm.set_mapped_i32(g_map, 1014usize, l3008)?;
    l3009 = 2228848i64;
    l3010 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3011 = s_i32_0;
    ops::i64_store(vm, 0, l3011, 0u32, l3009)?;
    ops::i64_store(vm, 0, l3011, 8u32, l3010)?;
    vm.set_mapped_i32(g_map, 1015usize, l3011)?;
    l3012 = 2228849i64;
    l3013 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3014 = s_i32_0;
    ops::i64_store(vm, 0, l3014, 0u32, l3012)?;
    ops::i64_store(vm, 0, l3014, 8u32, l3013)?;
    vm.set_mapped_i32(g_map, 1016usize, l3014)?;
    l3015 = 2228850i64;
    vm.deduct_1(host)?;
    l3016 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3017 = s_i32_0;
    ops::i64_store(vm, 0, l3017, 0u32, l3015)?;
    ops::i64_store(vm, 0, l3017, 8u32, l3016)?;
    vm.set_mapped_i32(g_map, 1017usize, l3017)?;
    l3018 = 2228851i64;
    l3019 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3020 = s_i32_0;
    ops::i64_store(vm, 0, l3020, 0u32, l3018)?;
    ops::i64_store(vm, 0, l3020, 8u32, l3019)?;
    vm.set_mapped_i32(g_map, 1018usize, l3020)?;
    l3021 = 2228852i64;
    l3022 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3023 = s_i32_0;
    ops::i64_store(vm, 0, l3023, 0u32, l3021)?;
    ops::i64_store(vm, 0, l3023, 8u32, l3022)?;
    vm.set_mapped_i32(g_map, 1019usize, l3023)?;
    l3024 = 2228853i64;
    l3025 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3026 = s_i32_0;
    ops::i64_store(vm, 0, l3026, 0u32, l3024)?;
    ops::i64_store(vm, 0, l3026, 8u32, l3025)?;
    vm.set_mapped_i32(g_map, 1020usize, l3026)?;
    l3027 = 2228854i64;
    l3028 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3029 = s_i32_0;
    ops::i64_store(vm, 0, l3029, 0u32, l3027)?;
    ops::i64_store(vm, 0, l3029, 8u32, l3028)?;
    vm.set_mapped_i32(g_map, 1021usize, l3029)?;
    l3030 = 2228855i64;
    l3031 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3032 = s_i32_0;
    ops::i64_store(vm, 0, l3032, 0u32, l3030)?;
    ops::i64_store(vm, 0, l3032, 8u32, l3031)?;
    vm.set_mapped_i32(g_map, 1022usize, l3032)?;
    l3033 = 2228856i64;
    l3034 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3035 = s_i32_0;
    ops::i64_store(vm, 0, l3035, 0u32, l3033)?;
    ops::i64_store(vm, 0, l3035, 8u32, l3034)?;
    vm.set_mapped_i32(g_map, 1023usize, l3035)?;
    l3036 = 2228857i64;
    l3037 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3038 = s_i32_0;
    ops::i64_store(vm, 0, l3038, 0u32, l3036)?;
    ops::i64_store(vm, 0, l3038, 8u32, l3037)?;
    vm.set_mapped_i32(g_map, 1024usize, l3038)?;
    l3039 = 2228858i64;
    l3040 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3041 = s_i32_0;
    ops::i64_store(vm, 0, l3041, 0u32, l3039)?;
    ops::i64_store(vm, 0, l3041, 8u32, l3040)?;
    vm.set_mapped_i32(g_map, 1025usize, l3041)?;
    l3042 = 2228859i64;
    l3043 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3044 = s_i32_0;
    ops::i64_store(vm, 0, l3044, 0u32, l3042)?;
    ops::i64_store(vm, 0, l3044, 8u32, l3043)?;
    vm.set_mapped_i32(g_map, 1026usize, l3044)?;
    l3045 = 2228860i64;
    l3046 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3047 = s_i32_0;
    ops::i64_store(vm, 0, l3047, 0u32, l3045)?;
    ops::i64_store(vm, 0, l3047, 8u32, l3046)?;
    vm.set_mapped_i32(g_map, 1027usize, l3047)?;
    l3048 = 2228861i64;
    l3049 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3050 = s_i32_0;
    ops::i64_store(vm, 0, l3050, 0u32, l3048)?;
    ops::i64_store(vm, 0, l3050, 8u32, l3049)?;
    vm.set_mapped_i32(g_map, 1028usize, l3050)?;
    l3051 = 2228862i64;
    l3052 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3053 = s_i32_0;
    ops::i64_store(vm, 0, l3053, 0u32, l3051)?;
    ops::i64_store(vm, 0, l3053, 8u32, l3052)?;
    vm.set_mapped_i32(g_map, 1029usize, l3053)?;
    l3054 = 2228863i64;
    l3055 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3056 = s_i32_0;
    ops::i64_store(vm, 0, l3056, 0u32, l3054)?;
    ops::i64_store(vm, 0, l3056, 8u32, l3055)?;
    vm.set_mapped_i32(g_map, 1030usize, l3056)?;
    l3057 = 2228864i64;
    l3058 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3059 = s_i32_0;
    ops::i64_store(vm, 0, l3059, 0u32, l3057)?;
    ops::i64_store(vm, 0, l3059, 8u32, l3058)?;
    vm.set_mapped_i32(g_map, 1031usize, l3059)?;
    l3060 = 2228865i64;
    l3061 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3062 = s_i32_0;
    ops::i64_store(vm, 0, l3062, 0u32, l3060)?;
    ops::i64_store(vm, 0, l3062, 8u32, l3061)?;
    vm.set_mapped_i32(g_map, 1032usize, l3062)?;
    l3063 = 2228866i64;
    l3064 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3065 = s_i32_0;
    ops::i64_store(vm, 0, l3065, 0u32, l3063)?;
    ops::i64_store(vm, 0, l3065, 8u32, l3064)?;
    vm.set_mapped_i32(g_map, 1033usize, l3065)?;
    l3066 = 2228867i64;
    vm.deduct_1(host)?;
    l3067 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3068 = s_i32_0;
    ops::i64_store(vm, 0, l3068, 0u32, l3066)?;
    ops::i64_store(vm, 0, l3068, 8u32, l3067)?;
    vm.set_mapped_i32(g_map, 1034usize, l3068)?;
    l3069 = 2228868i64;
    l3070 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3071 = s_i32_0;
    ops::i64_store(vm, 0, l3071, 0u32, l3069)?;
    ops::i64_store(vm, 0, l3071, 8u32, l3070)?;
    vm.set_mapped_i32(g_map, 1035usize, l3071)?;
    l3072 = 2228869i64;
    l3073 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3074 = s_i32_0;
    ops::i64_store(vm, 0, l3074, 0u32, l3072)?;
    ops::i64_store(vm, 0, l3074, 8u32, l3073)?;
    vm.set_mapped_i32(g_map, 1036usize, l3074)?;
    l3075 = 2228870i64;
    l3076 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3077 = s_i32_0;
    ops::i64_store(vm, 0, l3077, 0u32, l3075)?;
    ops::i64_store(vm, 0, l3077, 8u32, l3076)?;
    vm.set_mapped_i32(g_map, 1037usize, l3077)?;
    l3078 = 2228871i64;
    l3079 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3080 = s_i32_0;
    ops::i64_store(vm, 0, l3080, 0u32, l3078)?;
    ops::i64_store(vm, 0, l3080, 8u32, l3079)?;
    vm.set_mapped_i32(g_map, 1038usize, l3080)?;
    l3081 = 2228872i64;
    l3082 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3083 = s_i32_0;
    ops::i64_store(vm, 0, l3083, 0u32, l3081)?;
    ops::i64_store(vm, 0, l3083, 8u32, l3082)?;
    vm.set_mapped_i32(g_map, 1039usize, l3083)?;
    l3084 = 2228873i64;
    l3085 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3086 = s_i32_0;
    ops::i64_store(vm, 0, l3086, 0u32, l3084)?;
    ops::i64_store(vm, 0, l3086, 8u32, l3085)?;
    vm.set_mapped_i32(g_map, 1040usize, l3086)?;
    l3087 = 2228874i64;
    l3088 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3089 = s_i32_0;
    ops::i64_store(vm, 0, l3089, 0u32, l3087)?;
    ops::i64_store(vm, 0, l3089, 8u32, l3088)?;
    vm.set_mapped_i32(g_map, 1041usize, l3089)?;
    l3090 = 2228875i64;
    l3091 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3092 = s_i32_0;
    ops::i64_store(vm, 0, l3092, 0u32, l3090)?;
    ops::i64_store(vm, 0, l3092, 8u32, l3091)?;
    vm.set_mapped_i32(g_map, 1042usize, l3092)?;
    l3093 = 2228876i64;
    l3094 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3095 = s_i32_0;
    ops::i64_store(vm, 0, l3095, 0u32, l3093)?;
    ops::i64_store(vm, 0, l3095, 8u32, l3094)?;
    vm.set_mapped_i32(g_map, 1043usize, l3095)?;
    l3096 = 2228877i64;
    l3097 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3098 = s_i32_0;
    ops::i64_store(vm, 0, l3098, 0u32, l3096)?;
    ops::i64_store(vm, 0, l3098, 8u32, l3097)?;
    vm.set_mapped_i32(g_map, 1044usize, l3098)?;
    l3099 = 2228878i64;
    l3100 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3101 = s_i32_0;
    ops::i64_store(vm, 0, l3101, 0u32, l3099)?;
    ops::i64_store(vm, 0, l3101, 8u32, l3100)?;
    vm.set_mapped_i32(g_map, 1045usize, l3101)?;
    l3102 = 2228879i64;
    l3103 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3104 = s_i32_0;
    ops::i64_store(vm, 0, l3104, 0u32, l3102)?;
    ops::i64_store(vm, 0, l3104, 8u32, l3103)?;
    vm.set_mapped_i32(g_map, 1046usize, l3104)?;
    l3105 = 2228880i64;
    l3106 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3107 = s_i32_0;
    ops::i64_store(vm, 0, l3107, 0u32, l3105)?;
    ops::i64_store(vm, 0, l3107, 8u32, l3106)?;
    vm.set_mapped_i32(g_map, 1047usize, l3107)?;
    l3108 = 2228881i64;
    l3109 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3110 = s_i32_0;
    ops::i64_store(vm, 0, l3110, 0u32, l3108)?;
    ops::i64_store(vm, 0, l3110, 8u32, l3109)?;
    vm.set_mapped_i32(g_map, 1048usize, l3110)?;
    l3111 = 2228882i64;
    l3112 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3113 = s_i32_0;
    ops::i64_store(vm, 0, l3113, 0u32, l3111)?;
    ops::i64_store(vm, 0, l3113, 8u32, l3112)?;
    vm.set_mapped_i32(g_map, 1049usize, l3113)?;
    l3114 = 2228883i64;
    l3115 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3116 = s_i32_0;
    ops::i64_store(vm, 0, l3116, 0u32, l3114)?;
    ops::i64_store(vm, 0, l3116, 8u32, l3115)?;
    vm.set_mapped_i32(g_map, 1050usize, l3116)?;
    l3117 = 2228884i64;
    l3118 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3119 = s_i32_0;
    ops::i64_store(vm, 0, l3119, 0u32, l3117)?;
    ops::i64_store(vm, 0, l3119, 8u32, l3118)?;
    vm.set_mapped_i32(g_map, 1051usize, l3119)?;
    l3120 = 2228885i64;
    l3121 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3122 = s_i32_0;
    ops::i64_store(vm, 0, l3122, 0u32, l3120)?;
    ops::i64_store(vm, 0, l3122, 8u32, l3121)?;
    vm.set_mapped_i32(g_map, 1052usize, l3122)?;
    l3123 = 2228886i64;
    l3124 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3125 = s_i32_0;
    ops::i64_store(vm, 0, l3125, 0u32, l3123)?;
    ops::i64_store(vm, 0, l3125, 8u32, l3124)?;
    vm.set_mapped_i32(g_map, 1053usize, l3125)?;
    l3126 = 2229136i64;
    l3127 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3128 = s_i32_0;
    ops::i64_store(vm, 0, l3128, 0u32, l3126)?;
    ops::i64_store(vm, 0, l3128, 8u32, l3127)?;
    vm.set_mapped_i32(g_map, 1054usize, l3128)?;
    l3129 = 2229137i64;
    l3130 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3131 = s_i32_0;
    ops::i64_store(vm, 0, l3131, 0u32, l3129)?;
    ops::i64_store(vm, 0, l3131, 8u32, l3130)?;
    vm.set_mapped_i32(g_map, 1055usize, l3131)?;
    l3132 = 2229138i64;
    l3133 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3134 = s_i32_0;
    ops::i64_store(vm, 0, l3134, 0u32, l3132)?;
    ops::i64_store(vm, 0, l3134, 8u32, l3133)?;
    vm.set_mapped_i32(g_map, 1056usize, l3134)?;
    l3135 = 2229139i64;
    l3136 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3137 = s_i32_0;
    ops::i64_store(vm, 0, l3137, 0u32, l3135)?;
    ops::i64_store(vm, 0, l3137, 8u32, l3136)?;
    vm.set_mapped_i32(g_map, 1057usize, l3137)?;
    l3138 = 2229140i64;
    l3139 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3140 = s_i32_0;
    ops::i64_store(vm, 0, l3140, 0u32, l3138)?;
    ops::i64_store(vm, 0, l3140, 8u32, l3139)?;
    vm.set_mapped_i32(g_map, 1058usize, l3140)?;
    l3141 = 2229141i64;
    l3142 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3143 = s_i32_0;
    ops::i64_store(vm, 0, l3143, 0u32, l3141)?;
    ops::i64_store(vm, 0, l3143, 8u32, l3142)?;
    vm.set_mapped_i32(g_map, 1059usize, l3143)?;
    l3144 = 2229142i64;
    l3145 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3146 = s_i32_0;
    ops::i64_store(vm, 0, l3146, 0u32, l3144)?;
    ops::i64_store(vm, 0, l3146, 8u32, l3145)?;
    vm.set_mapped_i32(g_map, 1060usize, l3146)?;
    l3147 = 2229143i64;
    l3148 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3149 = s_i32_0;
    ops::i64_store(vm, 0, l3149, 0u32, l3147)?;
    ops::i64_store(vm, 0, l3149, 8u32, l3148)?;
    vm.set_mapped_i32(g_map, 1061usize, l3149)?;
    l3150 = 2229144i64;
    l3151 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3152 = s_i32_0;
    ops::i64_store(vm, 0, l3152, 0u32, l3150)?;
    ops::i64_store(vm, 0, l3152, 8u32, l3151)?;
    vm.set_mapped_i32(g_map, 1062usize, l3152)?;
    l3153 = 2229145i64;
    l3154 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3155 = s_i32_0;
    ops::i64_store(vm, 0, l3155, 0u32, l3153)?;
    ops::i64_store(vm, 0, l3155, 8u32, l3154)?;
    vm.set_mapped_i32(g_map, 1063usize, l3155)?;
    l3156 = 2229392i64;
    l3157 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3158 = s_i32_0;
    ops::i64_store(vm, 0, l3158, 0u32, l3156)?;
    ops::i64_store(vm, 0, l3158, 8u32, l3157)?;
    vm.set_mapped_i32(g_map, 1064usize, l3158)?;
    l3159 = 2229648i64;
    l3160 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3161 = s_i32_0;
    ops::i64_store(vm, 0, l3161, 0u32, l3159)?;
    ops::i64_store(vm, 0, l3161, 8u32, l3160)?;
    vm.set_mapped_i32(g_map, 1065usize, l3161)?;
    l3162 = 2229649i64;
    l3163 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3164 = s_i32_0;
    ops::i64_store(vm, 0, l3164, 0u32, l3162)?;
    ops::i64_store(vm, 0, l3164, 8u32, l3163)?;
    vm.set_mapped_i32(g_map, 1066usize, l3164)?;
    l3165 = 2229650i64;
    l3166 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3167 = s_i32_0;
    ops::i64_store(vm, 0, l3167, 0u32, l3165)?;
    ops::i64_store(vm, 0, l3167, 8u32, l3166)?;
    vm.set_mapped_i32(g_map, 1067usize, l3167)?;
    l3168 = 2229904i64;
    l3169 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3170 = s_i32_0;
    ops::i64_store(vm, 0, l3170, 0u32, l3168)?;
    ops::i64_store(vm, 0, l3170, 8u32, l3169)?;
    vm.set_mapped_i32(g_map, 1068usize, l3170)?;
    l3171 = 2229905i64;
    l3172 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3173 = s_i32_0;
    ops::i64_store(vm, 0, l3173, 0u32, l3171)?;
    ops::i64_store(vm, 0, l3173, 8u32, l3172)?;
    vm.set_mapped_i32(g_map, 1069usize, l3173)?;
    l3174 = 2229906i64;
    l3175 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3176 = s_i32_0;
    ops::i64_store(vm, 0, l3176, 0u32, l3174)?;
    ops::i64_store(vm, 0, l3176, 8u32, l3175)?;
    vm.set_mapped_i32(g_map, 1070usize, l3176)?;
    l3177 = 2229907i64;
    l3178 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3179 = s_i32_0;
    ops::i64_store(vm, 0, l3179, 0u32, l3177)?;
    ops::i64_store(vm, 0, l3179, 8u32, l3178)?;
    vm.set_mapped_i32(g_map, 1071usize, l3179)?;
    l3180 = 2229908i64;
    l3181 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3182 = s_i32_0;
    ops::i64_store(vm, 0, l3182, 0u32, l3180)?;
    ops::i64_store(vm, 0, l3182, 8u32, l3181)?;
    vm.set_mapped_i32(g_map, 1072usize, l3182)?;
    vm.set_mapped_i32(g_map, 1073usize, -1i32)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_f12833e56236(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l3)) != 0 {
                break 'blk_1;
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l2, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l5 = 0i32;
                    return Ok(l5);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l6 = 1i32;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_0f40f511d407(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l2, 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l3, host)?;
            l4 = s_i32_0;
            l5 = 0i64;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l5, l3)) != 0 {
                        break 'blk_2;
                    }
                    s_i64_3 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l5, 1i64, host)?;
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l1, l5, s_i64_3, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l5, 1i64, host)?;
                    l5 = s_i64_0;
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
            l6 = s_i32_0;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l7 = s_i32_0;
    l8 = 0i64;
    l9 = 0i64;
    'blk_4: {
        if ops::i64_le_u(l2, l3) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, l2, host)?;
            l10 = s_i64_0;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_le_u(l9, l10)) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l1, l9, l0, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l1, l8, l9, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l9, l2, host)?;
                            l9 = s_i64_0;
                            l8 = l9;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l9, 1i64, host)?;
                            l9 = s_i64_0;
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l1, l8, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_6a30f6df37b1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l2, 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            l4 = l3;
            return Ok(l4);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, 1i64, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, ops::i64_extend_i32_u(s_i32_1), host)?;
    l5 = s_i64_0;
    l6 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                break 'blk_2;
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l6, host)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, ops::i64_extend_i32_u(s_i32_1), host)?;
            l5 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l5, host)?;
    l7 = s_i32_0;
    l6 = 0i64;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                break 'blk_4;
            }
            'blk_6: {
                if ops::i64_gt_u(l6, 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l7, l0, host)?;
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l7, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l7, host)?;
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_3ce1aa102796(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
        } else {
            s_i32_0 = l2;
        }
    }
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_9ec8924a3bf0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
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
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_and(s_i32_1, 255i32), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_1bb4f7670e80(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            'blk_2: {
                if ops::i64_ge_u(s_i64_0, 8589934592i64) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
                    s_i32_0 = ops::i64_le_u(s_i64_0, 17179869183i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_7f97aa32234a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = -3750763034362895579i64;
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
                s_i64_1 = ops::i64_load(vm, 0, l6, 0u32)?;
                l1 = ops::i64_mul(ops::i64_xor(l1, s_i64_1), 1099511628211i64);
                s_i64_1 = ops::i64_load(vm, 0, l6, 8u32)?;
                l1 = ops::i64_mul(ops::i64_xor(l1, s_i64_1), 1099511628211i64);
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l1, 32i32, host)?;
    l7 = ops::i64_xor(l1, s_i64_1);
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_a33941d6c0f0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l1, 32i32, host)?;
    s_i64_0 = ops::i64_xor(l1, s_i64_1);
    s_i64_1 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = ops::i64_and(ops::i64_xor(s_i64_0, s_i64_1), 63i64);
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_39f2c9bbbbe5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
            if ops::i32_eqz(ops::i64_lt_u(l3, 64i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_b10680a1330d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l7 = 1i32;
                        return Ok(l7);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = 0i32;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_26ece0822119(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    l3 = l1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 16u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_99cfc69107b8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
    let __t0 = s_i32_0;
    let __t1 = l1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_99cfc69107b8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_99cfc69107b8_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_91990dffe5b7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l1, host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
    l5 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 64i64, host)?;
    l6 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l6, l0, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l6, l3, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l6, host)?;
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_d613b9a60950(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l1 = s_i32_0;
            ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
            ops::i32_store(vm, 0, l1, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l1, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l1, 16u32, 48i32)?;
            l2 = l1;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 10i64, host)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 40i64, host)?;
    l5 = s_i32_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, s_i32_1, host)?;
            if ops::i32_eqz(ops::i32_eqz(s_i32_0)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l3, host)?;
            l6 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l6, 8u32)?;
            s_i64_2 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, s_i32_2, host)?;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, 48i64, s_i64_2, host)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l5, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l4 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l5, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l9 = ops::i64_extend_i32_u(s_i32_0);
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l9, 0i64)) != 0 {
                break 'blk_4;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l7, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, s_i32_1, host)?;
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l8, host)?;
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_aba546dd53fc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 3342336i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
            l2 = s_i32_0;
            ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
            ops::i32_store(vm, 0, l2, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l2, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l2, 16u32, 108i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l2, s_i32_1, host)?;
            l3 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 2228224i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l4, 16u32, 102i32)?;
            s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 2228224i64, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1, s_i32_2, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
            l5 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 1114112i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 1114112i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1, s_i32_1, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l6, 16u32, 117i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, s_i32_1, host)?;
    l7 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
    }

    #[inline(never)]
    pub fn f_aba546dd53fc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_aba546dd53fc_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e7575d21082e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 65i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, 90i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 97i32, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, 122i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, 95i32, host)?;
                        }
                    }
                }
            }
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 48i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, 57i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l6 = s_i32_0;
            'blk_9: {
                if ops::i64_eq(l3, 0i64) != 0 {
                    'blk_10: {
                        if ops::i32_eqz(l5) != 0 {
                            l7 = 0i32;
                            return Ok(l7);
                        } else {
                        }
                    }
                } else {
                    'blk_11: {
                        if ops::i32_eqz(l5) != 0 {
                            s_i32_0 = ops::i32_eqz(l6);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l8 = 0i32;
                            return Ok(l8);
                        } else {
                        }
                    }
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l9 = 1i32;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_a94409deb1be(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    l3 = l1;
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
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, s_i32_1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, s_i32_1, host)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l7, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_5e8dd6375975(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_609d5a026526(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l3 = s_i32_0;
    l4 = ops::i64_add(l1, 1i64);
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            'blk_2: {
                if ops::i64_lt_u(l4, l2) != 0 {
                    s_i32_2 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_0 = 3i64;
        } else {
            s_i64_0 = 2i64;
        }
    }
    l5 = s_i64_0;
    l6 = ops::i64_add(l1, l5);
    'blk_4: {
        if ops::i64_gt_u(l6, l2) != 0 {
            s_i64_0 = l2;
        } else {
            s_i64_0 = l6;
        }
    }
    l7 = s_i64_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_c87351ab1df5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l4 = s_i32_0;
            l5 = 0i32;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l4, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l4, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    l5 = s_i32_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l4, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l4, s_i32_1);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            l5 = s_i32_0;
                        } else {
                            l6 = l3;
                            return Ok(l6);
                        }
                    }
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            l7 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    l8 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_eq(l8, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l8, s_i32_1);
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l3, l2, host)?;
                            l3 = s_i64_0;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, 1i64, host)?;
                            l3 = s_i64_0;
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
    pub fn f_680502846873(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, 0i64, host)?;
    l1 = s_i64_0;
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_2 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l1, ops::i64_extend_i32_u(s_i32_2), host)?;
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_a137ad0c3e52(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l5 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l5, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l5, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l4, l3, host)?;
                    l4 = s_i64_0;
                } else {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                    'blk_5: {
                        if ops::i32_eq(l5, l2) != 0 {
                            l6 = l4;
                            return Ok(l6);
                        } else {
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l7 = l4;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_a52862eaffdf_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l6 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(l6, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eq(l5, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l5, s_i32_1);
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            let __t0 = l0;
            let __t1 = l1;
            let __t2 = l6;
            return dispatch.tail_step_p_i32_i64_i32_ret_i64(c_map, 2usize, __t0, __t1, __t2);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
    l7 = s_i64_0;
    l8 = 1i64;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            'blk_6: {
                if ops::i64_lt_u(l7, l4) != 0 {
                    s_i32_0 = ops::i64_gt_u(l8, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l7, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 5usize, l0, l7, l4, host)?;
                    l7 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, l2, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l8, 1i64, host)?;
                            l8 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 1i64, host)?;
                            l7 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, l3, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l8, 1i64, host)?;
                                    l8 = s_i64_0;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 1i64, host)?;
                                    l7 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    'blk_11: {
                                        if ops::i32_eq(l10, s_i32_1) != 0 {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 1i64, host)?;
                                            l7 = s_i64_0;
                                            'blk_12: {
                                                'blk_13: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_eqz(ops::i64_lt_u(l7, l4)) != 0 {
                                                        break 'blk_12;
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l7, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                                    l11 = s_i32_0;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 1i64, host)?;
                                                    l7 = s_i64_0;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                                    'blk_14: {
                                                        if ops::i32_eq(l11, s_i32_1) != 0 {
                                                            break 'blk_12;
                                                        } else {
                                                        }
                                                    }
                                                    continue 'blk_13;
                                                    break 'blk_13;
                                                }
                                            }
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                            'blk_15: {
                                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                                                }
                                            }
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                                    'blk_17: {
                                                        if ops::i32_eq(l10, s_i32_1) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                                            s_i32_0 = ops::i32_eq(l10, s_i32_1);
                                                        }
                                                    }
                                                }
                                            }
                                            'blk_18: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l7, host)?;
                                                    l7 = s_i64_0;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                                    'blk_19: {
                                                        if ops::i32_eq(l10, s_i32_1) != 0 {
                                                            s_i32_2 = vm.get_mapped_i32(g_map, 11usize)?;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l7, s_i32_2, host)?;
                                                            l7 = s_i64_0;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                                            'blk_20: {
                                                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                                                    s_i32_2 = vm.get_mapped_i32(g_map, 12usize)?;
                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
                                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l7, s_i32_2, host)?;
                                                                    l7 = s_i64_0;
                                                                } else {
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 1i64, host)?;
                                                                    l7 = s_i64_0;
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
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l12 = l7;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l12));
    }

    #[inline(never)]
    pub fn f_a52862eaffdf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_a52862eaffdf_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c1aee1da8ccd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l1, l2, host)?;
    l9 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l10 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l10, l3) != 0 {
                    l11 = 0i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    l12 = s_i32_0;
                    l13 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l11)?;
                    ops::i32_store(vm, 0, l14, 4u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    return Ok(l15);
                } else {
                }
            }
            l16 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l10, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l17 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 1i64, host)?;
            l18 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l16)?;
            ops::i32_store(vm, 0, l19, 4u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l21 = s_i64_0;
            'blk_5: {
                if ops::i64_ge_u(l21, l3) != 0 {
                    l22 = 0i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    l23 = s_i32_0;
                    l24 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store8(vm, 0, l25, 0u32, l22)?;
                    ops::i32_store(vm, 0, l25, 4u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    return Ok(l26);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l21, l2, host)?;
            l27 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l27, s_i32_1, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 2i64, host)?;
                    l28 = s_i64_0;
                    'blk_7: {
                        if ops::i64_ge_u(l28, l3) != 0 {
                            l29 = 0i32;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l30 = s_i32_0;
                            l31 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store8(vm, 0, l32, 0u32, l29)?;
                            ops::i32_store(vm, 0, l32, 4u32, l30)?;
                            ops::i64_store(vm, 0, l32, 8u32, l31)?;
                            l33 = l32;
                            return Ok(l33);
                        } else {
                        }
                    }
                    l34 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l28, l2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    l35 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l28, 1i64, host)?;
                    l36 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l34)?;
                    ops::i32_store(vm, 0, l37, 4u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    return Ok(l38);
                } else {
                }
            }
            l39 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l27, host)?;
            l40 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l21, 1i64, host)?;
            l41 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l39)?;
            ops::i32_store(vm, 0, l42, 4u32, l40)?;
            ops::i64_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            return Ok(l43);
        } else {
        }
    }
    l44 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l9, host)?;
    l45 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
    l46 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i32_store8(vm, 0, l47, 0u32, l44)?;
    ops::i32_store(vm, 0, l47, 4u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    l48 = l47;
    return Ok(l48);
    }

    #[inline(never)]
    pub fn f_450bd0cd40b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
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
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l5 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l2)?;
            ops::i32_store8(vm, 0, l6, 1u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l11 = s_i32_0;
            l12 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l9)?;
            ops::i32_store8(vm, 0, l13, 1u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    l15 = 1i32;
    l16 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l17 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
    l18 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store8(vm, 0, l19, 0u32, l15)?;
    ops::i32_store8(vm, 0, l19, 1u32, l16)?;
    ops::i32_store(vm, 0, l19, 4u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_7ebd27c3a341(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = l1;
    l4 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l3, l2) != 0 {
                    s_i32_0 = ops::i64_gt_u(l4, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
            l3 = s_i64_0;
            'blk_4: {
                if ops::i64_ge_u(l3, l2) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
            l6 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l6, 2576i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_6: {
                        if ops::i32_eq(l6, 2577i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_7: {
                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
                                }
                            }
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                    l3 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_eq(l6, s_i32_1) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_3 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                            l3 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                            l4 = s_i64_0;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_10: {
                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                                    s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_3 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, s_i64_1, s_i32_2, s_i32_3, host)?;
                                    l3 = s_i64_0;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_11: {
                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l6, s_i32_1);
                                        }
                                    }
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                                            l3 = s_i64_0;
                                            'blk_13: {
                                                if ops::i64_lt_u(l3, l2) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l3, host)?;
                                                            l7 = s_i32_0;
                                                            s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                                                            l3 = s_i64_0;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l3, host)?;
                                                            l8 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                                                            'blk_15: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                                                                    l3 = s_i64_0;
                                                                } else {
                                                                }
                                                            }
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                            l4 = s_i64_0;
                                        } else {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                                            l3 = s_i64_0;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                            l4 = s_i64_0;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = l3;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_49b524e160a3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l1, 16u32, 47i32)?;
    let __t0 = l1;
    let __t1 = l0;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_49b524e160a3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_49b524e160a3_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2635209dfc34(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_1;
            }
            l4 = l3;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    'blk_5: {
                        if ops::i64_lt_u(l4, l1) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 47i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_3;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            'blk_6: {
                if ops::i64_gt_u(l4, l3) != 0 {
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l0, l3, l4, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, s_i32_1, host)?;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_a5db2be81b5f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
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
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l1, host)?;
    l4 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
    'blk_1: {
        if ops::i64_ge_u(s_i64_0, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l4, l2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, s_i64_1, l2, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l5)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 2i64, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
    l4 = s_i64_0;
    'blk_4: {
        if ops::i64_ge_u(l4, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l4, l2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            l14 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l11)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
    l4 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
    'blk_6: {
        if ops::i64_lt_u(s_i64_0, l3) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l4, l2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, s_i64_1, l2, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 2i64, host)?;
            l4 = s_i64_0;
            'blk_9: {
                if ops::i64_lt_u(l4, l3) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l4, l2, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 4i64, host)?;
    l17 = s_i32_0;
    l18 = 0i32;
    l19 = 0i32;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l18)) != 0 {
                break 'blk_11;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l4, host)?;
            l4 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l4, l3) != 0 {
                    l19 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l4, l2, host)?;
            l20 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, s_i32_1, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                    l18 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, s_i32_1, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
                            l4 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
                    'blk_16: {
                        if ops::i64_ge_u(s_i64_0, l3) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l4, l2, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, s_i64_1, l2, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                }
                            }
                        }
                    }
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l19 = 1i32;
                            break 'blk_11;
                        } else {
                        }
                    }
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 2i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l19 = 1i32;
                            break 'blk_11;
                        } else {
                        }
                    }
                    s_i64_1 = ops::i64_load(vm, 0, l21, 16u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    l22 = s_i64_0;
                    'blk_21: {
                        if ops::i64_ge_u(l22, l3) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l22, l2, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            l19 = 1i32;
                            break 'blk_11;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    l25 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l26 = s_i32_0;
                    l27 = 0i32;
                    'blk_23: {
                        'blk_24: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l27, l26) != 0 {
                                break 'blk_23;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l25, ops::i32_mul(l27, 4i32)), 0u32)?;
                            l28 = s_i32_0;
                            'blk_25: {
                                s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
                                'blk_26: {
                                    if ops::i64_eq(s_i64_0, 0i64) != 0 {
                                        s_i64_0 = ops::i64_load(vm, 0, l28, 0u32)?;
                                        s_i32_0 = ops::i64_le_u(s_i64_0, 255i64);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_27: {
                                    if s_i32_0 != 0 {
                                        s_i64_1 = ops::i64_load(vm, 0, l28, 0u32)?;
                                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, s_i64_1, host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l23, s_i32_1, host)?;
                                    } else {
                                    }
                                }
                            }
                            l27 = ops::i32_add(l27, 1i32);
                            continue 'blk_24;
                            break 'blk_24;
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l23, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l17, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l22, 1i64, host)?;
                    l4 = s_i64_0;
                }
            }
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l17, host)?;
    l29 = s_i32_0;
    'blk_28: {
        if l19 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_29: {
        if s_i32_0 != 0 {
            l30 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            l33 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l30)?;
            ops::i32_store(vm, 0, l34, 4u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            return Ok(l35);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l4, host)?;
    l4 = s_i64_0;
    'blk_30: {
        if ops::i64_ge_u(l4, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l4, l2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_31: {
        if s_i32_0 != 0 {
            l36 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            l39 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l36)?;
            ops::i32_store(vm, 0, l40, 4u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            return Ok(l41);
        } else {
        }
    }
    l42 = 1i32;
    vm.deduct_1(host)?;
    l43 = l29;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
    l44 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store8(vm, 0, l45, 0u32, l42)?;
    ops::i32_store(vm, 0, l45, 4u32, l43)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    l46 = l45;
    return Ok(l46);
    }

    #[inline(never)]
    pub fn f_85dc8512c31d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l4 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, 0i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
        } else {
        }
    }
    l5 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_3;
            }
            'blk_5: {
                if ops::i64_gt_u(l5, 0i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l5, host)?;
            l6 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l5, host)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
                }
            }
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, 1i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l7, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, 2i32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, s_i32_1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l7, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l6, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_1, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
                        }
                    }
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l4, host)?;
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_ff8cce07e6e3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eq(l0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_3: {
                        if ops::i32_eq(l0, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l0, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_6bee46ec6726(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_7: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_9: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_11: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_12: {
                if ops::i32_eq(l0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l0, s_i32_1);
                }
            }
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            return Ok(l7);
        } else {
        }
    }
    'blk_14: {
        if l1 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_ae224ab67846(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eq(l0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_3: {
                        if ops::i32_eq(l0, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l0, s_i32_1);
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
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_400b7d20d703(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    l2 = 0i64;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l5, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 2i64, host)?;
                    l2 = s_i64_0;
                    'blk_4: {
                        if ops::i64_gt_u(l2, l1) != 0 {
                            l2 = l1;
                        } else {
                        }
                    }
                    l3 = 0i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l5, s_i32_1) != 0 {
                            l6 = 1i32;
                            return Ok(l6);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_6: {
                                if ops::i32_eq(l5, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l5, s_i32_1);
                                }
                            }
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    'blk_8: {
                                        if ops::i32_eq(l5, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l5, s_i32_1);
                                        }
                                    }
                                }
                            }
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l2, host)?;
                                    l2 = s_i64_0;
                                    l3 = 0i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    'blk_10: {
                                        if ops::i32_eq(l5, s_i32_1) != 0 {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
                                            l2 = s_i64_0;
                                            'blk_11: {
                                                'blk_12: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                                        break 'blk_11;
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                    l7 = s_i32_0;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
                                                    l2 = s_i64_0;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                                    'blk_13: {
                                                        if ops::i32_eq(l7, s_i32_1) != 0 {
                                                            break 'blk_11;
                                                        } else {
                                                        }
                                                    }
                                                    continue 'blk_12;
                                                    break 'blk_12;
                                                }
                                            }
                                            l3 = 0i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                            'blk_14: {
                                                if ops::i32_eq(l5, s_i32_1) != 0 {
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                                                    s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l2, s_i32_2, s_i32_3, host)?;
                                                    l2 = s_i64_0;
                                                    l3 = 0i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                                    'blk_15: {
                                                        if ops::i32_eq(l5, s_i32_1) != 0 {
                                                            s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
                                                            s_i32_3 = vm.get_mapped_i32(g_map, 11usize)?;
                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l2, s_i32_2, s_i32_3, host)?;
                                                            l2 = s_i64_0;
                                                            l3 = 0i32;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                            'blk_16: {
                                                                if ops::i32_ne(l5, s_i32_1) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l5, 0i32, host)?;
                                                                    'blk_17: {
                                                                        if s_i32_0 != 0 {
                                                                            l8 = 1i32;
                                                                            return Ok(l8);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                                                    l3 = ops::i32_eq(l5, s_i32_1);
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
                                                                    l2 = s_i64_0;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
                                                                    l9 = s_i32_0;
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                                    'blk_18: {
                                                                        if ops::i32_ne(l9, s_i32_1) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l9, l3, host)?;
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_19: {
                                                                        if s_i32_0 != 0 {
                                                                            l10 = 1i32;
                                                                            return Ok(l10);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l3 = 0i32;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
                                                                    l2 = s_i64_0;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l11 = 0i32;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_d029db27a684(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l3, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_4: {
                        if ops::i32_eq(l3, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l3, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            return Ok(l4);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(l3, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l3, s_i32_1);
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            return Ok(l5);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_9: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l3, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l3, s_i32_1);
                }
            }
        }
    }
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_194fd032cdf0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l3 = 1i32;
            return Ok(l3);
        } else {
        }
    }
    'blk_3: {
        if ops::i64_lt_u(l1, 5i64) != 0 {
            l4 = 0i32;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 1i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 2i64, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = 3i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l1)) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l6, 2i64, host)?;
                    l6 = s_i64_0;
                    'blk_10: {
                        if ops::i64_gt_u(l6, l1) != 0 {
                            l8 = 0i32;
                            return Ok(l8);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_11: {
                        if ops::i32_eq(l7, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l6, 1i64, host)?;
                            l9 = ops::i64_eq(s_i64_0, l1);
                            return Ok(l9);
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l6, 1i64, host)?;
                            l6 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l10 = 0i32;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_2be6138f677e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l0 = 0i32;
    l1 = 0i32;
    l2 = 1i32;
    l3 = 0i32;
    l4 = 0i32;
    l5 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    l8 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l10 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    l12 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    l18 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    l20 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    l22 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l23 = s_i32_0;
    ops::i32_store8(vm, 0, l23, 0u32, l0)?;
    ops::i32_store8(vm, 0, l23, 1u32, l1)?;
    ops::i32_store8(vm, 0, l23, 2u32, l2)?;
    ops::i32_store8(vm, 0, l23, 3u32, l3)?;
    ops::i32_store8(vm, 0, l23, 4u32, l4)?;
    ops::i32_store8(vm, 0, l23, 5u32, l5)?;
    ops::i32_store(vm, 0, l23, 8u32, l6)?;
    ops::i32_store(vm, 0, l23, 12u32, l8)?;
    ops::i32_store(vm, 0, l23, 16u32, l10)?;
    ops::i32_store(vm, 0, l23, 20u32, l12)?;
    ops::i32_store(vm, 0, l23, 24u32, l14)?;
    ops::i32_store(vm, 0, l23, 28u32, l16)?;
    ops::i32_store(vm, 0, l23, 32u32, l18)?;
    ops::i32_store(vm, 0, l23, 36u32, l20)?;
    ops::i32_store(vm, 0, l23, 40u32, l22)?;
    l24 = l23;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_738f5dac2f7b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l3 = s_i32_0;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
            l6 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l6, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l4, l2, host)?;
                    l4 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l6, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l6, s_i32_1);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_7: {
                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
                                }
                            }
                        }
                    }
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
                            l4 = s_i64_0;
                            'blk_9: {
                                if ops::i64_gt_u(l4, l2) != 0 {
                                    l4 = l2;
                                } else {
                                }
                            }
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_10: {
                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
                                    'blk_11: {
                                        'blk_12: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                                break 'blk_11;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                            l7 = s_i32_0;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                            l4 = s_i64_0;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_13: {
                                                if ops::i32_eq(l7, s_i32_1) != 0 {
                                                    break 'blk_11;
                                                } else {
                                                }
                                            }
                                            continue 'blk_12;
                                            break 'blk_12;
                                        }
                                    }
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_14: {
                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l4, s_i32_2, s_i32_3, host)?;
                                            l4 = s_i64_0;
                                            'blk_15: {
                                                if ops::i64_gt_u(l4, l2) != 0 {
                                                    l4 = l2;
                                                } else {
                                                }
                                            }
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_16: {
                                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
                                                    s_i32_3 = vm.get_mapped_i32(g_map, 11usize)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l4, s_i32_2, s_i32_3, host)?;
                                                    l4 = s_i64_0;
                                                    'blk_17: {
                                                        if ops::i64_gt_u(l4, l2) != 0 {
                                                            l4 = l2;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                    'blk_18: {
                                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, s_i64_1, host)?;
                                                            l4 = s_i64_0;
                                                            'blk_19: {
                                                                if ops::i64_lt_u(l4, l2) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                                    l8 = s_i32_0;
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    'blk_20: {
                                                                        if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                                                            l4 = s_i64_0;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            'blk_21: {
                                                                                if ops::i32_ne(l8, s_i32_1) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
                                                                                    l9 = s_i32_0;
                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
                                                                                    'blk_22: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                                                                                            l10 = s_i32_0;
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l10, s_i32_1, host)?;
                                                                                            'blk_23: {
                                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l10, s_i32_1, host)?;
                                                                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                                                } else {
                                                                                                    s_i32_0 = 0i32;
                                                                                                }
                                                                                            }
                                                                                            'blk_24: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, l10, host)?;
                                                                                                } else {
                                                                                                }
                                                                                            }
                                                                                            s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
                                                                                            l4 = s_i64_0;
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            'blk_25: {
                                                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    'blk_26: {
                                                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            'blk_27: {
                                                                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                    'blk_28: {
                                                                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                            'blk_29: {
                                                                                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                                                                                    s_i32_0 = 1i32;
                                                                                                } else {
                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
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
                                                            'blk_30: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                                                    l4 = s_i64_0;
                                                                    'blk_31: {
                                                                        if ops::i64_lt_u(l4, l2) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_32: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
                                                                            l11 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                                                                            'blk_33: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, s_i32_1, host)?;
                                                                                    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
                                                                                    l4 = s_i64_0;
                                                                                } else {
                                                                                }
                                                                            }
                                                                        } else {
                                                                        }
                                                                    }
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    'blk_34: {
                                                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                                                            l4 = s_i64_0;
                                                                            'blk_35: {
                                                                                if ops::i64_lt_u(l4, l2) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 23usize)?;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                                                                                    'blk_36: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                                                                            l4 = s_i64_0;
                                                                                        } else {
                                                                                            l12 = l4;
                                                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 13usize, l0, l12, host)?;
                                                                                            l13 = s_i64_0;
                                                                                            vm.enter_call()?;
                                                                                            let __call_res = Self::f_738f5dac2f7b(vm, dispatch, g_map, c_map, l0, l12, l13, host);
                                                                                            vm.exit_call();
                                                                                            s_i32_1 = __call_res?;
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l3, s_i32_1, host)?;
                                                                                            l4 = l13;
                                                                                        }
                                                                                    }
                                                                                    'blk_37: {
                                                                                        if ops::i64_lt_u(l4, l2) != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                                                                        } else {
                                                                                            s_i32_0 = 0i32;
                                                                                        }
                                                                                    }
                                                                                    'blk_38: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
                                                                                            l14 = s_i32_0;
                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
                                                                                            'blk_39: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i32_1 = ops::i32_load(vm, 0, l14, 4u32)?;
                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, s_i32_1, host)?;
                                                                                                    s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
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
                                                                        } else {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                                                            l4 = s_i64_0;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l3, host)?;
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_c1817faff29c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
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
            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l8, s_i32_1) != 0 {
                            l4 = 1i32;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l6, l2, host)?;
                    l6 = s_i64_0;
                    l5 = 0i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_6: {
                        if ops::i32_eq(l8, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l8, s_i32_1);
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_8: {
                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                                }
                            }
                        }
                    }
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l6, host)?;
                            l6 = s_i64_0;
                            l5 = 0i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_10: {
                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                    l6 = s_i64_0;
                                    'blk_11: {
                                        'blk_12: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                                                break 'blk_11;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                            l9 = s_i32_0;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                            l6 = s_i64_0;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_13: {
                                                if ops::i32_eq(l9, s_i32_1) != 0 {
                                                    break 'blk_11;
                                                } else {
                                                }
                                            }
                                            continue 'blk_12;
                                            break 'blk_12;
                                        }
                                    }
                                    l5 = 0i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_14: {
                                        if ops::i32_eq(l8, s_i32_1) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l6, s_i32_2, s_i32_3, host)?;
                                            l6 = s_i64_0;
                                            l5 = 0i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_15: {
                                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                                    l4 = 1i32;
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
                                                    s_i32_3 = vm.get_mapped_i32(g_map, 11usize)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l6, s_i32_2, s_i32_3, host)?;
                                                    l6 = s_i64_0;
                                                    l5 = 0i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                    'blk_16: {
                                                        if ops::i32_ne(l8, s_i32_1) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l8, 0i32, host)?;
                                                            'blk_17: {
                                                                if s_i32_0 != 0 {
                                                                    l4 = 1i32;
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            'blk_18: {
                                                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                                                                }
                                                            }
                                                            'blk_19: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                                                    l10 = s_i64_0;
                                                                    'blk_20: {
                                                                        if ops::i64_lt_u(l10, l2) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l10, host)?;
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_21: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l10, host)?;
                                                                            l11 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                                                                            'blk_22: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, s_i32_1, host)?;
                                                                                } else {
                                                                                }
                                                                            }
                                                                        } else {
                                                                        }
                                                                    }
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    'blk_23: {
                                                                        if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            'blk_24: {
                                                                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                    'blk_25: {
                                                                                        if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                            s_i32_0 = ops::i32_eq(l8, s_i32_1);
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    'blk_26: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 2i64, host)?;
                                                                            l12 = s_i64_0;
                                                                            'blk_27: {
                                                                                if ops::i64_lt_u(l12, l2) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l12, host)?;
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                                                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                                } else {
                                                                                    s_i32_0 = 0i32;
                                                                                }
                                                                            }
                                                                            'blk_28: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l12, host)?;
                                                                                    l13 = s_i32_0;
                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                                                                                    'blk_29: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, s_i32_1, host)?;
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                }
                                                                            }
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            'blk_30: {
                                                                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 3i64, host)?;
                                                                                    l14 = s_i64_0;
                                                                                    'blk_31: {
                                                                                        if ops::i64_lt_u(l14, l2) != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l14, host)?;
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                                        } else {
                                                                                            s_i32_0 = 0i32;
                                                                                        }
                                                                                    }
                                                                                    'blk_32: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l14, host)?;
                                                                                            l15 = s_i32_0;
                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                                                                                            'blk_33: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, s_i32_1, host)?;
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
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            l5 = ops::i32_eq(l8, s_i32_1);
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                                            l6 = s_i64_0;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l7, host)?;
                                                            l16 = s_i32_0;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                            'blk_34: {
                                                                if ops::i32_ne(l16, s_i32_1) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l16, l5, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_35: {
                                                                if s_i32_0 != 0 {
                                                                    l4 = 1i32;
                                                                } else {
                                                                }
                                                            }
                                                            l5 = 0i32;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                                            l6 = s_i64_0;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l3, host)?;
    l17 = s_i32_0;
    l18 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 8i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, l17)?;
    ops::i32_store8(vm, 0, l19, 4u32, l18)?;
    l20 = l19;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_6743c4c1f1fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l4 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l4, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l4, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 3usize, l0, l3, l2, host)?;
                    l3 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l4, s_i32_1) != 0 {
                            l5 = 1i32;
                            return Ok(l5);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_6: {
                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l4, s_i32_1);
                                }
                            }
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    'blk_8: {
                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l4, s_i32_1);
                                        }
                                    }
                                }
                            }
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
                                    l3 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    'blk_10: {
                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_3 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                            l3 = s_i64_0;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                            'blk_11: {
                                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 9usize)?;
                                                    s_i32_3 = vm.get_mapped_i32(g_map, 10usize)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                    l3 = s_i64_0;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                                    'blk_12: {
                                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                            l3 = s_i64_0;
                                                            'blk_13: {
                                                                'blk_14: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                                                        break 'blk_13;
                                                                    }
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                                    l6 = s_i32_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                                    l3 = s_i64_0;
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                                                    'blk_15: {
                                                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                                                            break 'blk_13;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    continue 'blk_14;
                                                                    break 'blk_14;
                                                                }
                                                            }
                                                        } else {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                            l3 = s_i64_0;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l7 = 0i32;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_f586e95d5032(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l4 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l4, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l4, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l3, l2, host)?;
                    l3 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l4, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l4, s_i32_1);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_7: {
                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l4, s_i32_1);
                                }
                            }
                        }
                    }
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
                            l3 = s_i64_0;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_9: {
                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_3 = vm.get_mapped_i32(g_map, 7usize)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                    l3 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_10: {
                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                            l3 = s_i64_0;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_11: {
                                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                    l3 = s_i64_0;
                                                    'blk_12: {
                                                        'blk_13: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                                                break 'blk_12;
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                            l5 = s_i32_0;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                            l3 = s_i64_0;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            'blk_14: {
                                                                if ops::i32_eq(l5, s_i32_1) != 0 {
                                                                    break 'blk_12;
                                                                } else {
                                                                }
                                                            }
                                                            continue 'blk_13;
                                                            break 'blk_13;
                                                        }
                                                    }
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                    'blk_15: {
                                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 2i64, host)?;
                                                            l6 = s_i64_0;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l6, host)?;
                                                            l7 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
                                                            'blk_16: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                                                                    l6 = s_i64_0;
                                                                } else {
                                                                }
                                                            }
                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l6, host)?;
                                                            l8 = s_i64_0;
                                                            'blk_17: {
                                                                if ops::i64_lt_u(l8, l2) != 0 {
                                                                    s_i64_0 = l8;
                                                                } else {
                                                                    s_i64_0 = l2;
                                                                }
                                                            }
                                                            l9 = s_i64_0;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l6, l9, host)?;
                                                            'blk_18: {
                                                                if s_i32_0 != 0 {
                                                                    l10 = 1i32;
                                                                    return Ok(l10);
                                                                } else {
                                                                }
                                                            }
                                                            l6 = l8;
                                                            'blk_19: {
                                                                if ops::i64_lt_u(l6, l2) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_20: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l6, host)?;
                                                                    l11 = s_i32_0;
                                                                    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
                                                                    l6 = s_i64_0;
                                                                } else {
                                                                }
                                                            }
                                                            'blk_21: {
                                                                'blk_22: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                                                                        break 'blk_21;
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l6, host)?;
                                                                    l6 = s_i64_0;
                                                                    'blk_23: {
                                                                        if ops::i64_ge_u(l6, l2) != 0 {
                                                                            break 'blk_21;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                                                                    l12 = s_i32_0;
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l12, s_i32_1, host)?;
                                                                    'blk_24: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                                                                            l6 = s_i64_0;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l12, s_i32_1, host)?;
                                                                            'blk_25: {
                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                    break 'blk_21;
                                                                                } else {
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    'blk_26: {
                                                                        if ops::i64_ge_u(l6, l2) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                        }
                                                                    }
                                                                    'blk_27: {
                                                                        if s_i32_0 != 0 {
                                                                            break 'blk_21;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                                                    l6 = s_i64_0;
                                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l6, host)?;
                                                                    l13 = s_i64_0;
                                                                    'blk_28: {
                                                                        if ops::i64_lt_u(l13, l2) != 0 {
                                                                            s_i64_0 = l13;
                                                                        } else {
                                                                            s_i64_0 = l2;
                                                                        }
                                                                    }
                                                                    l14 = s_i64_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l6, l14, host)?;
                                                                    'blk_29: {
                                                                        if s_i32_0 != 0 {
                                                                            l15 = 1i32;
                                                                            return Ok(l15);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l6 = l13;
                                                                    'blk_30: {
                                                                        if ops::i64_lt_u(l6, l2) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_31: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l6, host)?;
                                                                            l16 = s_i32_0;
                                                                            s_i64_0 = ops::i64_load(vm, 0, l16, 8u32)?;
                                                                            l6 = s_i64_0;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    continue 'blk_22;
                                                                    break 'blk_22;
                                                                }
                                                            }
                                                            s_i32_2 = vm.get_mapped_i32(g_map, 12usize)?;
                                                            s_i32_3 = vm.get_mapped_i32(g_map, 15usize)?;
                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                            l3 = s_i64_0;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            'blk_32: {
                                                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                    s_i32_2 = vm.get_mapped_i32(g_map, 16usize)?;
                                                                    s_i32_3 = vm.get_mapped_i32(g_map, 17usize)?;
                                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                                    l3 = s_i64_0;
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    'blk_33: {
                                                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            s_i32_0 = ops::i32_eq(l4, s_i32_1);
                                                                        }
                                                                    }
                                                                    'blk_34: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                                            l17 = s_i64_0;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l17, host)?;
                                                                            l18 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                                                                            'blk_35: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
                                                                                    l17 = s_i64_0;
                                                                                } else {
                                                                                }
                                                                            }
                                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l17, host)?;
                                                                            l19 = s_i64_0;
                                                                            'blk_36: {
                                                                                if ops::i64_lt_u(l19, l2) != 0 {
                                                                                    s_i64_0 = l19;
                                                                                } else {
                                                                                    s_i64_0 = l2;
                                                                                }
                                                                            }
                                                                            l20 = s_i64_0;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l17, l20, host)?;
                                                                            'blk_37: {
                                                                                if s_i32_0 != 0 {
                                                                                    l21 = 1i32;
                                                                                    return Ok(l21);
                                                                                } else {
                                                                                }
                                                                            }
                                                                            l3 = l19;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            'blk_38: {
                                                                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 3i64, host)?;
                                                                                    l22 = s_i64_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l22, host)?;
                                                                                    l23 = s_i32_0;
                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                                                                                    'blk_39: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i64_0 = ops::i64_load(vm, 0, l23, 8u32)?;
                                                                                            l22 = s_i64_0;
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l22, host)?;
                                                                                    l24 = s_i64_0;
                                                                                    'blk_40: {
                                                                                        if ops::i64_lt_u(l24, l2) != 0 {
                                                                                            s_i64_0 = l24;
                                                                                        } else {
                                                                                            s_i64_0 = l2;
                                                                                        }
                                                                                    }
                                                                                    l25 = s_i64_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l22, l25, host)?;
                                                                                    'blk_41: {
                                                                                        if s_i32_0 != 0 {
                                                                                            l26 = 1i32;
                                                                                            return Ok(l26);
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                    l3 = l24;
                                                                                } else {
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                    'blk_42: {
                                                                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                                            s_i32_2 = vm.get_mapped_i32(g_map, 21usize)?;
                                                                                            s_i32_3 = vm.get_mapped_i32(g_map, 22usize)?;
                                                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                                                            l27 = s_i64_0;
                                                                                            s_i32_0 = l0;
                                                                                            s_i64_1 = l3;
                                                                                            'blk_43: {
                                                                                                if ops::i64_lt_u(l27, l2) != 0 {
                                                                                                    s_i64_2 = l27;
                                                                                                } else {
                                                                                                    s_i64_2 = l2;
                                                                                                }
                                                                                            }
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                                                                                            'blk_44: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    l28 = 1i32;
                                                                                                    return Ok(l28);
                                                                                                } else {
                                                                                                }
                                                                                            }
                                                                                            l3 = l27;
                                                                                        } else {
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 23usize)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                            'blk_45: {
                                                                                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                                                    s_i32_2 = vm.get_mapped_i32(g_map, 23usize)?;
                                                                                                    s_i32_3 = vm.get_mapped_i32(g_map, 24usize)?;
                                                                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                                                                    l29 = s_i64_0;
                                                                                                    s_i32_0 = l0;
                                                                                                    s_i64_1 = l3;
                                                                                                    'blk_46: {
                                                                                                        if ops::i64_lt_u(l29, l2) != 0 {
                                                                                                            s_i64_2 = l29;
                                                                                                        } else {
                                                                                                            s_i64_2 = l2;
                                                                                                        }
                                                                                                    }
                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                                                                                                    'blk_47: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            l30 = 1i32;
                                                                                                            return Ok(l30);
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                    l3 = l29;
                                                                                                } else {
                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 25usize)?;
                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                                    'blk_48: {
                                                                                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                                                            s_i32_2 = vm.get_mapped_i32(g_map, 25usize)?;
                                                                                                            s_i32_3 = vm.get_mapped_i32(g_map, 26usize)?;
                                                                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                                                                            l31 = s_i64_0;
                                                                                                            s_i32_0 = l0;
                                                                                                            s_i64_1 = l3;
                                                                                                            'blk_49: {
                                                                                                                if ops::i64_lt_u(l31, l2) != 0 {
                                                                                                                    s_i64_2 = l31;
                                                                                                                } else {
                                                                                                                    s_i64_2 = l2;
                                                                                                                }
                                                                                                            }
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                                                                                                            'blk_50: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    l32 = 1i32;
                                                                                                                    return Ok(l32);
                                                                                                                } else {
                                                                                                                }
                                                                                                            }
                                                                                                            l3 = l31;
                                                                                                        } else {
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                                                                            l3 = s_i64_0;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l33 = 0i32;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_4ce8ea2e61e4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    l3 = 2i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l0;
            return Ok(l5);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l4, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l3 = s_i64_0;
    'blk_4: {
        if ops::i64_ge_u(l3, l1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l6 = l0;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
    l7 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
    l3 = s_i64_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_6;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l3, host)?;
            l3 = s_i64_0;
            'blk_8: {
                if ops::i64_ge_u(l3, l1) != 0 {
                    break 'blk_6;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l3, 1i64, host)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, s_i64_1, host)?;
                    l3 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                }
            }
            'blk_11: {
                if ops::i64_ge_u(l3, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    break 'blk_6;
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l3, 1i64, host)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l3 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l3, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l9 = l0;
                    return Ok(l9);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
            l10 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
            l3 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l3, host)?;
    l3 = s_i64_0;
    'blk_15: {
        if ops::i64_ge_u(l3, l1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            l11 = l0;
            return Ok(l11);
        } else {
        }
    }
    l12 = l3;
    l13 = l12;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            'blk_19: {
                if ops::i64_lt_u(l13, l1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l13, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_17;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_3 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l0, l13, s_i32_2, s_i32_3, host)?;
            l13 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l13, host)?;
            l13 = s_i64_0;
            continue 'blk_18;
            break 'blk_18;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, 0i64, l12, host)?;
    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l13, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_482b9647a388(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    l4 = 0i64;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l6 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l6, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l4, l1, host)?;
                    l4 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l6, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                            l4 = s_i64_0;
                            'blk_6: {
                                'blk_7: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                                        break 'blk_6;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l7 = s_i32_0;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_8: {
                                        if ops::i32_eq(l7, s_i32_1) != 0 {
                                            break 'blk_6;
                                        } else {
                                        }
                                    }
                                    continue 'blk_7;
                                    break 'blk_7;
                                }
                            }
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_9: {
                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
                                }
                            }
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_11: {
                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l6, s_i32_1);
                                        }
                                    }
                                }
                            }
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l4, host)?;
                                    l4 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_13: {
                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l4, s_i32_2, s_i32_3, host)?;
                                            l4 = s_i64_0;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_14: {
                                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
                                                    s_i32_3 = vm.get_mapped_i32(g_map, 11usize)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l4, s_i32_2, s_i32_3, host)?;
                                                    l4 = s_i64_0;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                    'blk_15: {
                                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                                            s_i32_2 = vm.get_mapped_i32(g_map, 12usize)?;
                                                            s_i32_3 = vm.get_mapped_i32(g_map, 13usize)?;
                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l4, s_i32_2, s_i32_3, host)?;
                                                            l8 = s_i64_0;
                                                            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l3, l4, host)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l2, s_i32_1, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l4, l8, host)?;
                                                            l9 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l9, host)?;
                                                            l10 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                                                            s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
                                                            'blk_16: {
                                                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    l5 = 1i32;
                                                                } else {
                                                                }
                                                            }
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l2, l10, host)?;
                                                            l3 = l8;
                                                            l4 = l8;
                                                        } else {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                                                            l4 = s_i64_0;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_17: {
        if ops::i32_eqz(l5) != 0 {
            l11 = l0;
            return Ok(l11);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l3, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_f5d19fac29e3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l5, 3i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l4, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = l3;
            return Ok(l6);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l5, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l4, s_i64_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l3;
            return Ok(l7);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
    l8 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l4, l8, host)?;
    l9 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l5, 1i64, host)?;
    l10 = s_i64_0;
    'blk_4: {
        if ops::i64_gt_u(l9, l10) != 0 {
            l11 = l3;
            return Ok(l11);
        } else {
        }
    }
    l12 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l12, host)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 21i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l13, 16u32, 95i32)?;
            ops::i32_store8(vm, 0, l13, 17u32, 95i32)?;
            ops::i32_store8(vm, 0, l13, 18u32, 100i32)?;
            ops::i32_store8(vm, 0, l13, 19u32, 99i32)?;
            ops::i32_store8(vm, 0, l13, 20u32, 95i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l13, s_i32_1, host)?;
            l12 = s_i32_0;
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l5, 16i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, s_i64_0, host)?;
    l14 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l14, s_i32_1, host)?;
    s_i32_0 = l14;
    'blk_6: {
        if l1 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l14, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l4, l8, l9, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l14, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l12, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l14, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l4, l9, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l14, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l14, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l14, host)?;
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_5043a5a630bf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, 1i64, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, s_i32_1, host)?;
            l6 = s_i32_0;
            return Ok(l6);
        } else {
        }
    }
    'blk_3: {
        if ops::i64_gt_u(l1, 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 1i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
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
    'blk_9: {
        if s_i32_0 != 0 {
            l7 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 16u32, l7)?;
            ops::i32_store(vm, 0, l9, 20u32, l8)?;
            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, 2i64, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, s_i32_1, host)?;
            l10 = s_i32_0;
            return Ok(l10);
        } else {
        }
    }
    l11 = l0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_e5a872064f06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l5 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l4)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l6, host)?;
            l6 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l6, l4) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l6, s_i32_2, s_i32_3, host)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l0, l6, l7, host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            'blk_5: {
                if l5 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l8, 1i64, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l9 = 1i32;
                        } else {
                        }
                    }
                } else {
                }
            }
            'blk_8: {
                if ops::i32_eqz(l9) != 0 {
                    l11 = 0i32;
                    l12 = 0i64;
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_9;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l2, l12, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l8, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l11 = 1i32;
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l12, 1i64, host)?;
                            l12 = s_i64_0;
                            continue 'blk_10;
                            break 'blk_10;
                        }
                    }
                    'blk_12: {
                        if ops::i32_eqz(l11) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l2, l8, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l3, l8, host)?;
                        } else {
                        }
                    }
                } else {
                }
            }
            l6 = l7;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l2, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l3, host)?;
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_0b53eea44baf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_1), 32i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l5 = s_i32_0;
    s_i32_0 = l5;
    'blk_1: {
        if l0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if l1 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l2, l6, 0i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, s_i32_1, host)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l4, host)?;
    s_i32_0 = l5;
    'blk_3: {
        if l0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_feb7203473a2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_le_u(l1, 1i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l0, host)?;
    l4 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
            l5 = s_i32_0;
            l6 = l4;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l6, 0i64)) != 0 {
                        break 'blk_4;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l6, 1i64, host)?;
                    l7 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l7, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 11u32)?;
                    s_i32_1 = ops::i32_load8_u(vm, 0, l8, 11u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l5, 11u32)?;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l8, 11u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l9 = s_i32_0;
                    'blk_8: {
                        if ops::i32_eqz(l9) != 0 {
                            break 'blk_4;
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l3, l6, l8, host)?;
                    l6 = l7;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l3, l6, l5, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l3, host)?;
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_3266b4aa303a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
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
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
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
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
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
    let mut l104: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l1, host)?;
    l5 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l5, l4) != 0 {
            l6 = 0i32;
            l7 = l3;
            l8 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l5, host)?;
    l11 = s_i32_0;
    l12 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l13 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l13 = s_i32_0;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l14 = 0i32;
                    l15 = l3;
                    l16 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l14)?;
                    ops::i32_store(vm, 0, l17, 4u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = l17;
                    return Ok(l18);
                } else {
                }
            }
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l5, l11, l13, host)?;
    l19 = s_i64_0;
    'blk_4: {
        if ops::i64_gt_u(l19, l4) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l19, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l13, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l20 = 0i32;
            l21 = l3;
            l22 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l20)?;
            ops::i32_store(vm, 0, l23, 4u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            return Ok(l24);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l5, l19, host)?;
    l25 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l5, 1i64, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
    l26 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l27 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    l29 = l30;
    'blk_6: {
        if ops::i64_ge_u(l26, l19) != 0 {
            l31 = 0i32;
            l32 = l3;
            l33 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l31)?;
            ops::i32_store(vm, 0, l34, 4u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            return Ok(l35);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
            l26 = s_i64_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                    l36 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l37 = 0i32;
                            l38 = l3;
                            l39 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store8(vm, 0, l40, 0u32, l37)?;
                            ops::i32_store(vm, 0, l40, 4u32, l38)?;
                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                            l41 = l40;
                            return Ok(l41);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l29, host)?;
                    l27 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l36, 8u32)?;
                    l26 = s_i64_0;
                } else {
                    l42 = 0i32;
                    l43 = l3;
                    l44 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store8(vm, 0, l45, 0u32, l42)?;
                    ops::i32_store(vm, 0, l45, 4u32, l43)?;
                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    return Ok(l46);
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 4i64, host)?;
    l47 = s_i32_0;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l26, l19)) != 0 {
                break 'blk_10;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l26, host)?;
            l26 = s_i64_0;
            'blk_12: {
                if ops::i64_ge_u(l26, l19) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    break 'blk_10;
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
            'blk_14: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l49 = 0i32;
                    l50 = l3;
                    l51 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store8(vm, 0, l52, 0u32, l49)?;
                    ops::i32_store(vm, 0, l52, 4u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    return Ok(l53);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l47, s_i32_1, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l48, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l26 = s_i64_0;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l26, l19)) != 0 {
                        break 'blk_15;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
                    l54 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l54, s_i32_1, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
                            l26 = s_i64_0;
                            break 'blk_15;
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l54, s_i32_1, host)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l55 = 0i32;
                            l56 = l3;
                            l57 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store8(vm, 0, l58, 0u32, l55)?;
                            ops::i32_store(vm, 0, l58, 4u32, l56)?;
                            ops::i64_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            return Ok(l59);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
                    l26 = s_i64_0;
                    'blk_19: {
                        if ops::i64_ge_u(l26, l19) != 0 {
                            break 'blk_15;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l26, host)?;
                            l60 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
                            'blk_21: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l61 = 0i32;
                                    l62 = l3;
                                    l63 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l64 = s_i32_0;
                                    ops::i32_store8(vm, 0, l64, 0u32, l61)?;
                                    ops::i32_store(vm, 0, l64, 4u32, l62)?;
                                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                    l65 = l64;
                                    return Ok(l65);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l60, 8u32)?;
                            l26 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l26, host)?;
                            l66 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l67 = 0i32;
                                    l68 = l3;
                                    l69 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i32_store8(vm, 0, l70, 0u32, l67)?;
                                    ops::i32_store(vm, 0, l70, 4u32, l68)?;
                                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                    l71 = l70;
                                    return Ok(l71);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l66, 8u32)?;
                            l26 = s_i64_0;
                        }
                    }
                    'blk_23: {
                        if ops::i64_lt_u(l26, l19) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
                                    l26 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l26, host)?;
                                    l72 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                                    'blk_25: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l73 = 0i32;
                                            l74 = l3;
                                            l75 = l1;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l76 = s_i32_0;
                                            ops::i32_store8(vm, 0, l76, 0u32, l73)?;
                                            ops::i32_store(vm, 0, l76, 4u32, l74)?;
                                            ops::i64_store(vm, 0, l76, 8u32, l75)?;
                                            l77 = l76;
                                            return Ok(l77);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, l72, 8u32)?;
                                    l26 = s_i64_0;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            continue 'blk_11;
            break 'blk_11;
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l19, 1i64, host)?;
    l78 = s_i64_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l0, l26, l78, host)?;
    l79 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l5, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l0, s_i64_1, l78, host)?;
    l80 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 18usize, l0, l26, l78, host)?;
    l81 = s_i32_0;
    l82 = 1i32;
    l83 = l12;
    l84 = l2;
    l85 = 1i32;
    l86 = l81;
    l87 = 0i32;
    l88 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
    l89 = s_i32_0;
    l90 = l27;
    l91 = l29;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l47, host)?;
    l92 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
    l94 = l93;
    s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
    l95 = s_i32_0;
    l96 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l97 = s_i32_0;
    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
    l98 = l97;
    l99 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
    l100 = s_i32_0;
    ops::i32_store8(vm, 0, l100, 0u32, l83)?;
    ops::i32_store8(vm, 0, l100, 1u32, l84)?;
    ops::i32_store8(vm, 0, l100, 2u32, l85)?;
    ops::i32_store8(vm, 0, l100, 3u32, l86)?;
    ops::i32_store8(vm, 0, l100, 4u32, l87)?;
    ops::i32_store8(vm, 0, l100, 5u32, l88)?;
    ops::i32_store(vm, 0, l100, 8u32, l89)?;
    ops::i32_store(vm, 0, l100, 12u32, l90)?;
    ops::i32_store(vm, 0, l100, 16u32, l91)?;
    ops::i32_store(vm, 0, l100, 20u32, l92)?;
    ops::i32_store(vm, 0, l100, 24u32, l94)?;
    ops::i32_store(vm, 0, l100, 28u32, l95)?;
    ops::i32_store(vm, 0, l100, 32u32, l96)?;
    ops::i32_store(vm, 0, l100, 36u32, l98)?;
    ops::i32_store(vm, 0, l100, 40u32, l99)?;
    l101 = l100;
    l102 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l103 = s_i32_0;
    ops::i32_store8(vm, 0, l103, 0u32, l82)?;
    ops::i32_store(vm, 0, l103, 4u32, l101)?;
    ops::i64_store(vm, 0, l103, 8u32, l102)?;
    l104 = l103;
    return Ok(l104);
    }

    #[inline(never)]
    pub fn f_cbb1dac18f82(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l1 = s_i32_0;
    l2 = 0i64;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, l3)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l2, host)?;
            l2 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l2, l3) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l2, 1i32, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l5 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l6 = s_i32_0;
                    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
                    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
                    l7 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l5)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    l9 = l8;
                    return Ok(l9);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    'blk_5: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1i32;
    l17 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l18 = s_i32_0;
    ops::i32_store8(vm, 0, l18, 0u32, l16)?;
    ops::i32_store(vm, 0, l18, 4u32, l17)?;
    l19 = l18;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_126afaf24fb6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, 0i64, host)?;
    l2 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l2, l1) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            l5 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 1u32, l4)?;
            ops::i32_store8(vm, 0, l6, 2u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    l8 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l11 = 0i32;
                    l12 = 0i32;
                    l13 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l11)?;
                    ops::i32_store8(vm, 0, l14, 1u32, l12)?;
                    ops::i32_store8(vm, 0, l14, 2u32, l13)?;
                    l15 = l14;
                    return Ok(l15);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l10, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, s_i64_1, host)?;
            l9 = s_i64_0;
            'blk_5: {
                if ops::i64_ge_u(l9, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l16 = 0i32;
                    l17 = 0i32;
                    l18 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l16)?;
                    ops::i32_store8(vm, 0, l19, 1u32, l17)?;
                    ops::i32_store8(vm, 0, l19, 2u32, l18)?;
                    l20 = l19;
                    return Ok(l20);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l9, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l22 = 0i32;
                    l23 = 0i32;
                    l24 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store8(vm, 0, l25, 0u32, l22)?;
                    ops::i32_store8(vm, 0, l25, 1u32, l23)?;
                    ops::i32_store8(vm, 0, l25, 2u32, l24)?;
                    l26 = l25;
                    return Ok(l26);
                } else {
                }
            }
            l27 = 1i32;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
            l28 = s_i32_0;
            l29 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l30 = s_i32_0;
            ops::i32_store8(vm, 0, l30, 0u32, l27)?;
            ops::i32_store8(vm, 0, l30, 1u32, l28)?;
            ops::i32_store8(vm, 0, l30, 2u32, l29)?;
            l31 = l30;
            return Ok(l31);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
            l32 = s_i64_0;
            'blk_13: {
                if ops::i64_lt_u(l32, l1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l33 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = 2i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l34 = s_i32_0;
            l35 = 1i32;
            l36 = l33;
            l37 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l38 = s_i32_0;
            ops::i32_store8(vm, 0, l38, 0u32, l35)?;
            ops::i32_store8(vm, 0, l38, 1u32, l36)?;
            ops::i32_store8(vm, 0, l38, 2u32, l37)?;
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    l40 = 0i32;
    l41 = 0i32;
    l42 = 2i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    l43 = s_i32_0;
    ops::i32_store8(vm, 0, l43, 0u32, l40)?;
    ops::i32_store8(vm, 0, l43, 1u32, l41)?;
    ops::i32_store8(vm, 0, l43, 2u32, l42)?;
    l44 = l43;
    return Ok(l44);
    }

}
