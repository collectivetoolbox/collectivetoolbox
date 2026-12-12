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

//! Generated native Rust WebAssembly substitute chunk `85899_92792_3`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_99201e2a6cd4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l260: i32 = 0i32;
    let mut l261: i64 = 0i64;
    let mut l262: i64 = 0i64;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i64 = 0i64;
    let mut l268: i64 = 0i64;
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
    let mut l293: i64 = 0i64;
    let mut l294: i64 = 0i64;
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
    let mut l357: i64 = 0i64;
    let mut l358: i64 = 0i64;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i64 = 0i64;
    let mut l372: i64 = 0i64;
    let mut l373: i64 = 0i64;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i64 = 0i64;
    let mut l379: i64 = 0i64;
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i32 = 0i32;
    let mut l384: i64 = 0i64;
    let mut l385: i64 = 0i64;
    let mut l386: i32 = 0i32;
    let mut l387: i32 = 0i32;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i64 = 0i64;
    let mut l391: i64 = 0i64;
    let mut l392: i32 = 0i32;
    let mut l393: i32 = 0i32;
    let mut l394: i32 = 0i32;
    let mut l395: i32 = 0i32;
    let mut l396: i64 = 0i64;
    let mut l397: i64 = 0i64;
    let mut l398: i32 = 0i32;
    let mut l399: i32 = 0i32;
    let mut l400: i32 = 0i32;
    let mut l401: i64 = 0i64;
    let mut l402: i64 = 0i64;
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
    let mut l459: i64 = 0i64;
    let mut l460: i64 = 0i64;
    let mut l461: i32 = 0i32;
    let mut l462: i32 = 0i32;
    let mut l463: i32 = 0i32;
    let mut l464: i64 = 0i64;
    let mut l465: i64 = 0i64;
    let mut l466: i32 = 0i32;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i32 = 0i32;
    let mut l471: i32 = 0i32;
    let mut l472: i32 = 0i32;
    let mut l473: i32 = 0i32;
    let mut l474: i64 = 0i64;
    let mut l475: i64 = 0i64;
    let mut l476: i32 = 0i32;
    let mut l477: i32 = 0i32;
    let mut l478: i32 = 0i32;
    let mut l479: i64 = 0i64;
    let mut l480: i64 = 0i64;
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
    let mut l539: i64 = 0i64;
    let mut l540: i64 = 0i64;
    let mut l541: i64 = 0i64;
    let mut l542: i32 = 0i32;
    let mut l543: i64 = 0i64;
    let mut l544: i64 = 0i64;
    let mut l545: i64 = 0i64;
    let mut l546: i32 = 0i32;
    let mut l547: i32 = 0i32;
    let mut l548: i32 = 0i32;
    let mut l549: i64 = 0i64;
    let mut l550: i64 = 0i64;
    let mut l551: i32 = 0i32;
    let mut l552: i32 = 0i32;
    let mut l553: i32 = 0i32;
    let mut l554: i64 = 0i64;
    let mut l555: i64 = 0i64;
    let mut l556: i64 = 0i64;
    let mut l557: i64 = 0i64;
    let mut l558: i64 = 0i64;
    let mut l559: i32 = 0i32;
    let mut l560: i32 = 0i32;
    let mut l561: i32 = 0i32;
    let mut l562: i64 = 0i64;
    let mut l563: i64 = 0i64;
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
    let mut l583: i32 = 0i32;
    let mut l584: i32 = 0i32;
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
    l260 = l238;
    l261 = 1116039i64;
    l262 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l263 = s_i32_0;
    ops::i64_store(vm, 0, l263, 0u32, l261)?;
    ops::i64_store(vm, 0, l263, 8u32, l262)?;
    l264 = l263;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l260, l264, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            l265 = l1;
            l266 = l238;
            l267 = 1116039i64;
            l268 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l269 = s_i32_0;
            ops::i64_store(vm, 0, l269, 0u32, l267)?;
            ops::i64_store(vm, 0, l269, 8u32, l268)?;
            l270 = l269;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l265, l266, l270, host)?;
            l271 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l271, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l271, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    l272 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l273 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l273, 0u32, ops::i32_add(l273, 16i32))?;
                    ops::i32_store(vm, 0, l273, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l273, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l273, 12u32, 1i32)?;
                    l274 = l273;
                    s_i32_0 = ops::i32_load(vm, 0, l271, 8u32)?;
                    l275 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l276 = s_i32_0;
                    ops::i32_store(vm, 0, l276, 0u32, l272)?;
                    ops::i32_store(vm, 0, l276, 4u32, l274)?;
                    ops::i32_store(vm, 0, l276, 8u32, l275)?;
                    l277 = l276;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l277));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l271, 5u32)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    l278 = l1;
                    l279 = l95;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l278, l279, host)?;
                    l280 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l280, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            l281 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l282 = s_i32_0;
                            ops::i32_store(vm, 0, l282, 0u32, ops::i32_add(l282, 16i32))?;
                            ops::i32_store(vm, 0, l282, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l282, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l282, 12u32, 1i32)?;
                            l283 = l282;
                            s_i32_0 = ops::i32_load(vm, 0, l280, 8u32)?;
                            l284 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l285 = s_i32_0;
                            ops::i32_store(vm, 0, l285, 0u32, l281)?;
                            ops::i32_store(vm, 0, l285, 4u32, l283)?;
                            ops::i32_store(vm, 0, l285, 8u32, l284)?;
                            l286 = l285;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l286));
                        } else {
                        }
                    }
                    l287 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l280, 8u32)?;
                    l288 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l289 = s_i32_0;
                    ops::i32_store(vm, 0, l289, 0u32, ops::i32_add(l289, 16i32))?;
                    ops::i32_store(vm, 0, l289, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l289, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l289, 12u32, 1i32)?;
                    l290 = l289;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l291 = s_i32_0;
                    ops::i32_store(vm, 0, l291, 0u32, l287)?;
                    ops::i32_store(vm, 0, l291, 4u32, l288)?;
                    ops::i32_store(vm, 0, l291, 8u32, l290)?;
                    l292 = l291;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l292));
                } else {
                }
            }
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
    l293 = s_i64_0;
    vm.deduct_1(host)?;
    l294 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l293, l294, host)?;
    'blk_36: {
        if s_i32_0 != 0 {
            l295 = l1;
            l296 = l238;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l295, l296, host)?;
            l297 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l297, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l297, 4u32)?;
            l298 = s_i32_0;
            l299 = 2i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l298, l299, host)?;
            'blk_37: {
                if s_i32_0 != 0 {
                    l300 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l301 = s_i32_0;
                    ops::i32_store(vm, 0, l301, 0u32, ops::i32_add(l301, 16i32))?;
                    ops::i32_store(vm, 0, l301, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l301, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l301, 12u32, 1i32)?;
                    l302 = l301;
                    s_i32_0 = ops::i32_load(vm, 0, l297, 8u32)?;
                    l303 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l304 = s_i32_0;
                    ops::i32_store(vm, 0, l304, 0u32, l300)?;
                    ops::i32_store(vm, 0, l304, 4u32, l302)?;
                    ops::i32_store(vm, 0, l304, 8u32, l303)?;
                    l305 = l304;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l305));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l297, 4u32)?;
            l306 = s_i32_0;
            l307 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l306, l307, host)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    l308 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l297, 8u32)?;
                    l309 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l308, l309, host)?;
                    l310 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l310, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_39: {
                        if s_i32_0 != 0 {
                            l311 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l312 = s_i32_0;
                            ops::i32_store(vm, 0, l312, 0u32, ops::i32_add(l312, 16i32))?;
                            ops::i32_store(vm, 0, l312, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l312, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l312, 12u32, 1i32)?;
                            l313 = l312;
                            s_i32_0 = ops::i32_load(vm, 0, l310, 8u32)?;
                            l314 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l315 = s_i32_0;
                            ops::i32_store(vm, 0, l315, 0u32, l311)?;
                            ops::i32_store(vm, 0, l315, 4u32, l313)?;
                            ops::i32_store(vm, 0, l315, 8u32, l314)?;
                            l316 = l315;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l316));
                        } else {
                        }
                    }
                    l317 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l310, 8u32)?;
                    l318 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l319 = s_i32_0;
                    ops::i32_store(vm, 0, l319, 0u32, ops::i32_add(l319, 16i32))?;
                    ops::i32_store(vm, 0, l319, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l319, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l319, 12u32, 1i32)?;
                    l320 = l319;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l321 = s_i32_0;
                    ops::i32_store(vm, 0, l321, 0u32, l317)?;
                    ops::i32_store(vm, 0, l321, 4u32, l318)?;
                    ops::i32_store(vm, 0, l321, 8u32, l320)?;
                    l322 = l321;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l322));
                } else {
                }
            }
        } else {
        }
    }
    l323 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l323, host)?;
    l324 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l324, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l324, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_40: {
        if s_i32_0 != 0 {
            l325 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l326 = s_i32_0;
            ops::i32_store(vm, 0, l326, 0u32, ops::i32_add(l326, 16i32))?;
            ops::i32_store(vm, 0, l326, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l326, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l326, 12u32, 1i32)?;
            l327 = l326;
            s_i32_0 = ops::i32_load(vm, 0, l324, 12u32)?;
            l328 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l329 = s_i32_0;
            ops::i32_store(vm, 0, l329, 0u32, l325)?;
            ops::i32_store(vm, 0, l329, 4u32, l327)?;
            ops::i32_store(vm, 0, l329, 8u32, l328)?;
            l330 = l329;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l330));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l324, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
    l331 = s_i64_0;
    l332 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l331, l332, host)?;
    'blk_41: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 80i32, host)?;
            l333 = s_i32_0;
            ops::i32_store(vm, 0, l333, 0u32, ops::i32_add(l333, 16i32))?;
            ops::i32_store(vm, 0, l333, 4u32, 64i32)?;
            ops::i32_store(vm, 0, l333, 8u32, 64i32)?;
            ops::i32_store(vm, 0, l333, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l333, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l333, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l333, 32u32, 7309940799635019631i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l333, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l333, 48u32, 8101242550510120480i64)?;
            ops::i64_store(vm, 0, l333, 56u32, 7310595060052031860i64)?;
            ops::i64_store(vm, 0, l333, 64u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l333, 72u32, 8390039475830484595i64)?;
            l334 = l333;
            let __t9 = l334;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t9);
        } else {
        }
    }
    l335 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 34usize, l335, host)?;
    l336 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l336, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l336, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_42: {
        if s_i32_0 != 0 {
            l337 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l338 = s_i32_0;
            ops::i32_store(vm, 0, l338, 0u32, ops::i32_add(l338, 16i32))?;
            ops::i32_store(vm, 0, l338, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l338, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l338, 12u32, 1i32)?;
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
    l343 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l336, 8u32)?;
    l344 = s_i32_0;
    l345 = l238;
    l346 = 1116039i64;
    l347 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l348 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l348, 0u32, l346)?;
    ops::i64_store(vm, 0, l348, 8u32, l347)?;
    l349 = l348;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 35usize, l343, l344, l345, l349, host)?;
    l350 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l350, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l350, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_43: {
        if s_i32_0 != 0 {
            l351 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l352 = s_i32_0;
            ops::i32_store(vm, 0, l352, 0u32, ops::i32_add(l352, 16i32))?;
            ops::i32_store(vm, 0, l352, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l352, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l352, 12u32, 1i32)?;
            l353 = l352;
            s_i32_0 = ops::i32_load(vm, 0, l350, 12u32)?;
            l354 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l355 = s_i32_0;
            ops::i32_store(vm, 0, l355, 0u32, l351)?;
            ops::i32_store(vm, 0, l355, 4u32, l353)?;
            ops::i32_store(vm, 0, l355, 8u32, l354)?;
            l356 = l355;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l356));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l350, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
    l357 = s_i64_0;
    l358 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l357, l358, host)?;
    'blk_44: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 83i32, host)?;
            l359 = s_i32_0;
            ops::i32_store(vm, 0, l359, 0u32, ops::i32_add(l359, 16i32))?;
            ops::i32_store(vm, 0, l359, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l359, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l359, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l359, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l359, 24u32, 8243124909658808421i64)?;
            ops::i64_store(vm, 0, l359, 32u32, 8391736016636110196i64)?;
            ops::i64_store(vm, 0, l359, 40u32, 7142834830620061289i64)?;
            ops::i64_store(vm, 0, l359, 48u32, 8462094514329837928i64)?;
            ops::i64_store(vm, 0, l359, 56u32, 8742366960238486638i64)?;
            ops::i64_store(vm, 0, l359, 64u32, 7021788157996004467i64)?;
            ops::i64_store(vm, 0, l359, 72u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l359, 80u32, 104i32)?;
            ops::i32_store8(vm, 0, l359, 81u32, 111i32)?;
            ops::i32_store8(vm, 0, l359, 82u32, 116i32)?;
            l360 = l359;
            let __t10 = l360;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t10);
        } else {
        }
    }
    l361 = l95;
    s_i32_0 = ops::i32_load(vm, 0, l350, 8u32)?;
    l362 = s_i32_0;
    l363 = l362;
    s_i32_0 = ops::i32_load(vm, 0, l363, 0u32)?;
    l364 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l363, 4u32)?;
    l365 = s_i32_0;
    l366 = 0i32;
    'blk_45: {
        'blk_46: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l366, l365) != 0 {
                break 'blk_45;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l364, ops::i32_mul(l366, 4i32)), 0u32)?;
            l367 = s_i32_0;
            'blk_47: {
                l368 = l361;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l368, host)?;
                l369 = s_i32_0;
                l370 = l369;
                l371 = 0i64;
                l372 = 1114112i64;
                l373 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l374 = s_i32_0;
                ops::i64_store(vm, 0, l374, 0u32, l372)?;
                ops::i64_store(vm, 0, l374, 8u32, l373)?;
                l375 = l374;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l370, l371, l375, host)?;
                l376 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l367, 12u32)?;
                l377 = s_i32_0;
                l378 = 1116039i64;
                l379 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l380 = s_i32_0;
                ops::i64_store(vm, 0, l380, 0u32, l378)?;
                ops::i64_store(vm, 0, l380, 8u32, l379)?;
                l381 = l380;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l377, l381, host)?;
                l382 = s_i32_0;
                l383 = l376;
                l384 = 1116304i64;
                l385 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l386 = s_i32_0;
                ops::i64_store(vm, 0, l386, 0u32, l384)?;
                ops::i64_store(vm, 0, l386, 8u32, l385)?;
                l387 = l386;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l383, l387, host)?;
                l388 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l367, 8u32)?;
                l389 = s_i32_0;
                l390 = 1116333i64;
                l391 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l392 = s_i32_0;
                ops::i64_store(vm, 0, l392, 0u32, l390)?;
                ops::i64_store(vm, 0, l392, 8u32, l391)?;
                l393 = l392;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l389, l393, host)?;
                l394 = s_i32_0;
                l395 = l376;
                l396 = 1116333i64;
                l397 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l398 = s_i32_0;
                ops::i64_store(vm, 0, l398, 0u32, l396)?;
                ops::i64_store(vm, 0, l398, 8u32, l397)?;
                l399 = l398;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l395, l399, host)?;
                'blk_48: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l400 = l376;
                        l401 = 1116304i64;
                        l402 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l403 = s_i32_0;
                        ops::i64_store(vm, 0, l403, 0u32, l401)?;
                        ops::i64_store(vm, 0, l403, 8u32, l402)?;
                        l404 = l403;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l400, l404, host)?;
                    }
                }
                l405 = s_i32_0;
                l406 = l361;
                'blk_49: {
                    if l382 != 0 {
                        s_i32_0 = l388;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_50: {
                    if s_i32_0 != 0 {
                        l407 = l1;
                        l408 = l361;
                        l409 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l407, l408, l409, host)?;
                        l410 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l410, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l410, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_51: {
                            if s_i32_0 != 0 {
                                l411 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l412 = s_i32_0;
                                ops::i32_store(vm, 0, l412, 0u32, ops::i32_add(l412, 16i32))?;
                                ops::i32_store(vm, 0, l412, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l412, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l412, 12u32, 1i32)?;
                                l413 = l412;
                                s_i32_0 = ops::i32_load(vm, 0, l410, 8u32)?;
                                l414 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l415 = s_i32_0;
                                ops::i32_store(vm, 0, l415, 0u32, l411)?;
                                ops::i32_store(vm, 0, l415, 4u32, l413)?;
                                ops::i32_store(vm, 0, l415, 8u32, l414)?;
                                l416 = l415;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l416));
                            } else {
                            }
                        }
                        l417 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l410, 8u32)?;
                        l418 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 37usize, l417, l418, host)?;
                        l419 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l419, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l419, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_52: {
                            if s_i32_0 != 0 {
                                l420 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l421 = s_i32_0;
                                ops::i32_store(vm, 0, l421, 0u32, ops::i32_add(l421, 16i32))?;
                                ops::i32_store(vm, 0, l421, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l421, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l421, 12u32, 1i32)?;
                                l422 = l421;
                                s_i32_0 = ops::i32_load(vm, 0, l419, 8u32)?;
                                l423 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l424 = s_i32_0;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l424, 0u32, l420)?;
                                ops::i32_store(vm, 0, l424, 4u32, l422)?;
                                ops::i32_store(vm, 0, l424, 8u32, l423)?;
                                l425 = l424;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l425));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l419, 8u32)?;
                        l406 = s_i32_0;
                    } else {
                        'blk_53: {
                            if l394 != 0 {
                                s_i32_0 = l405;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_54: {
                            if s_i32_0 != 0 {
                                l426 = l1;
                                l427 = l361;
                                l428 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l426, l427, l428, host)?;
                                l429 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l429, 0u32)?;
                                l1 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l429, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                'blk_55: {
                                    if s_i32_0 != 0 {
                                        l430 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l431 = s_i32_0;
                                        ops::i32_store(vm, 0, l431, 0u32, ops::i32_add(l431, 16i32))?;
                                        ops::i32_store(vm, 0, l431, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l431, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l431, 12u32, 1i32)?;
                                        l432 = l431;
                                        s_i32_0 = ops::i32_load(vm, 0, l429, 8u32)?;
                                        l433 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                        l434 = s_i32_0;
                                        ops::i32_store(vm, 0, l434, 0u32, l430)?;
                                        ops::i32_store(vm, 0, l434, 4u32, l432)?;
                                        ops::i32_store(vm, 0, l434, 8u32, l433)?;
                                        l435 = l434;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l435));
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l429, 8u32)?;
                                l406 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l367, 18u32)?;
                l436 = s_i32_0;
                l437 = 0i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l436, l437, host)?;
                'blk_56: {
                    if s_i32_0 != 0 {
                        l438 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l367, 20u32)?;
                        l439 = s_i32_0;
                        l440 = l406;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 38usize, l438, l439, l440, host)?;
                        l441 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l441, 0u32)?;
                        l1 = s_i32_0;
                        vm.deduct_1(host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l441, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_57: {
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
                        l361 = s_i32_0;
                    } else {
                        l448 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l450 = s_i32_0;
                        ops::i32_store(vm, 0, l450, 0u32, ops::i32_add(l450, 16i32))?;
                        ops::i32_store(vm, 0, l450, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l450, 8u32, 0i32)?;
                        vm.deduct_1(host)?;
                        ops::i32_store(vm, 0, l450, 12u32, 1i32)?;
                        l449 = l450;
                        l451 = l362;
                        s_i32_0 = ops::i32_load(vm, 0, l451, 0u32)?;
                        l452 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l451, 4u32)?;
                        l453 = s_i32_0;
                        l454 = 0i32;
                        'blk_58: {
                            'blk_59: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l454, l453) != 0 {
                                    break 'blk_58;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l452, ops::i32_mul(l454, 4i32)), 0u32)?;
                                l455 = s_i32_0;
                                'blk_60: {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l455, 18u32)?;
                                    l456 = s_i32_0;
                                    l457 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l456, l457, host)?;
                                    'blk_61: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l455, 17u32)?;
                                            'blk_62: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l455, 8u32)?;
                                                    l458 = s_i32_0;
                                                    l459 = 1116304i64;
                                                    l460 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l461 = s_i32_0;
                                                    ops::i64_store(vm, 0, l461, 0u32, l459)?;
                                                    ops::i64_store(vm, 0, l461, 8u32, l460)?;
                                                    l462 = l461;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l458, l462, host)?;
                                                    'blk_63: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l455, 12u32)?;
                                                            l463 = s_i32_0;
                                                            l464 = 1116039i64;
                                                            l465 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l466 = s_i32_0;
                                                            ops::i64_store(vm, 0, l466, 0u32, l464)?;
                                                            ops::i64_store(vm, 0, l466, 8u32, l465)?;
                                                            l467 = l466;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l463, l467, host)?;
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
                                    'blk_64: {
                                        if s_i32_0 != 0 {
                                            l448 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l455, 20u32)?;
                                            l449 = s_i32_0;
                                            break 'blk_58;
                                        } else {
                                        }
                                    }
                                }
                                l454 = ops::i32_add(l454, 1i32);
                                continue 'blk_59;
                                break 'blk_59;
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l448, host)?;
                        'blk_65: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l336, 8u32)?;
                                l468 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l468, 0u32)?;
                                l469 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l468, 4u32)?;
                                l470 = s_i32_0;
                                l471 = 0i32;
                                'blk_66: {
                                    'blk_67: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l471, l470) != 0 {
                                            break 'blk_66;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l469, ops::i32_mul(l471, 4i32)), 0u32)?;
                                        l472 = s_i32_0;
                                        'blk_68: {
                                            s_i32_0 = ops::i32_load(vm, 0, l472, 8u32)?;
                                            l473 = s_i32_0;
                                            l474 = 1116304i64;
                                            l475 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l476 = s_i32_0;
                                            ops::i64_store(vm, 0, l476, 0u32, l474)?;
                                            ops::i64_store(vm, 0, l476, 8u32, l475)?;
                                            l477 = l476;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l473, l477, host)?;
                                            'blk_69: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l472, 12u32)?;
                                                    l478 = s_i32_0;
                                                    l479 = 1116039i64;
                                                    l480 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l481 = s_i32_0;
                                                    ops::i64_store(vm, 0, l481, 0u32, l479)?;
                                                    ops::i64_store(vm, 0, l481, 8u32, l480)?;
                                                    l482 = l481;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l478, l482, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_70: {
                                                if s_i32_0 != 0 {
                                                    l483 = l1;
                                                    s_i32_0 = ops::i32_load(vm, 0, l472, 0u32)?;
                                                    l484 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l483, l484, host)?;
                                                    l485 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l485, 0u32)?;
                                                    l1 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l485, 4u32)?;
                                                    l486 = s_i32_0;
                                                    l487 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l486, l487, host)?;
                                                    'blk_71: {
                                                        if s_i32_0 != 0 {
                                                            l488 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l489 = s_i32_0;
                                                            ops::i32_store(vm, 0, l489, 0u32, ops::i32_add(l489, 16i32))?;
                                                            ops::i32_store(vm, 0, l489, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l489, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l489, 12u32, 1i32)?;
                                                            l490 = l489;
                                                            s_i32_0 = ops::i32_load(vm, 0, l485, 8u32)?;
                                                            l491 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                                            l492 = s_i32_0;
                                                            ops::i32_store(vm, 0, l492, 0u32, l488)?;
                                                            ops::i32_store(vm, 0, l492, 4u32, l490)?;
                                                            ops::i32_store(vm, 0, l492, 8u32, l491)?;
                                                            l493 = l492;
                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l493));
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l485, 4u32)?;
                                                    l494 = s_i32_0;
                                                    l495 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l494, l495, host)?;
                                                    'blk_72: {
                                                        if s_i32_0 != 0 {
                                                            l448 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l485, 8u32)?;
                                                            l449 = s_i32_0;
                                                            break 'blk_66;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l471 = ops::i32_add(l471, 1i32);
                                        continue 'blk_67;
                                        break 'blk_67;
                                    }
                                }
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l448, host)?;
                        'blk_73: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 81i32, host)?;
                                l496 = s_i32_0;
                                ops::i32_store(vm, 0, l496, 0u32, ops::i32_add(l496, 16i32))?;
                                ops::i32_store(vm, 0, l496, 4u32, 65i32)?;
                                ops::i32_store(vm, 0, l496, 8u32, 65i32)?;
                                ops::i32_store(vm, 0, l496, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l496, 16u32, 8532478939210215246i64)?;
                                ops::i64_store(vm, 0, l496, 24u32, 5504919787791392869i64)?;
                                ops::i64_store(vm, 0, l496, 32u32, 5571869006667674669i64)?;
                                ops::i64_store(vm, 0, l496, 40u32, 8390880615077995296i64)?;
                                ops::i64_store(vm, 0, l496, 48u32, 7236850772546187877i64)?;
                                ops::i64_store(vm, 0, l496, 56u32, 8391183928654719264i64)?;
                                ops::i64_store(vm, 0, l496, 64u32, 7525622121320443237i64)?;
                                ops::i64_store(vm, 0, l496, 72u32, 8027793262296068896i64)?;
                                ops::i32_store8(vm, 0, l496, 80u32, 116i32)?;
                                l497 = l496;
                                let __t11 = l497;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t11);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l367, 0u32)?;
                        l498 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 39usize, l498, host)?;
                        l499 = s_i32_0;
                        l500 = l1;
                        l501 = l499;
                        l502 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l500, l501, l502, host)?;
                        l503 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l503, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l503, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_74: {
                            if s_i32_0 != 0 {
                                l504 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l505 = s_i32_0;
                                ops::i32_store(vm, 0, l505, 0u32, ops::i32_add(l505, 16i32))?;
                                ops::i32_store(vm, 0, l505, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l505, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l505, 12u32, 1i32)?;
                                l506 = l505;
                                s_i32_0 = ops::i32_load(vm, 0, l503, 8u32)?;
                                l507 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l508 = s_i32_0;
                                ops::i32_store(vm, 0, l508, 0u32, l504)?;
                                ops::i32_store(vm, 0, l508, 4u32, l506)?;
                                ops::i32_store(vm, 0, l508, 8u32, l507)?;
                                l509 = l508;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l509));
                            } else {
                            }
                        }
                        l510 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l503, 8u32)?;
                        l511 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 37usize, l510, l511, host)?;
                        l512 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l512, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l512, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_75: {
                            if s_i32_0 != 0 {
                                l513 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l514 = s_i32_0;
                                ops::i32_store(vm, 0, l514, 0u32, ops::i32_add(l514, 16i32))?;
                                ops::i32_store(vm, 0, l514, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l514, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l514, 12u32, 1i32)?;
                                l515 = l514;
                                s_i32_0 = ops::i32_load(vm, 0, l512, 8u32)?;
                                l516 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l517 = s_i32_0;
                                ops::i32_store(vm, 0, l517, 0u32, l513)?;
                                ops::i32_store(vm, 0, l517, 4u32, l515)?;
                                ops::i32_store(vm, 0, l517, 8u32, l516)?;
                                l518 = l517;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l518));
                            } else {
                            }
                        }
                        l519 = l1;
                        l520 = l449;
                        s_i32_0 = ops::i32_load(vm, 0, l512, 8u32)?;
                        l521 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 38usize, l519, l520, l521, host)?;
                        l522 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l522, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l522, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_76: {
                            if s_i32_0 != 0 {
                                l523 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l524 = s_i32_0;
                                ops::i32_store(vm, 0, l524, 0u32, ops::i32_add(l524, 16i32))?;
                                ops::i32_store(vm, 0, l524, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l524, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l524, 12u32, 1i32)?;
                                l525 = l524;
                                s_i32_0 = ops::i32_load(vm, 0, l522, 8u32)?;
                                l526 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l527 = s_i32_0;
                                ops::i32_store(vm, 0, l527, 0u32, l523)?;
                                ops::i32_store(vm, 0, l527, 4u32, l525)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l527, 8u32, l526)?;
                                l528 = l527;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l528));
                            } else {
                            }
                        }
                        l529 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l522, 8u32)?;
                        l530 = s_i32_0;
                        l531 = l406;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 38usize, l529, l530, l531, host)?;
                        l532 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l532, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l532, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_77: {
                            if s_i32_0 != 0 {
                                l533 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l534 = s_i32_0;
                                ops::i32_store(vm, 0, l534, 0u32, ops::i32_add(l534, 16i32))?;
                                ops::i32_store(vm, 0, l534, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l534, 8u32, 0i32)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l534, 12u32, 1i32)?;
                                l535 = l534;
                                s_i32_0 = ops::i32_load(vm, 0, l532, 8u32)?;
                                l536 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l537 = s_i32_0;
                                ops::i32_store(vm, 0, l537, 0u32, l533)?;
                                ops::i32_store(vm, 0, l537, 4u32, l535)?;
                                ops::i32_store(vm, 0, l537, 8u32, l536)?;
                                l538 = l537;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l538));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l532, 8u32)?;
                        l361 = s_i32_0;
                    }
                }
            }
            l366 = ops::i32_add(l366, 1i32);
            continue 'blk_46;
            break 'blk_46;
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l361, host)?;
    l539 = s_i64_0;
    l540 = l539;
    l541 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l540, l541, host)?;
    'blk_78: {
        if s_i32_0 != 0 {
            l542 = l361;
            l543 = 0i64;
            l544 = 1114112i64;
            l545 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l546 = s_i32_0;
            ops::i64_store(vm, 0, l546, 0u32, l544)?;
            ops::i64_store(vm, 0, l546, 8u32, l545)?;
            l547 = l546;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l542, l543, l547, host)?;
            l548 = s_i32_0;
            l549 = 1116039i64;
            l550 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l551 = s_i32_0;
            ops::i64_store(vm, 0, l551, 0u32, l549)?;
            ops::i64_store(vm, 0, l551, 8u32, l550)?;
            l552 = l551;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l548, l552, host)?;
            'blk_79: {
                if s_i32_0 != 0 {
                    l553 = l361;
                    l554 = l539;
                    l555 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 40usize, l554, l555, host)?;
                    l556 = s_i64_0;
                    l557 = 1114112i64;
                    l558 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l559 = s_i32_0;
                    ops::i64_store(vm, 0, l559, 0u32, l557)?;
                    ops::i64_store(vm, 0, l559, 8u32, l558)?;
                    l560 = l559;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l553, l556, l560, host)?;
                    l561 = s_i32_0;
                    l562 = 1116040i64;
                    l563 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l564 = s_i32_0;
                    ops::i64_store(vm, 0, l564, 0u32, l562)?;
                    ops::i64_store(vm, 0, l564, 8u32, l563)?;
                    l565 = l564;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l561, l565, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_80: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l566 = l361;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l566, host)?;
        }
    }
    l567 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l567, host)?;
    'blk_81: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 87i32, host)?;
            l568 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l568, 0u32, ops::i32_add(l568, 16i32))?;
            ops::i32_store(vm, 0, l568, 4u32, 71i32)?;
            ops::i32_store(vm, 0, l568, 8u32, 71i32)?;
            ops::i32_store(vm, 0, l568, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l568, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l568, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l568, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l568, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l568, 48u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l568, 56u32, 8030604369593581911i64)?;
            ops::i64_store(vm, 0, l568, 64u32, 7152886227910357607i64)?;
            ops::i64_store(vm, 0, l568, 72u32, 4912915058108477728i64)?;
            ops::i32_store8(vm, 0, l568, 80u32, 99i32)?;
            ops::i32_store8(vm, 0, l568, 81u32, 32i32)?;
            ops::i32_store8(vm, 0, l568, 82u32, 49i32)?;
            ops::i32_store8(vm, 0, l568, 83u32, 57i32)?;
            ops::i32_store8(vm, 0, l568, 84u32, 50i32)?;
            ops::i32_store8(vm, 0, l568, 85u32, 56i32)?;
            ops::i32_store8(vm, 0, l568, 86u32, 41i32)?;
            l569 = l568;
            let __t12 = l569;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t12);
        } else {
        }
    }
    l570 = l1;
    l571 = l361;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l570, l571, host)?;
    l572 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l572, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_82: {
        if s_i32_0 != 0 {
            l573 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l574 = s_i32_0;
            ops::i32_store(vm, 0, l574, 0u32, ops::i32_add(l574, 16i32))?;
            ops::i32_store(vm, 0, l574, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l574, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l574, 12u32, 1i32)?;
            l575 = l574;
            s_i32_0 = ops::i32_load(vm, 0, l572, 8u32)?;
            l576 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l577 = s_i32_0;
            ops::i32_store(vm, 0, l577, 0u32, l573)?;
            ops::i32_store(vm, 0, l577, 4u32, l575)?;
            ops::i32_store(vm, 0, l577, 8u32, l576)?;
            l578 = l577;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l578));
        } else {
        }
    }
    l579 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l572, 8u32)?;
    l580 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l581 = s_i32_0;
    ops::i32_store(vm, 0, l581, 0u32, ops::i32_add(l581, 16i32))?;
    ops::i32_store(vm, 0, l581, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l581, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l581, 12u32, 1i32)?;
    l582 = l581;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l583 = s_i32_0;
    ops::i32_store(vm, 0, l583, 0u32, l579)?;
    ops::i32_store(vm, 0, l583, 4u32, l580)?;
    ops::i32_store(vm, 0, l583, 8u32, l582)?;
    l584 = l583;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l584));
    }

    #[inline(never)]
    pub fn f_99201e2a6cd4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_99201e2a6cd4_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_94fee7cbf7b0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 199i64;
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
            l7 = 203i64;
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
                    l12 = 207i64;
                    l13 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, l15, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            l16 = l0;
                            l17 = 212i64;
                            l18 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            l20 = l19;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l20, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l21 = l0;
                            l22 = 214i64;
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
                                    l27 = 215i64;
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
                                            l32 = 1424i64;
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
                                                    l37 = 1425i64;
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
                                                            l42 = 1426i64;
                                                            l43 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l44 = s_i32_0;
                                                            ops::i64_store(vm, 0, l44, 0u32, l42)?;
                                                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                                            l45 = l44;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l41, l45, host)?;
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
    l46 = s_i32_0;
    return Ok(l46);
    }

    #[inline(never)]
    pub fn f_27a83ee0fbff(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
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
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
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
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
    let mut l159: i32 = 0i32;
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
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l5, l6, l10, host)?;
            l11 = s_i32_0;
            l12 = l11;
            l13 = 1114367i64;
            l14 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l16, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l17 = l2;
                    l18 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l17, l18, host)?;
                    l19 = s_i64_0;
                    l20 = l19;
                    l21 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l20, l21, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l22 = l19;
                            l23 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l22, l23, host)?;
                        } else {
                            s_i64_0 = l19;
                        }
                    }
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l24 = l11;
            l25 = 1114315i64;
            l26 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l24, l28, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l29 = l2;
                    l30 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l29, l30, host)?;
                    l2 = s_i64_0;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            l31 = l2;
                            l32 = l1;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l31, l32, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_6;
                            }
                            l33 = l0;
                            l34 = l2;
                            l35 = 1114112i64;
                            l36 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l37 = s_i32_0;
                            ops::i64_store(vm, 0, l37, 0u32, l35)?;
                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                            l38 = l37;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l33, l34, l38, host)?;
                            l39 = s_i32_0;
                            l40 = l2;
                            l41 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l40, l41, host)?;
                            l2 = s_i64_0;
                            l42 = l39;
                            l43 = 1114316i64;
                            l44 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l45 = s_i32_0;
                            ops::i64_store(vm, 0, l45, 0u32, l43)?;
                            ops::i64_store(vm, 0, l45, 8u32, l44)?;
                            l46 = l45;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l42, l46, host)?;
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
            l47 = l11;
            l48 = 1114118i64;
            l49 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l47, l51, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l52 = l2;
                    l53 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l52, l53, host)?;
                    l2 = s_i64_0;
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            l54 = l2;
                            l55 = l1;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l54, l55, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_10;
                            }
                            l56 = l0;
                            l57 = l2;
                            l58 = 1114112i64;
                            l59 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l60 = s_i32_0;
                            ops::i64_store(vm, 0, l60, 0u32, l58)?;
                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                            l61 = l60;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l56, l57, l61, host)?;
                            l62 = s_i32_0;
                            l63 = l2;
                            l64 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l63, l64, host)?;
                            l2 = s_i64_0;
                            l65 = l62;
                            l66 = 1114119i64;
                            l67 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l68 = s_i32_0;
                            ops::i64_store(vm, 0, l68, 0u32, l66)?;
                            ops::i64_store(vm, 0, l68, 8u32, l67)?;
                            l69 = l68;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l65, l69, host)?;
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
            l70 = l11;
            l71 = 1114382i64;
            l72 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i64_store(vm, 0, l73, 0u32, l71)?;
            ops::i64_store(vm, 0, l73, 8u32, l72)?;
            l74 = l73;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l70, l74, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l75 = l2;
                    l76 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l75, l76, host)?;
                    l2 = s_i64_0;
                    'blk_14: {
                        'blk_15: loop {
                            vm.deduct_1(host)?;
                            l77 = l2;
                            l78 = l1;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l77, l78, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_14;
                            }
                            l79 = l0;
                            l80 = l2;
                            l81 = 1114112i64;
                            l82 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l83 = s_i32_0;
                            ops::i64_store(vm, 0, l83, 0u32, l81)?;
                            ops::i64_store(vm, 0, l83, 8u32, l82)?;
                            l84 = l83;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l79, l80, l84, host)?;
                            l85 = s_i32_0;
                            l86 = l85;
                            l87 = 1114367i64;
                            l88 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l89 = s_i32_0;
                            ops::i64_store(vm, 0, l89, 0u32, l87)?;
                            ops::i64_store(vm, 0, l89, 8u32, l88)?;
                            l90 = l89;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l86, l90, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l91 = l2;
                                    l92 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l91, l92, host)?;
                                    l93 = s_i64_0;
                                    l94 = l93;
                                    l95 = l1;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l94, l95, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l96 = l93;
                                            l97 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l96, l97, host)?;
                                        } else {
                                            s_i64_0 = l93;
                                        }
                                    }
                                    l2 = s_i64_0;
                                    continue 'blk_15;
                                } else {
                                }
                            }
                            l98 = l2;
                            l99 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l98, l99, host)?;
                            l2 = s_i64_0;
                            l100 = l85;
                            l101 = 1114383i64;
                            l102 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l103 = s_i32_0;
                            ops::i64_store(vm, 0, l103, 0u32, l101)?;
                            ops::i64_store(vm, 0, l103, 8u32, l102)?;
                            l104 = l103;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l100, l104, host)?;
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
            l105 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l105, host)?;
            l106 = s_i32_0;
            l107 = l106;
            l108 = 1114111i64;
            l109 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l110 = s_i32_0;
            ops::i64_store(vm, 0, l110, 0u32, l108)?;
            ops::i64_store(vm, 0, l110, 8u32, l109)?;
            l111 = l110;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l107, l111, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l112 = l2;
                    l113 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l112, l113, host)?;
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l114 = l106;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l114, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    l115 = 1i32;
                    return Ok(l115);
                } else {
                }
            }
            l116 = l106;
            l117 = 1114112i64;
            l118 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i64_store(vm, 0, l119, 0u32, l117)?;
            ops::i64_store(vm, 0, l119, 8u32, l118)?;
            l120 = l119;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l116, l120, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    l121 = l106;
                    l122 = 8589934592i64;
                    l123 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l124 = s_i32_0;
                    ops::i64_store(vm, 0, l124, 0u32, l122)?;
                    ops::i64_store(vm, 0, l124, 8u32, l123)?;
                    l125 = l124;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l121, l125, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_22: {
                if s_i32_0 != 0 {
                    l126 = l106;
                    l127 = 2228223i64;
                    l128 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l129 = s_i32_0;
                    ops::i64_store(vm, 0, l129, 0u32, l127)?;
                    ops::i64_store(vm, 0, l129, 8u32, l128)?;
                    l130 = l129;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l126, l130, host)?;
                    l131 = s_i32_0;
                    l132 = l106;
                    l133 = 2228224i64;
                    l134 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l135 = s_i32_0;
                    ops::i64_store(vm, 0, l135, 0u32, l133)?;
                    ops::i64_store(vm, 0, l135, 8u32, l134)?;
                    l136 = l135;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l132, l136, host)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            l137 = l106;
                            l138 = 3342335i64;
                            l139 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l140 = s_i32_0;
                            ops::i64_store(vm, 0, l140, 0u32, l138)?;
                            ops::i64_store(vm, 0, l140, 8u32, l139)?;
                            l141 = l140;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l137, l141, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l142 = s_i32_0;
                    'blk_24: {
                        if l131 != 0 {
                            l143 = l106;
                            l144 = 1114112i64;
                            l145 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l146 = s_i32_0;
                            ops::i64_store(vm, 0, l146, 0u32, l144)?;
                            ops::i64_store(vm, 0, l146, 8u32, l145)?;
                            l147 = l146;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l143, l147, host)?;
                            l148 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l148, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_26: {
                                if l142 != 0 {
                                    l149 = l106;
                                    l150 = 2228224i64;
                                    l151 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l152 = s_i32_0;
                                    ops::i64_store(vm, 0, l152, 0u32, l150)?;
                                    ops::i64_store(vm, 0, l152, 8u32, l151)?;
                                    l153 = l152;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l149, l153, host)?;
                                    l154 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l154, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l155 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l155, host)?;
                    'blk_27: {
                        if s_i32_0 != 0 {
                            l156 = 1i32;
                            return Ok(l156);
                        } else {
                        }
                    }
                } else {
                }
            }
            l157 = l2;
            l158 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l157, l158, host)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l159 = 0i32;
    return Ok(l159);
    }

    #[inline(never)]
    pub fn f_1d2c5165adf6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l40, l41, host)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
    l43 = s_i32_0;
    l44 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l43, l44, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l45 = l12;
            l46 = 2i32;
            l47 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l45)?;
            ops::i32_store8(vm, 0, l49, 4u32, l46)?;
            ops::i32_store(vm, 0, l49, 8u32, l47)?;
            ops::i32_store(vm, 0, l49, 12u32, l48)?;
            l50 = l49;
            return Ok(l50);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
    l51 = s_i32_0;
    l52 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l51, l52, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l53 = l1;
            l54 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l55 = s_i32_0;
            vm.memory_copy(0, 0, l55, l53, 24i32, host)?;
            ops::i32_store8(vm, 0, l55, 17u32, l54)?;
            l56 = l55;
            l57 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l58 = s_i32_0;
            vm.memory_copy(0, 0, l58, l56, 24i32, host)?;
            ops::i32_store8(vm, 0, l58, 18u32, l57)?;
            l59 = l58;
            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
            l60 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l61 = s_i32_0;
            vm.memory_copy(0, 0, l61, l59, 24i32, host)?;
            ops::i32_store(vm, 0, l61, 20u32, l60)?;
            l62 = l61;
            l63 = l12;
            l64 = 1i32;
            l65 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l63)?;
            ops::i32_store8(vm, 0, l68, 4u32, l64)?;
            ops::i32_store(vm, 0, l68, 8u32, l65)?;
            ops::i32_store(vm, 0, l68, 12u32, l67)?;
            l69 = l68;
            return Ok(l69);
        } else {
        }
    }
    l70 = l12;
    l71 = 0i32;
    l72 = l1;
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
    }

    #[inline(never)]
    pub fn f_e7caacde29b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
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
    l11 = 0i32;
    l12 = 0i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, l10)?;
    ops::i32_store8(vm, 0, l16, 4u32, l11)?;
    ops::i32_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_6e1a527d80b5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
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
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l17, l21, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l22 = l0;
                    l23 = 261i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l26, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l27 = l0;
                            l28 = 262i64;
                            l29 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l30 = s_i32_0;
                            ops::i64_store(vm, 0, l30, 0u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            l31 = l30;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l27, l31, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l32 = l0;
                                    l33 = 263i64;
                                    l34 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l35 = s_i32_0;
                                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                    l36 = l35;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l32, l36, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l37 = l0;
                                            l38 = 268i64;
                                            l39 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l40 = s_i32_0;
                                            ops::i64_store(vm, 0, l40, 0u32, l38)?;
                                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                                            l41 = l40;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l37, l41, host)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l42 = l0;
                                                    l43 = 275i64;
                                                    l44 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l45 = s_i32_0;
                                                    ops::i64_store(vm, 0, l45, 0u32, l43)?;
                                                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                                                    l46 = l45;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l42, l46, host)?;
                                                    'blk_9: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l47 = l0;
                                                            l48 = 276i64;
                                                            l49 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l50 = s_i32_0;
                                                            ops::i64_store(vm, 0, l50, 0u32, l48)?;
                                                            ops::i64_store(vm, 0, l50, 8u32, l49)?;
                                                            l51 = l50;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l47, l51, host)?;
                                                            'blk_10: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l52 = l0;
                                                                    l53 = 279i64;
                                                                    l54 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l55 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                                                                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                                                                    l56 = l55;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, l56, host)?;
                                                                    'blk_11: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l57 = l0;
                                                                            l58 = 280i64;
                                                                            l59 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l60 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l60, 0u32, l58)?;
                                                                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                                                                            l61 = l60;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l57, l61, host)?;
                                                                            vm.deduct_1(host)?;
                                                                            'blk_12: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    l62 = l0;
                                                                                    l63 = 307i64;
                                                                                    l64 = 0i64;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                    l65 = s_i32_0;
                                                                                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                                                                                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                                                                                    l66 = l65;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l62, l66, host)?;
                                                                                    'blk_13: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            l67 = l0;
                                                                                            l68 = 310i64;
                                                                                            l69 = 0i64;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                            l70 = s_i32_0;
                                                                                            ops::i64_store(vm, 0, l70, 0u32, l68)?;
                                                                                            ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                                                                            l71 = l70;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l67, l71, host)?;
                                                                                            'blk_14: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i32_0 = 1i32;
                                                                                                } else {
                                                                                                    l72 = l0;
                                                                                                    l73 = 311i64;
                                                                                                    l74 = 0i64;
                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                    l75 = s_i32_0;
                                                                                                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                                                                                                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                                                                                                    l76 = l75;
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l72, l76, host)?;
                                                                                                    'blk_15: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            s_i32_0 = 1i32;
                                                                                                        } else {
                                                                                                            l77 = l0;
                                                                                                            l78 = 312i64;
                                                                                                            l79 = 0i64;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                            l80 = s_i32_0;
                                                                                                            ops::i64_store(vm, 0, l80, 0u32, l78)?;
                                                                                                            ops::i64_store(vm, 0, l80, 8u32, l79)?;
                                                                                                            l81 = l80;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l77, l81, host)?;
                                                                                                            'blk_16: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i32_0 = 1i32;
                                                                                                                } else {
                                                                                                                    l82 = l0;
                                                                                                                    l83 = 316i64;
                                                                                                                    l84 = 0i64;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                    l85 = s_i32_0;
                                                                                                                    ops::i64_store(vm, 0, l85, 0u32, l83)?;
                                                                                                                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                                                                                                                    l86 = l85;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l82, l86, host)?;
                                                                                                                    'blk_17: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = 1i32;
                                                                                                                        } else {
                                                                                                                            l87 = l0;
                                                                                                                            l88 = 514i64;
                                                                                                                            l89 = 0i64;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                            l90 = s_i32_0;
                                                                                                                            ops::i64_store(vm, 0, l90, 0u32, l88)?;
                                                                                                                            ops::i64_store(vm, 0, l90, 8u32, l89)?;
                                                                                                                            l91 = l90;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l87, l91, host)?;
                                                                                                                            'blk_18: {
                                                                                                                                if s_i32_0 != 0 {
                                                                                                                                    s_i32_0 = 1i32;
                                                                                                                                } else {
                                                                                                                                    l92 = l0;
                                                                                                                                    l93 = 515i64;
                                                                                                                                    l94 = 0i64;
                                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                    l95 = s_i32_0;
                                                                                                                                    ops::i64_store(vm, 0, l95, 0u32, l93)?;
                                                                                                                                    ops::i64_store(vm, 0, l95, 8u32, l94)?;
                                                                                                                                    l96 = l95;
                                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l92, l96, host)?;
                                                                                                                                    'blk_19: {
                                                                                                                                        if s_i32_0 != 0 {
                                                                                                                                            s_i32_0 = 1i32;
                                                                                                                                        } else {
                                                                                                                                            l97 = l0;
                                                                                                                                            l98 = 540i64;
                                                                                                                                            l99 = 0i64;
                                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                            l100 = s_i32_0;
                                                                                                                                            ops::i64_store(vm, 0, l100, 0u32, l98)?;
                                                                                                                                            ops::i64_store(vm, 0, l100, 8u32, l99)?;
                                                                                                                                            l101 = l100;
                                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l97, l101, host)?;
                                                                                                                                            'blk_20: {
                                                                                                                                                if s_i32_0 != 0 {
                                                                                                                                                    s_i32_0 = 1i32;
                                                                                                                                                } else {
                                                                                                                                                    l102 = l0;
                                                                                                                                                    l103 = 541i64;
                                                                                                                                                    l104 = 0i64;
                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                    l105 = s_i32_0;
                                                                                                                                                    ops::i64_store(vm, 0, l105, 0u32, l103)?;
                                                                                                                                                    ops::i64_store(vm, 0, l105, 8u32, l104)?;
                                                                                                                                                    l106 = l105;
                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l102, l106, host)?;
                                                                                                                                                    'blk_21: {
                                                                                                                                                        if s_i32_0 != 0 {
                                                                                                                                                            s_i32_0 = 1i32;
                                                                                                                                                        } else {
                                                                                                                                                            l107 = l0;
                                                                                                                                                            l108 = 559i64;
                                                                                                                                                            l109 = 0i64;
                                                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                            l110 = s_i32_0;
                                                                                                                                                            ops::i64_store(vm, 0, l110, 0u32, l108)?;
                                                                                                                                                            ops::i64_store(vm, 0, l110, 8u32, l109)?;
                                                                                                                                                            l111 = l110;
                                                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l107, l111, host)?;
                                                                                                                                                            'blk_22: {
                                                                                                                                                                if s_i32_0 != 0 {
                                                                                                                                                                    s_i32_0 = 1i32;
                                                                                                                                                                } else {
                                                                                                                                                                    l112 = l0;
                                                                                                                                                                    l113 = 560i64;
                                                                                                                                                                    l114 = 0i64;
                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                    l115 = s_i32_0;
                                                                                                                                                                    ops::i64_store(vm, 0, l115, 0u32, l113)?;
                                                                                                                                                                    ops::i64_store(vm, 0, l115, 8u32, l114)?;
                                                                                                                                                                    l116 = l115;
                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l112, l116, host)?;
                                                                                                                                                                    'blk_23: {
                                                                                                                                                                        if s_i32_0 != 0 {
                                                                                                                                                                            s_i32_0 = 1i32;
                                                                                                                                                                        } else {
                                                                                                                                                                            l117 = l0;
                                                                                                                                                                            l118 = 565i64;
                                                                                                                                                                            l119 = 0i64;
                                                                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                            l120 = s_i32_0;
                                                                                                                                                                            ops::i64_store(vm, 0, l120, 0u32, l118)?;
                                                                                                                                                                            ops::i64_store(vm, 0, l120, 8u32, l119)?;
                                                                                                                                                                            l121 = l120;
                                                                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l117, l121, host)?;
                                                                                                                                                                            'blk_24: {
                                                                                                                                                                                if s_i32_0 != 0 {
                                                                                                                                                                                    s_i32_0 = 1i32;
                                                                                                                                                                                } else {
                                                                                                                                                                                    l122 = l0;
                                                                                                                                                                                    vm.deduct_1(host)?;
                                                                                                                                                                                    l123 = 584i64;
                                                                                                                                                                                    l124 = 0i64;
                                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                    l125 = s_i32_0;
                                                                                                                                                                                    ops::i64_store(vm, 0, l125, 0u32, l123)?;
                                                                                                                                                                                    ops::i64_store(vm, 0, l125, 8u32, l124)?;
                                                                                                                                                                                    l126 = l125;
                                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l122, l126, host)?;
                                                                                                                                                                                    'blk_25: {
                                                                                                                                                                                        if s_i32_0 != 0 {
                                                                                                                                                                                            s_i32_0 = 1i32;
                                                                                                                                                                                        } else {
                                                                                                                                                                                            l127 = l0;
                                                                                                                                                                                            l128 = 585i64;
                                                                                                                                                                                            l129 = 0i64;
                                                                                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                            l130 = s_i32_0;
                                                                                                                                                                                            ops::i64_store(vm, 0, l130, 0u32, l128)?;
                                                                                                                                                                                            ops::i64_store(vm, 0, l130, 8u32, l129)?;
                                                                                                                                                                                            l131 = l130;
                                                                                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l127, l131, host)?;
                                                                                                                                                                                            'blk_26: {
                                                                                                                                                                                                if s_i32_0 != 0 {
                                                                                                                                                                                                    s_i32_0 = 1i32;
                                                                                                                                                                                                } else {
                                                                                                                                                                                                    l132 = l0;
                                                                                                                                                                                                    l133 = 610i64;
                                                                                                                                                                                                    l134 = 0i64;
                                                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                    l135 = s_i32_0;
                                                                                                                                                                                                    ops::i64_store(vm, 0, l135, 0u32, l133)?;
                                                                                                                                                                                                    ops::i64_store(vm, 0, l135, 8u32, l134)?;
                                                                                                                                                                                                    l136 = l135;
                                                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l132, l136, host)?;
                                                                                                                                                                                                    'blk_27: {
                                                                                                                                                                                                        if s_i32_0 != 0 {
                                                                                                                                                                                                            s_i32_0 = 1i32;
                                                                                                                                                                                                        } else {
                                                                                                                                                                                                            l137 = l0;
                                                                                                                                                                                                            l138 = 616i64;
                                                                                                                                                                                                            l139 = 0i64;
                                                                                                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                            l140 = s_i32_0;
                                                                                                                                                                                                            ops::i64_store(vm, 0, l140, 0u32, l138)?;
                                                                                                                                                                                                            ops::i64_store(vm, 0, l140, 8u32, l139)?;
                                                                                                                                                                                                            l141 = l140;
                                                                                                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l137, l141, host)?;
                                                                                                                                                                                                            'blk_28: {
                                                                                                                                                                                                                if s_i32_0 != 0 {
                                                                                                                                                                                                                    s_i32_0 = 1i32;
                                                                                                                                                                                                                } else {
                                                                                                                                                                                                                    l142 = l0;
                                                                                                                                                                                                                    l143 = 638i64;
                                                                                                                                                                                                                    l144 = 0i64;
                                                                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                                                    l145 = s_i32_0;
                                                                                                                                                                                                                    ops::i64_store(vm, 0, l145, 0u32, l143)?;
                                                                                                                                                                                                                    ops::i64_store(vm, 0, l145, 8u32, l144)?;
                                                                                                                                                                                                                    l146 = l145;
                                                                                                                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l142, l146, host)?;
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
    l147 = s_i32_0;
    return Ok(l147);
    }

    #[inline(never)]
    pub fn f_959b3ab66a0c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l4 = 63i64;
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
    pub fn f_1c160805d058(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l5 = 63i64;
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 64i64, host)?;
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
    pub fn f_8c6bc93e86b0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l35: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l2, host)?;
    l3 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l4 = s_i32_0;
    l5 = l3;
    l6 = l1;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l4, l5, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l8 = s_i32_0;
            l9 = l0;
            l10 = 1i32;
            l11 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l9)?;
            ops::i32_store8(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
            l14 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 8u32)?;
                    l17 = s_i32_0;
                    l18 = l0;
                    l19 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 49i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l20, 16u32, 8097862596032687944i64)?;
                    ops::i64_store(vm, 0, l20, 24u32, 2340029477534917217i64)?;
                    ops::i64_store(vm, 0, l20, 32u32, 7598805550980558441i64)?;
                    ops::i64_store(vm, 0, l20, 40u32, 7308332162361618031i64)?;
                    ops::i32_store8(vm, 0, l20, 48u32, 100i32)?;
                    l21 = l20;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l21, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, l18)?;
                    ops::i32_store8(vm, 0, l23, 4u32, l19)?;
                    ops::i32_store(vm, 0, l23, 8u32, l22)?;
                    l24 = l23;
                    return Ok(l24);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l25 = s_i32_0;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l26, host)?;
                    l27 = s_i32_0;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l28, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            l29 = l0;
                            l30 = 0i32;
                            l31 = l27;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, l29)?;
                            ops::i32_store8(vm, 0, l32, 4u32, l30)?;
                            ops::i32_store(vm, 0, l32, 8u32, l31)?;
                            l33 = l32;
                            return Ok(l33);
                        } else {
                        }
                    }
                    l34 = l0;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
                    l35 = s_i32_0;
                    l36 = l3;
                    l37 = l1;
                    l38 = l27;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 10usize, l35, l36, l37, l38, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l40 = s_i32_0;
                    vm.memory_copy(0, 0, l40, l34, 12i32, host)?;
                    ops::i32_store(vm, 0, l40, 0u32, l39)?;
                    l41 = l40;
                    l42 = l41;
                    l43 = 1i32;
                    l44 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l42)?;
                    ops::i32_store8(vm, 0, l45, 4u32, l43)?;
                    ops::i32_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    return Ok(l46);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_000b54c68daf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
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
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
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
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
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
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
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
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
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
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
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
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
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
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    l4 = l3;
    l5 = 4096i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l6 = s_i64_0;
    l8 = l3;
    l9 = l6;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l8, l9, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
    l7 = s_i32_0;
    l10 = l0;
    l11 = 0i32;
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l12 = l15;
    l16 = 0i32;
    l17 = 0i32;
    l18 = 0i32;
    l20 = 1114112i64;
    l21 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    l19 = l22;
    l23 = 0i32;
    l24 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l25 = l24;
            l26 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l27 = l1;
            l28 = l24;
            l29 = 1114112i64;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l27, l28, l32, host)?;
            l33 = s_i32_0;
            l34 = l33;
            l35 = 1114367i64;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l34, l38, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l39 = l7;
                    l40 = l33;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l39, l40, host)?;
                    l41 = l24;
                    l42 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l41, l42, host)?;
                    l43 = s_i64_0;
                    l44 = l43;
                    l45 = l3;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l44, l45, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l46 = l1;
                            l47 = l43;
                            l48 = 1114112i64;
                            l49 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l50 = s_i32_0;
                            ops::i64_store(vm, 0, l50, 0u32, l48)?;
                            ops::i64_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l46, l47, l51, host)?;
                            l52 = s_i32_0;
                            l53 = l7;
                            l54 = l52;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l53, l54, host)?;
                            l19 = l52;
                            l23 = 1i32;
                            l55 = l43;
                            l56 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l55, l56, host)?;
                            l24 = s_i64_0;
                        } else {
                            l19 = l33;
                            l23 = 1i32;
                            l24 = l43;
                        }
                    }
                    continue 'blk_3;
                } else {
                }
            }
            'blk_6: {
                if l11 != 0 {
                    l57 = l33;
                    l58 = l12;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l57, l58, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l11 = 0i32;
                            l59 = l7;
                            l60 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l59, l60, host)?;
                            l19 = l33;
                        } else {
                            l61 = l33;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l61, host)?;
                            l62 = s_i32_0;
                            l63 = l62;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l63, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l64 = l2;
                                    l65 = l62;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l64, l65, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l66 = l10;
                                    l67 = l62;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l66, l67, host)?;
                                    l68 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
                                    l69 = s_i32_0;
                                    l70 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l69, l70, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l71 = l68;
                                            return Ok(l71);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
                                    l72 = s_i32_0;
                                    l73 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l72, l73, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
                                            l74 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l74, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            l75 = l7;
                                            s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
                                            l76 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l75, l76, host)?;
                                            l19 = l33;
                                            l23 = 1i32;
                                            l77 = l24;
                                            l78 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l77, l78, host)?;
                                            l24 = s_i64_0;
                                            continue 'blk_3;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l79 = l7;
                            l80 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l79, l80, host)?;
                            l19 = l33;
                        }
                    }
                    l23 = 1i32;
                    l81 = l24;
                    l82 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l81, l82, host)?;
                    l24 = s_i64_0;
                    continue 'blk_3;
                } else {
                }
            }
            'blk_13: {
                if l16 != 0 {
                    l83 = l33;
                    l84 = 1114383i64;
                    l85 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    l87 = l86;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l83, l87, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l16 = 0i32;
                            vm.deduct_1(host)?;
                            l88 = l7;
                            l89 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l88, l89, host)?;
                            l19 = l33;
                        } else {
                            l90 = l33;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l90, host)?;
                            l91 = s_i32_0;
                            l92 = l91;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l92, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    l93 = l2;
                                    l94 = l91;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l93, l94, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l95 = l10;
                                    l96 = l91;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l95, l96, host)?;
                                    l97 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
                                    l98 = s_i32_0;
                                    l99 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l98, l99, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l100 = l97;
                                            return Ok(l100);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
                                    l101 = s_i32_0;
                                    l102 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l101, l102, host)?;
                                    'blk_18: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                                            l103 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l103, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            l104 = l7;
                                            s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                                            l105 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l104, l105, host)?;
                                            l19 = l33;
                                            l23 = 1i32;
                                            l106 = l24;
                                            l107 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l106, l107, host)?;
                                            l24 = s_i64_0;
                                            continue 'blk_3;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l108 = l7;
                            l109 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l108, l109, host)?;
                            l19 = l33;
                        }
                    }
                    l23 = 1i32;
                    l110 = l24;
                    l111 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l110, l111, host)?;
                    l24 = s_i64_0;
                    continue 'blk_3;
                } else {
                }
            }
            'blk_20: {
                if l17 != 0 {
                    l112 = l33;
                    l113 = 1114373i64;
                    l114 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i64_store(vm, 0, l115, 0u32, l113)?;
                    ops::i64_store(vm, 0, l115, 8u32, l114)?;
                    l116 = l115;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l112, l116, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            vm.deduct_1(host)?;
                            l17 = 0i32;
                            l18 = 0i32;
                            l117 = l7;
                            l118 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l117, l118, host)?;
                            l19 = l33;
                        } else {
                            vm.deduct_1(host)?;
                            l119 = l33;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l119, host)?;
                            l120 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l18, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    l121 = l120;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l121, host)?;
                                    'blk_23: {
                                        if s_i32_0 != 0 {
                                            l122 = l2;
                                            l123 = l120;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l122, l123, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l23, host)?;
                                                    'blk_25: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l124 = l19;
                                                            l125 = 1114728i64;
                                                            l126 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l127 = s_i32_0;
                                                            ops::i64_store(vm, 0, l127, 0u32, l125)?;
                                                            ops::i64_store(vm, 0, l127, 8u32, l126)?;
                                                            l128 = l127;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l124, l128, host)?;
                                                            'blk_26: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l129 = l19;
                                                                    l130 = 1114752i64;
                                                                    l131 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l132 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l132, 0u32, l130)?;
                                                                    ops::i64_store(vm, 0, l132, 8u32, l131)?;
                                                                    l133 = l132;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l129, l133, host)?;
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
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l134 = s_i32_0;
                            'blk_27: {
                                if l134 != 0 {
                                    l135 = l10;
                                    l136 = l120;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l135, l136, host)?;
                                    l137 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l137, 0u32)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l137, 4u32)?;
                                    l138 = s_i32_0;
                                    l139 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l138, l139, host)?;
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            l140 = l137;
                                            return Ok(l140);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l137, 4u32)?;
                                    l141 = s_i32_0;
                                    l142 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l141, l142, host)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l137, 8u32)?;
                                            l143 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l143, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            l144 = l7;
                                            s_i32_0 = ops::i32_load(vm, 0, l137, 8u32)?;
                                            l145 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l144, l145, host)?;
                                            l19 = l33;
                                            l23 = 1i32;
                                            l146 = l24;
                                            l147 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l146, l147, host)?;
                                            l24 = s_i64_0;
                                            continue 'blk_3;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l148 = l7;
                            l149 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l148, l149, host)?;
                            l19 = l33;
                        }
                    }
                    l23 = 1i32;
                    l150 = l24;
                    l151 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l150, l151, host)?;
                    l24 = s_i64_0;
                    continue 'blk_3;
                } else {
                }
            }
            l152 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l152, host)?;
            'blk_31: {
                if s_i32_0 != 0 {
                    l11 = 1i32;
                    l153 = 1114360i64;
                    l154 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l155 = s_i32_0;
                    ops::i64_store(vm, 0, l155, 0u32, l153)?;
                    ops::i64_store(vm, 0, l155, 8u32, l154)?;
                    l12 = l155;
                    vm.deduct_1(host)?;
                    l156 = l7;
                    l157 = l33;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l156, l157, host)?;
                    l19 = l33;
                } else {
                    l158 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l158, host)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            l11 = 1i32;
                            l159 = 1114363i64;
                            l160 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l161 = s_i32_0;
                            ops::i64_store(vm, 0, l161, 0u32, l159)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l161, 8u32, l160)?;
                            l12 = l161;
                            l162 = l7;
                            l163 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l162, l163, host)?;
                            l19 = l33;
                        } else {
                            l164 = l33;
                            l165 = 1114382i64;
                            l166 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l167 = s_i32_0;
                            ops::i64_store(vm, 0, l167, 0u32, l165)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l167, 8u32, l166)?;
                            l168 = l167;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l164, l168, host)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    l16 = 1i32;
                                    l169 = l7;
                                    l170 = l33;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l169, l170, host)?;
                                    l19 = l33;
                                } else {
                                    l171 = l33;
                                    l172 = 1114372i64;
                                    l173 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l174 = s_i32_0;
                                    ops::i64_store(vm, 0, l174, 0u32, l172)?;
                                    ops::i64_store(vm, 0, l174, 8u32, l173)?;
                                    l175 = l174;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l171, l175, host)?;
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            l17 = 1i32;
                                            l176 = l1;
                                            l177 = l24;
                                            l178 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l177, l178, host)?;
                                            l179 = s_i64_0;
                                            l180 = 1114112i64;
                                            l181 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l182 = s_i32_0;
                                            ops::i64_store(vm, 0, l182, 0u32, l180)?;
                                            ops::i64_store(vm, 0, l182, 8u32, l181)?;
                                            l183 = l182;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l176, l179, l183, host)?;
                                            l184 = s_i32_0;
                                            l185 = l1;
                                            l186 = l24;
                                            l187 = 2i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l186, l187, host)?;
                                            l188 = s_i64_0;
                                            l189 = 1114112i64;
                                            l190 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l191 = s_i32_0;
                                            ops::i64_store(vm, 0, l191, 0u32, l189)?;
                                            ops::i64_store(vm, 0, l191, 8u32, l190)?;
                                            l192 = l191;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l185, l188, l192, host)?;
                                            l193 = s_i32_0;
                                            l194 = l184;
                                            l195 = 1114752i64;
                                            l196 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l197 = s_i32_0;
                                            ops::i64_store(vm, 0, l197, 0u32, l195)?;
                                            ops::i64_store(vm, 0, l197, 8u32, l196)?;
                                            l198 = l197;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l194, l198, host)?;
                                            'blk_35: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l199 = l184;
                                                    l200 = 1114374i64;
                                                    l201 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l202 = s_i32_0;
                                                    ops::i64_store(vm, 0, l202, 0u32, l200)?;
                                                    ops::i64_store(vm, 0, l202, 8u32, l201)?;
                                                    l203 = l202;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l199, l203, host)?;
                                                    'blk_36: {
                                                        if s_i32_0 != 0 {
                                                            l204 = l193;
                                                            l205 = 1114752i64;
                                                            l206 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l207 = s_i32_0;
                                                            ops::i64_store(vm, 0, l207, 0u32, l205)?;
                                                            ops::i64_store(vm, 0, l207, 8u32, l206)?;
                                                            l208 = l207;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l204, l208, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                            l18 = s_i32_0;
                                            l209 = l7;
                                            l210 = l33;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l209, l210, host)?;
                                            l19 = l33;
                                        } else {
                                            l211 = l33;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l211, host)?;
                                            l212 = s_i32_0;
                                            l213 = l212;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l213, host)?;
                                            'blk_37: {
                                                if s_i32_0 != 0 {
                                                    l214 = l2;
                                                    l215 = l212;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l214, l215, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                                    'blk_38: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l23, host)?;
                                                            'blk_39: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l216 = l19;
                                                                    l217 = 1114728i64;
                                                                    l218 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l219 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l219, 0u32, l217)?;
                                                                    ops::i64_store(vm, 0, l219, 8u32, l218)?;
                                                                    l220 = l219;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l216, l220, host)?;
                                                                    'blk_40: {
                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                            l221 = l19;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l221, host)?;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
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
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            l222 = s_i32_0;
                                            'blk_41: {
                                                if l222 != 0 {
                                                    l223 = l10;
                                                    l224 = l212;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l223, l224, host)?;
                                                    l225 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l225, 0u32)?;
                                                    l10 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l225, 4u32)?;
                                                    l226 = s_i32_0;
                                                    l227 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l226, l227, host)?;
                                                    'blk_42: {
                                                        if s_i32_0 != 0 {
                                                            l228 = l225;
                                                            return Ok(l228);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l225, 4u32)?;
                                                    l229 = s_i32_0;
                                                    l230 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l229, l230, host)?;
                                                    'blk_43: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l225, 8u32)?;
                                                            l231 = s_i32_0;
                                                            l232 = l231;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l232, host)?;
                                                            'blk_44: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l233 = l231;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l233, host)?;
                                                                }
                                                            }
                                                            'blk_45: {
                                                                if s_i32_0 != 0 {
                                                                    l234 = l7;
                                                                    l235 = l231;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l234, l235, host)?;
                                                                    l19 = l33;
                                                                    l23 = 1i32;
                                                                    l236 = l24;
                                                                    l237 = 1i64;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l236, l237, host)?;
                                                                    l24 = s_i64_0;
                                                                    continue 'blk_3;
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                            l238 = l7;
                                            l239 = l33;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l238, l239, host)?;
                                            l19 = l33;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l23 = 1i32;
            l240 = l24;
            l241 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l240, l241, host)?;
            l24 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l242 = l10;
    l243 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l7, host)?;
    l244 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l245 = s_i32_0;
    ops::i32_store(vm, 0, l245, 0u32, l242)?;
    ops::i32_store8(vm, 0, l245, 4u32, l243)?;
    ops::i32_store(vm, 0, l245, 8u32, l244)?;
    l246 = l245;
    return Ok(l246);
    }

    #[inline(never)]
    pub fn f_b1a84a497a57(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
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
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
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
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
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
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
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
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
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
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
    let mut l220: i32 = 0i32;
    let mut l221: i64 = 0i64;
    let mut l222: i64 = 0i64;
    let mut l223: i64 = 0i64;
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
    let mut l238: i64 = 0i64;
    let mut l239: i64 = 0i64;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i64 = 0i64;
    let mut l243: i64 = 0i64;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i64 = 0i64;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i64 = 0i64;
    let mut l251: i64 = 0i64;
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
    let mut l284: i64 = 0i64;
    let mut l285: i64 = 0i64;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i64 = 0i64;
    let mut l290: i64 = 0i64;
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
    let mut l324: i64 = 0i64;
    let mut l325: i64 = 0i64;
    let mut l326: i32 = 0i32;
    let mut l327: i64 = 0i64;
    let mut l328: i64 = 0i64;
    let mut l329: i64 = 0i64;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i64 = 0i64;
    let mut l334: i64 = 0i64;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i64 = 0i64;
    let mut l339: i64 = 0i64;
    let mut l340: i64 = 0i64;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i64 = 0i64;
    let mut l345: i64 = 0i64;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i64 = 0i64;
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
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i64 = 0i64;
    let mut l371: i64 = 0i64;
    let mut l372: i64 = 0i64;
    let mut l373: i64 = 0i64;
    let mut l374: i64 = 0i64;
    let mut l375: i64 = 0i64;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i64 = 0i64;
    let mut l379: i32 = 0i32;
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i64 = 0i64;
    let mut l383: i64 = 0i64;
    let mut l384: i32 = 0i32;
    let mut l385: i32 = 0i32;
    let mut l386: i32 = 0i32;
    let mut l387: i32 = 0i32;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i32 = 0i32;
    let mut l391: i32 = 0i32;
    let mut l392: i64 = 0i64;
    let mut l393: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    l4 = l2;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l0;
            l6 = 1i32;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store8(vm, 0, l10, 4u32, l6)?;
            ops::i32_store8(vm, 0, l10, 5u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l14 = s_i32_0;
    l15 = l14;
    l16 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l16, host)?;
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l15, l17, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l18 = s_i32_0;
    l19 = l18;
    l20 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l20, host)?;
    l21 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l19, l21, host)?;
    l22 = 0i64;
    l23 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l24 = l22;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l14, host)?;
            l25 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l24, l25, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l26 = l22;
            l27 = l26;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l14, host)?;
            l28 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l27, l28, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l29 = 1i32;
                    l30 = l14;
                    l31 = l26;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l30, l31, host)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store8(vm, 0, l33, 0u32, l29)?;
                    ops::i32_store(vm, 0, l33, 4u32, l32)?;
                    s_i32_0 = l33;
                } else {
                    l34 = 0i32;
                    l35 = 0i64;
                    l36 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l34)?;
                    ops::i32_store(vm, 0, l39, 4u32, l38)?;
                    s_i32_0 = l39;
                }
            }
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = l41;
                } else {
                    l42 = 0i64;
                    l43 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    s_i32_0 = l44;
                }
            }
            l45 = s_i32_0;
            l46 = l22;
            l47 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l46, l47, host)?;
            l22 = s_i64_0;
            l48 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l48, host)?;
            l49 = s_i32_0;
            l50 = l23;
            l51 = 1i32;
            l52 = 1114697i64;
            l53 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i64_store(vm, 0, l54, 0u32, l52)?;
            ops::i64_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            l56 = 1i32;
            l57 = l49;
            l58 = 0i32;
            l59 = 1114112i64;
            l60 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l50, l51, l55, l56, l57, l58, l62, host)?;
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l64 = l23;
                    l65 = 0i32;
                    l66 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l63, 12u32)?;
                    l67 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l64)?;
                    ops::i32_store8(vm, 0, l68, 4u32, l65)?;
                    ops::i32_store8(vm, 0, l68, 5u32, l66)?;
                    ops::i32_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    return Ok(l69);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
            l70 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l70, 0u32)?;
            l71 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
            l72 = s_i32_0;
            l73 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l73, l72) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l71, ops::i32_mul(l73, 4i32)), 0u32)?;
                    l74 = s_i32_0;
                    'blk_9: {
                        s_i32_0 = ops::i32_load(vm, 0, l74, 12u32)?;
                        l75 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l75, host)?;
                        l76 = s_i32_0;
                        l77 = l76;
                        l78 = l13;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l77, l78, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l79 = l23;
                                l80 = 1i32;
                                l81 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l82 = s_i32_0;
                                ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                l83 = l82;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l84 = s_i32_0;
                                ops::i32_store(vm, 0, l84, 0u32, l79)?;
                                ops::i32_store8(vm, 0, l84, 4u32, l80)?;
                                ops::i32_store8(vm, 0, l84, 5u32, l81)?;
                                ops::i32_store(vm, 0, l84, 8u32, l83)?;
                                l85 = l84;
                                return Ok(l85);
                            } else {
                            }
                        }
                        l86 = 0i32;
                        l87 = 0i64;
                        'blk_11: {
                            'blk_12: loop {
                                vm.deduct_1(host)?;
                                l88 = l87;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                l89 = s_i64_0;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l88, l89, host)?;
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_11;
                                }
                                l90 = l87;
                                l91 = l90;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                l92 = s_i64_0;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l91, l92, host)?;
                                'blk_13: {
                                    if s_i32_0 != 0 {
                                        l93 = 1i32;
                                        l94 = l18;
                                        l95 = l90;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l94, l95, host)?;
                                        l96 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l97 = s_i32_0;
                                        ops::i32_store8(vm, 0, l97, 0u32, l93)?;
                                        ops::i32_store(vm, 0, l97, 4u32, l96)?;
                                        s_i32_0 = l97;
                                    } else {
                                        l98 = 0i32;
                                        l99 = 0i64;
                                        l100 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l101 = s_i32_0;
                                        ops::i64_store(vm, 0, l101, 0u32, l99)?;
                                        ops::i64_store(vm, 0, l101, 8u32, l100)?;
                                        l102 = l101;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l103 = s_i32_0;
                                        ops::i32_store8(vm, 0, l103, 0u32, l98)?;
                                        ops::i32_store(vm, 0, l103, 4u32, l102)?;
                                        s_i32_0 = l103;
                                    }
                                }
                                l104 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l104, 0u32)?;
                                'blk_14: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l104, 4u32)?;
                                        l105 = s_i32_0;
                                        s_i32_0 = l105;
                                    } else {
                                        break 'blk_11;
                                    }
                                }
                                l106 = s_i32_0;
                                l107 = l106;
                                l108 = l76;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l107, l108, host)?;
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        l86 = 1i32;
                                        break 'blk_11;
                                    } else {
                                    }
                                }
                                l109 = l87;
                                l110 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l109, l110, host)?;
                                l87 = s_i64_0;
                                continue 'blk_12;
                                break 'blk_12;
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l86, host)?;
                        'blk_16: {
                            if s_i32_0 != 0 {
                                l111 = l18;
                                l112 = l76;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l111, l112, host)?;
                                l113 = l14;
                                l114 = l76;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l113, l114, host)?;
                            } else {
                            }
                        }
                    }
                    l73 = ops::i32_add(l73, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            l115 = l23;
            l116 = 1i32;
            l117 = 1114697i64;
            l118 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i64_store(vm, 0, l119, 0u32, l117)?;
            ops::i64_store(vm, 0, l119, 8u32, l118)?;
            l120 = l119;
            l121 = 0i32;
            l122 = 1114112i64;
            l123 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l124 = s_i32_0;
            ops::i64_store(vm, 0, l124, 0u32, l122)?;
            ops::i64_store(vm, 0, l124, 8u32, l123)?;
            l125 = l124;
            l126 = 1i32;
            l127 = l49;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l115, l116, l120, l121, l125, l126, l127, host)?;
            l128 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l128, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l128, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l129 = l23;
                    l130 = 0i32;
                    l131 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l128, 12u32)?;
                    l132 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l133 = s_i32_0;
                    ops::i32_store(vm, 0, l133, 0u32, l129)?;
                    ops::i32_store8(vm, 0, l133, 4u32, l130)?;
                    ops::i32_store8(vm, 0, l133, 5u32, l131)?;
                    ops::i32_store(vm, 0, l133, 8u32, l132)?;
                    vm.deduct_1(host)?;
                    l134 = l133;
                    return Ok(l134);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l128, 8u32)?;
            l135 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l135, 0u32)?;
            l136 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
            l137 = s_i32_0;
            l138 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l138, l137) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l136, ops::i32_mul(l138, 4i32)), 0u32)?;
                    l139 = s_i32_0;
                    'blk_20: {
                        s_i32_0 = ops::i32_load(vm, 0, l139, 8u32)?;
                        l140 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l140, host)?;
                        l141 = s_i32_0;
                        l142 = l141;
                        l143 = l13;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l142, l143, host)?;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                l144 = l23;
                                l145 = 1i32;
                                l146 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l147 = s_i32_0;
                                ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                                ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                                l148 = l147;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l149 = s_i32_0;
                                ops::i32_store(vm, 0, l149, 0u32, l144)?;
                                ops::i32_store8(vm, 0, l149, 4u32, l145)?;
                                ops::i32_store8(vm, 0, l149, 5u32, l146)?;
                                ops::i32_store(vm, 0, l149, 8u32, l148)?;
                                l150 = l149;
                                return Ok(l150);
                            } else {
                            }
                        }
                        l151 = 0i32;
                        l152 = 0i64;
                        'blk_22: {
                            'blk_23: loop {
                                vm.deduct_1(host)?;
                                l153 = l152;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                l154 = s_i64_0;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l153, l154, host)?;
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_22;
                                }
                                l155 = l152;
                                l156 = l155;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                l157 = s_i64_0;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l156, l157, host)?;
                                'blk_24: {
                                    if s_i32_0 != 0 {
                                        l158 = 1i32;
                                        l159 = l18;
                                        l160 = l155;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l159, l160, host)?;
                                        l161 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l162 = s_i32_0;
                                        ops::i32_store8(vm, 0, l162, 0u32, l158)?;
                                        ops::i32_store(vm, 0, l162, 4u32, l161)?;
                                        s_i32_0 = l162;
                                    } else {
                                        l163 = 0i32;
                                        l164 = 0i64;
                                        l165 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l166 = s_i32_0;
                                        ops::i64_store(vm, 0, l166, 0u32, l164)?;
                                        ops::i64_store(vm, 0, l166, 8u32, l165)?;
                                        l167 = l166;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l168 = s_i32_0;
                                        ops::i32_store8(vm, 0, l168, 0u32, l163)?;
                                        ops::i32_store(vm, 0, l168, 4u32, l167)?;
                                        s_i32_0 = l168;
                                    }
                                }
                                l169 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l169, 0u32)?;
                                'blk_25: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l169, 4u32)?;
                                        l170 = s_i32_0;
                                        s_i32_0 = l170;
                                    } else {
                                        break 'blk_22;
                                    }
                                }
                                l171 = s_i32_0;
                                l172 = l171;
                                l173 = l141;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l172, l173, host)?;
                                'blk_26: {
                                    if s_i32_0 != 0 {
                                        l151 = 1i32;
                                        break 'blk_22;
                                    } else {
                                    }
                                }
                                l174 = l152;
                                l175 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l174, l175, host)?;
                                l152 = s_i64_0;
                                continue 'blk_23;
                                break 'blk_23;
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l151, host)?;
                        'blk_27: {
                            if s_i32_0 != 0 {
                                l176 = l18;
                                l177 = l141;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l176, l177, host)?;
                                l178 = l14;
                                l179 = l141;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l178, l179, host)?;
                            } else {
                            }
                        }
                    }
                    l138 = ops::i32_add(l138, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            l180 = l23;
            l181 = l49;
            l182 = 1114723i64;
            l183 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l184 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l184, 0u32, l182)?;
            ops::i64_store(vm, 0, l184, 8u32, l183)?;
            l185 = l184;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l180, l181, l185, host)?;
            l186 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l186, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l186, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    l187 = l23;
                    l188 = 0i32;
                    l189 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l186, 12u32)?;
                    l190 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l191 = s_i32_0;
                    ops::i32_store(vm, 0, l191, 0u32, l187)?;
                    ops::i32_store8(vm, 0, l191, 4u32, l188)?;
                    ops::i32_store8(vm, 0, l191, 5u32, l189)?;
                    ops::i32_store(vm, 0, l191, 8u32, l190)?;
                    l192 = l191;
                    return Ok(l192);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l186, 8u32)?;
            l193 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l193, 0u32)?;
            l194 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l193, 4u32)?;
            l195 = s_i32_0;
            l196 = 0i32;
            'blk_29: {
                'blk_30: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l196, l195) != 0 {
                        break 'blk_29;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l194, ops::i32_mul(l196, 4i32)), 0u32)?;
                    l197 = s_i32_0;
                    'blk_31: {
                        l198 = l23;
                        s_i32_0 = ops::i32_load(vm, 0, l197, 0u32)?;
                        l199 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l198, l199, host)?;
                        l200 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l200, 0u32)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l200, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                        'blk_32: {
                            if s_i32_0 != 0 {
                                l201 = l200;
                                return Ok(l201);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l200, 5u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                        'blk_33: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l197, 4u32)?;
                                l202 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l202, host)?;
                                l203 = s_i32_0;
                                l204 = l203;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l204, host)?;
                                'blk_34: {
                                    if s_i32_0 != 0 {
                                        l205 = l23;
                                        l206 = l203;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l205, l206, host)?;
                                        l207 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l207, 0u32)?;
                                        l23 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l207, 4u32)?;
                                        l208 = s_i32_0;
                                        l209 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l208, l209, host)?;
                                        'blk_35: {
                                            if s_i32_0 != 0 {
                                                l210 = l23;
                                                l211 = 0i32;
                                                l212 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l207, 8u32)?;
                                                l213 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l214 = s_i32_0;
                                                ops::i32_store(vm, 0, l214, 0u32, l210)?;
                                                ops::i32_store8(vm, 0, l214, 4u32, l211)?;
                                                ops::i32_store8(vm, 0, l214, 5u32, l212)?;
                                                ops::i32_store(vm, 0, l214, 8u32, l213)?;
                                                l215 = l214;
                                                return Ok(l215);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l207, 4u32)?;
                                        l216 = s_i32_0;
                                        l217 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l216, l217, host)?;
                                        'blk_36: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l207, 8u32)?;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 19usize, s_i32_0, host)?;
                                                l218 = s_i64_0;
                                                l219 = 1i64;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 20usize, l218, l219, host)?;
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_37: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l207, 8u32)?;
                                                l220 = s_i32_0;
                                                l221 = 0i64;
                                                l222 = 1114112i64;
                                                l223 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l224 = s_i32_0;
                                                ops::i64_store(vm, 0, l224, 0u32, l222)?;
                                                ops::i64_store(vm, 0, l224, 8u32, l223)?;
                                                l225 = l224;
                                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l220, l221, l225, host)?;
                                                l226 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l226, host)?;
                                                l227 = s_i32_0;
                                                l228 = l227;
                                                l229 = l13;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l228, l229, host)?;
                                                'blk_38: {
                                                    if s_i32_0 != 0 {
                                                        l230 = l23;
                                                        l231 = 1i32;
                                                        l232 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l233 = s_i32_0;
                                                        ops::i32_store(vm, 0, l233, 0u32, ops::i32_add(l233, 16i32))?;
                                                        ops::i32_store(vm, 0, l233, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l233, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l233, 12u32, 1i32)?;
                                                        l234 = l233;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                        l235 = s_i32_0;
                                                        ops::i32_store(vm, 0, l235, 0u32, l230)?;
                                                        ops::i32_store8(vm, 0, l235, 4u32, l231)?;
                                                        ops::i32_store8(vm, 0, l235, 5u32, l232)?;
                                                        ops::i32_store(vm, 0, l235, 8u32, l234)?;
                                                        l236 = l235;
                                                        return Ok(l236);
                                                    } else {
                                                    }
                                                }
                                                l237 = 0i32;
                                                l238 = 0i64;
                                                'blk_39: {
                                                    'blk_40: loop {
                                                        vm.deduct_1(host)?;
                                                        l239 = l238;
                                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                                        l240 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l239, l240, host)?;
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            break 'blk_39;
                                                        }
                                                        l241 = l238;
                                                        l242 = l241;
                                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                                        l243 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l242, l243, host)?;
                                                        'blk_41: {
                                                            if s_i32_0 != 0 {
                                                                l244 = 1i32;
                                                                l245 = l18;
                                                                l246 = l241;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l245, l246, host)?;
                                                                l247 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                l248 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l248, 0u32, l244)?;
                                                                ops::i32_store(vm, 0, l248, 4u32, l247)?;
                                                                s_i32_0 = l248;
                                                            } else {
                                                                l249 = 0i32;
                                                                l250 = 0i64;
                                                                l251 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                l252 = s_i32_0;
                                                                ops::i64_store(vm, 0, l252, 0u32, l250)?;
                                                                ops::i64_store(vm, 0, l252, 8u32, l251)?;
                                                                l253 = l252;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                l254 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l254, 0u32, l249)?;
                                                                ops::i32_store(vm, 0, l254, 4u32, l253)?;
                                                                s_i32_0 = l254;
                                                            }
                                                        }
                                                        l255 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l255, 0u32)?;
                                                        'blk_42: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l255, 4u32)?;
                                                                l256 = s_i32_0;
                                                                s_i32_0 = l256;
                                                            } else {
                                                                break 'blk_39;
                                                            }
                                                        }
                                                        l257 = s_i32_0;
                                                        l258 = l257;
                                                        l259 = l227;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l258, l259, host)?;
                                                        'blk_43: {
                                                            if s_i32_0 != 0 {
                                                                l237 = 1i32;
                                                                break 'blk_39;
                                                            } else {
                                                            }
                                                        }
                                                        l260 = l238;
                                                        l261 = 1i64;
                                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l260, l261, host)?;
                                                        l238 = s_i64_0;
                                                        continue 'blk_40;
                                                        break 'blk_40;
                                                    }
                                                }
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l237, host)?;
                                                'blk_44: {
                                                    if s_i32_0 != 0 {
                                                        l262 = l18;
                                                        l263 = l227;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l262, l263, host)?;
                                                        l264 = l14;
                                                        l265 = l227;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l264, l265, host)?;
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
                    l196 = ops::i32_add(l196, 1i32);
                    continue 'blk_30;
                    break 'blk_30;
                }
            }
            l266 = l23;
            l267 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l268 = s_i32_0;
            ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
            ops::i32_store(vm, 0, l268, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l268, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l268, 16u32, l267)?;
            l269 = l268;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l266, l269, host)?;
            l270 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l270, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l270, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            'blk_45: {
                if s_i32_0 != 0 {
                    l271 = l23;
                    l272 = 0i32;
                    l273 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l270, 12u32)?;
                    l274 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l275 = s_i32_0;
                    ops::i32_store(vm, 0, l275, 0u32, l271)?;
                    ops::i32_store8(vm, 0, l275, 4u32, l272)?;
                    ops::i32_store8(vm, 0, l275, 5u32, l273)?;
                    ops::i32_store(vm, 0, l275, 8u32, l274)?;
                    l276 = l275;
                    return Ok(l276);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l270, 8u32)?;
            l277 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l277, 0u32)?;
            l278 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l277, 4u32)?;
            l279 = s_i32_0;
            l280 = 0i32;
            'blk_46: {
                'blk_47: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l280, l279) != 0 {
                        break 'blk_46;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l278, ops::i32_mul(l280, 4i32)), 0u32)?;
                    l281 = s_i32_0;
                    'blk_48: {
                        l282 = l23;
                        l283 = 1i32;
                        l284 = 1114722i64;
                        l285 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l286 = s_i32_0;
                        ops::i64_store(vm, 0, l286, 0u32, l284)?;
                        ops::i64_store(vm, 0, l286, 8u32, l285)?;
                        l287 = l286;
                        l288 = 0i32;
                        l289 = 1114112i64;
                        l290 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l291 = s_i32_0;
                        ops::i64_store(vm, 0, l291, 0u32, l289)?;
                        ops::i64_store(vm, 0, l291, 8u32, l290)?;
                        l292 = l291;
                        l293 = 1i32;
                        l294 = l281;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l294, host)?;
                        l295 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l282, l283, l287, l288, l292, l293, l295, host)?;
                        l296 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l296, 0u32)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l296, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                        'blk_49: {
                            if s_i32_0 != 0 {
                                l297 = l23;
                                l298 = 0i32;
                                l299 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l296, 12u32)?;
                                l300 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l301 = s_i32_0;
                                ops::i32_store(vm, 0, l301, 0u32, l297)?;
                                ops::i32_store8(vm, 0, l301, 4u32, l298)?;
                                ops::i32_store8(vm, 0, l301, 5u32, l299)?;
                                ops::i32_store(vm, 0, l301, 8u32, l300)?;
                                l302 = l301;
                                return Ok(l302);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l296, 8u32)?;
                        l303 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l303, 0u32)?;
                        l304 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l303, 4u32)?;
                        l305 = s_i32_0;
                        l306 = 0i32;
                        'blk_50: {
                            'blk_51: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l306, l305) != 0 {
                                    break 'blk_50;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l304, ops::i32_mul(l306, 4i32)), 0u32)?;
                                l307 = s_i32_0;
                                'blk_52: {
                                    s_i32_0 = ops::i32_load(vm, 0, l307, 8u32)?;
                                    l308 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l308, host)?;
                                    l309 = s_i32_0;
                                    l310 = l309;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l310, host)?;
                                    'blk_53: {
                                        if s_i32_0 != 0 {
                                            l311 = l23;
                                            l312 = l309;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l311, l312, host)?;
                                            l313 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l313, 0u32)?;
                                            l23 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l313, 4u32)?;
                                            l314 = s_i32_0;
                                            l315 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l314, l315, host)?;
                                            'blk_54: {
                                                if s_i32_0 != 0 {
                                                    l316 = l23;
                                                    l317 = 0i32;
                                                    l318 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l313, 8u32)?;
                                                    l319 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l320 = s_i32_0;
                                                    ops::i32_store(vm, 0, l320, 0u32, l316)?;
                                                    ops::i32_store8(vm, 0, l320, 4u32, l317)?;
                                                    ops::i32_store8(vm, 0, l320, 5u32, l318)?;
                                                    ops::i32_store(vm, 0, l320, 8u32, l319)?;
                                                    l321 = l320;
                                                    return Ok(l321);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l313, 4u32)?;
                                            l322 = s_i32_0;
                                            l323 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l322, l323, host)?;
                                            'blk_55: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l313, 8u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 19usize, s_i32_0, host)?;
                                                    l324 = s_i64_0;
                                                    l325 = 3i64;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 20usize, l324, l325, host)?;
                                                    'blk_56: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l313, 8u32)?;
                                                            l326 = s_i32_0;
                                                            l327 = 0i64;
                                                            l328 = 1114112i64;
                                                            l329 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l330 = s_i32_0;
                                                            ops::i64_store(vm, 0, l330, 0u32, l328)?;
                                                            ops::i64_store(vm, 0, l330, 8u32, l329)?;
                                                            l331 = l330;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l326, l327, l331, host)?;
                                                            l332 = s_i32_0;
                                                            l333 = 1114696i64;
                                                            l334 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l335 = s_i32_0;
                                                            ops::i64_store(vm, 0, l335, 0u32, l333)?;
                                                            ops::i64_store(vm, 0, l335, 8u32, l334)?;
                                                            l336 = l335;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l332, l336, host)?;
                                                            'blk_57: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l313, 8u32)?;
                                                                    l337 = s_i32_0;
                                                                    l338 = 2i64;
                                                                    l339 = 1114112i64;
                                                                    l340 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l341 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l341, 0u32, l339)?;
                                                                    ops::i64_store(vm, 0, l341, 8u32, l340)?;
                                                                    l342 = l341;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l337, l338, l342, host)?;
                                                                    l343 = s_i32_0;
                                                                    l344 = 1114723i64;
                                                                    l345 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l346 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l346, 0u32, l344)?;
                                                                    ops::i64_store(vm, 0, l346, 8u32, l345)?;
                                                                    l347 = l346;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l343, l347, host)?;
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
                                                    l348 = l23;
                                                    l349 = l309;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l348, l349, host)?;
                                                    l350 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l350, 0u32)?;
                                                    l23 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l350, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                    'blk_59: {
                                                        if s_i32_0 != 0 {
                                                            l351 = l350;
                                                            return Ok(l351);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l350, 5u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                    'blk_60: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l313, 8u32)?;
                                                            l352 = s_i32_0;
                                                            l353 = 1i64;
                                                            l354 = 1114112i64;
                                                            l355 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l356 = s_i32_0;
                                                            ops::i64_store(vm, 0, l356, 0u32, l354)?;
                                                            ops::i64_store(vm, 0, l356, 8u32, l355)?;
                                                            l357 = l356;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l352, l353, l357, host)?;
                                                            l358 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l358, host)?;
                                                            l359 = s_i32_0;
                                                            l360 = l359;
                                                            l361 = l13;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l360, l361, host)?;
                                                            'blk_61: {
                                                                if s_i32_0 != 0 {
                                                                    l362 = l23;
                                                                    l363 = 1i32;
                                                                    l364 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l365 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l365, 0u32, ops::i32_add(l365, 16i32))?;
                                                                    ops::i32_store(vm, 0, l365, 4u32, 0i32)?;
                                                                    vm.deduct_1(host)?;
                                                                    ops::i32_store(vm, 0, l365, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l365, 12u32, 1i32)?;
                                                                    l366 = l365;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l367 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l367, 0u32, l362)?;
                                                                    ops::i32_store8(vm, 0, l367, 4u32, l363)?;
                                                                    ops::i32_store8(vm, 0, l367, 5u32, l364)?;
                                                                    ops::i32_store(vm, 0, l367, 8u32, l366)?;
                                                                    l368 = l367;
                                                                    return Ok(l368);
                                                                } else {
                                                                }
                                                            }
                                                            l369 = 0i32;
                                                            l370 = 0i64;
                                                            'blk_62: {
                                                                'blk_63: loop {
                                                                    vm.deduct_1(host)?;
                                                                    l371 = l370;
                                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                                                    l372 = s_i64_0;
                                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l371, l372, host)?;
                                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                                        break 'blk_62;
                                                                    }
                                                                    l373 = l370;
                                                                    l374 = l373;
                                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                                                    l375 = s_i64_0;
                                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l374, l375, host)?;
                                                                    'blk_64: {
                                                                        if s_i32_0 != 0 {
                                                                            l376 = 1i32;
                                                                            l377 = l18;
                                                                            l378 = l373;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l377, l378, host)?;
                                                                            l379 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                            l380 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l380, 0u32, l376)?;
                                                                            ops::i32_store(vm, 0, l380, 4u32, l379)?;
                                                                            s_i32_0 = l380;
                                                                        } else {
                                                                            l381 = 0i32;
                                                                            l382 = 0i64;
                                                                            l383 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                            l384 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l384, 0u32, l382)?;
                                                                            ops::i64_store(vm, 0, l384, 8u32, l383)?;
                                                                            l385 = l384;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                            l386 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l386, 0u32, l381)?;
                                                                            ops::i32_store(vm, 0, l386, 4u32, l385)?;
                                                                            s_i32_0 = l386;
                                                                        }
                                                                    }
                                                                    l387 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l387, 0u32)?;
                                                                    'blk_65: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l387, 4u32)?;
                                                                            l388 = s_i32_0;
                                                                            s_i32_0 = l388;
                                                                        } else {
                                                                            break 'blk_62;
                                                                        }
                                                                    }
                                                                    l389 = s_i32_0;
                                                                    l390 = l389;
                                                                    l391 = l359;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l390, l391, host)?;
                                                                    'blk_66: {
                                                                        if s_i32_0 != 0 {
                                                                            l369 = 1i32;
                                                                            break 'blk_62;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l392 = l370;
                                                                    l393 = 1i64;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l392, l393, host)?;
                                                                    l370 = s_i64_0;
                                                                    continue 'blk_63;
                                                                    break 'blk_63;
                                                                }
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l369, host)?;
                                                            'blk_67: {
                                                                if s_i32_0 != 0 {
                                                                    l394 = l18;
                                                                    l395 = l359;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l394, l395, host)?;
                                                                    l396 = l14;
                                                                    l397 = l359;
                                                                    vm.deduct_1(host)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l396, l397, host)?;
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
                                l306 = ops::i32_add(l306, 1i32);
                                continue 'blk_51;
                                break 'blk_51;
                            }
                        }
                    }
                    l280 = ops::i32_add(l280, 1i32);
                    continue 'blk_47;
                    break 'blk_47;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l398 = l23;
    l399 = 1i32;
    l400 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l401 = s_i32_0;
    ops::i32_store(vm, 0, l401, 0u32, ops::i32_add(l401, 16i32))?;
    ops::i32_store(vm, 0, l401, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l401, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l401, 12u32, 1i32)?;
    l402 = l401;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l403 = s_i32_0;
    ops::i32_store(vm, 0, l403, 0u32, l398)?;
    ops::i32_store8(vm, 0, l403, 4u32, l399)?;
    ops::i32_store8(vm, 0, l403, 5u32, l400)?;
    ops::i32_store(vm, 0, l403, 8u32, l402)?;
    l404 = l403;
    return Ok(l404);
    }

    #[inline(never)]
    pub fn f_a455a0035872(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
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
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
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
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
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
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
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
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i64 = 0i64;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i64 = 0i64;
    let mut l212: i64 = 0i64;
    let mut l213: i64 = 0i64;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i64 = 0i64;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i64 = 0i64;
    let mut l222: i64 = 0i64;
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
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i64 = 0i64;
    let mut l257: i64 = 0i64;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i64 = 0i64;
    let mut l262: i64 = 0i64;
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
    let mut l298: i64 = 0i64;
    let mut l299: i64 = 0i64;
    let mut l300: i32 = 0i32;
    let mut l301: i64 = 0i64;
    let mut l302: i64 = 0i64;
    let mut l303: i64 = 0i64;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i64 = 0i64;
    let mut l308: i64 = 0i64;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i64 = 0i64;
    let mut l313: i64 = 0i64;
    let mut l314: i64 = 0i64;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i64 = 0i64;
    let mut l319: i64 = 0i64;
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
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i64 = 0i64;
    let mut l342: i64 = 0i64;
    let mut l343: i64 = 0i64;
    let mut l344: i64 = 0i64;
    let mut l345: i64 = 0i64;
    let mut l346: i64 = 0i64;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i64 = 0i64;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i64 = 0i64;
    let mut l354: i64 = 0i64;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i64 = 0i64;
    let mut l364: i64 = 0i64;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
    l4 = s_i32_0;
    l5 = l2;
    l6 = l4;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l6, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l7 = s_i32_0;
    l8 = l7;
    l9 = l4;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l8, l9, host)?;
    l10 = 0i64;
    l11 = l0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l12 = l10;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l2, host)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l14 = l10;
            l15 = l14;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l2, host)?;
            l16 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l15, l16, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l17 = 1i32;
                    l18 = l2;
                    l19 = l14;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l18, l19, host)?;
                    l20 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l17)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                } else {
                    l22 = 0i32;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l22)?;
                    ops::i32_store(vm, 0, l27, 4u32, l26)?;
                    s_i32_0 = l27;
                }
            }
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = l29;
                } else {
                    l30 = 0i64;
                    l31 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    s_i32_0 = l32;
                }
            }
            l33 = s_i32_0;
            l34 = l10;
            l35 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l34, l35, host)?;
            l10 = s_i64_0;
            l36 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l36, host)?;
            l37 = s_i32_0;
            l38 = l11;
            l39 = 1i32;
            l40 = 1114697i64;
            l41 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i64_store(vm, 0, l42, 0u32, l40)?;
            ops::i64_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            l44 = 1i32;
            l45 = l37;
            l46 = 0i32;
            l47 = 1114112i64;
            l48 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i64_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l38, l39, l43, l44, l45, l46, l50, host)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l52 = l11;
                    l53 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
                    s_i32_0 = ops::i32_load(vm, 0, l51, 12u32)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, l52)?;
                    ops::i32_store8(vm, 0, l57, 4u32, l53)?;
                    ops::i32_store(vm, 0, l57, 8u32, l55)?;
                    ops::i32_store(vm, 0, l57, 12u32, l56)?;
                    l58 = l57;
                    return Ok(l58);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
            l61 = s_i32_0;
            l62 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l62, l61) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l60, ops::i32_mul(l62, 4i32)), 0u32)?;
                    l63 = s_i32_0;
                    'blk_8: {
                        s_i32_0 = ops::i32_load(vm, 0, l63, 12u32)?;
                        l64 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l64, host)?;
                        l65 = s_i32_0;
                        l66 = 0i32;
                        l67 = 0i64;
                        'blk_9: {
                            'blk_10: loop {
                                vm.deduct_1(host)?;
                                l68 = l67;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l7, host)?;
                                l69 = s_i64_0;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l68, l69, host)?;
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                }
                                l70 = l67;
                                l71 = l70;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l7, host)?;
                                l72 = s_i64_0;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l71, l72, host)?;
                                'blk_11: {
                                    if s_i32_0 != 0 {
                                        l73 = 1i32;
                                        l74 = l7;
                                        l75 = l70;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l74, l75, host)?;
                                        l76 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                        l77 = s_i32_0;
                                        ops::i32_store8(vm, 0, l77, 0u32, l73)?;
                                        ops::i32_store(vm, 0, l77, 4u32, l76)?;
                                        s_i32_0 = l77;
                                    } else {
                                        l78 = 0i32;
                                        l79 = 0i64;
                                        l80 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                        l81 = s_i32_0;
                                        ops::i64_store(vm, 0, l81, 0u32, l79)?;
                                        ops::i64_store(vm, 0, l81, 8u32, l80)?;
                                        l82 = l81;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                        l83 = s_i32_0;
                                        ops::i32_store8(vm, 0, l83, 0u32, l78)?;
                                        ops::i32_store(vm, 0, l83, 4u32, l82)?;
                                        s_i32_0 = l83;
                                    }
                                }
                                l84 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
                                        l85 = s_i32_0;
                                        s_i32_0 = l85;
                                    } else {
                                        break 'blk_9;
                                    }
                                }
                                l86 = s_i32_0;
                                l87 = l86;
                                l88 = l65;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l87, l88, host)?;
                                'blk_13: {
                                    if s_i32_0 != 0 {
                                        l66 = 1i32;
                                        break 'blk_9;
                                    } else {
                                    }
                                }
                                l89 = l67;
                                l90 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l89, l90, host)?;
                                l67 = s_i64_0;
                                continue 'blk_10;
                                break 'blk_10;
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l66, host)?;
                        'blk_14: {
                            if s_i32_0 != 0 {
                                l91 = l7;
                                l92 = l65;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l91, l92, host)?;
                                l93 = l2;
                                l94 = l65;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l94, host)?;
                            } else {
                            }
                        }
                    }
                    l62 = ops::i32_add(l62, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l95 = l11;
            l96 = 1i32;
            l97 = 1114697i64;
            l98 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i64_store(vm, 0, l99, 0u32, l97)?;
            ops::i64_store(vm, 0, l99, 8u32, l98)?;
            l100 = l99;
            l101 = 0i32;
            l102 = 1114112i64;
            l103 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i64_store(vm, 0, l104, 0u32, l102)?;
            ops::i64_store(vm, 0, l104, 8u32, l103)?;
            l105 = l104;
            l106 = 1i32;
            l107 = l37;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l95, l96, l100, l101, l105, l106, l107, host)?;
            l108 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l108, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l108, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l109 = l11;
                    l110 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l111 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                    l112 = l111;
                    s_i32_0 = ops::i32_load(vm, 0, l108, 12u32)?;
                    l113 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store(vm, 0, l114, 0u32, l109)?;
                    ops::i32_store8(vm, 0, l114, 4u32, l110)?;
                    ops::i32_store(vm, 0, l114, 8u32, l112)?;
                    ops::i32_store(vm, 0, l114, 12u32, l113)?;
                    l115 = l114;
                    return Ok(l115);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l108, 8u32)?;
            l116 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l116, 0u32)?;
            l117 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
            l118 = s_i32_0;
            l119 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l119, l118) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l117, ops::i32_mul(l119, 4i32)), 0u32)?;
                    l120 = s_i32_0;
                    'blk_18: {
                        s_i32_0 = ops::i32_load(vm, 0, l120, 8u32)?;
                        l121 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l121, host)?;
                        l122 = s_i32_0;
                        l123 = 0i32;
                        l124 = 0i64;
                        'blk_19: {
                            'blk_20: loop {
                                vm.deduct_1(host)?;
                                l125 = l124;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l7, host)?;
                                l126 = s_i64_0;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l125, l126, host)?;
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_19;
                                }
                                l127 = l124;
                                l128 = l127;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l7, host)?;
                                l129 = s_i64_0;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l128, l129, host)?;
                                'blk_21: {
                                    if s_i32_0 != 0 {
                                        l130 = 1i32;
                                        l131 = l7;
                                        l132 = l127;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l131, l132, host)?;
                                        l133 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                        l134 = s_i32_0;
                                        ops::i32_store8(vm, 0, l134, 0u32, l130)?;
                                        ops::i32_store(vm, 0, l134, 4u32, l133)?;
                                        s_i32_0 = l134;
                                    } else {
                                        l135 = 0i32;
                                        l136 = 0i64;
                                        l137 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                        l138 = s_i32_0;
                                        ops::i64_store(vm, 0, l138, 0u32, l136)?;
                                        ops::i64_store(vm, 0, l138, 8u32, l137)?;
                                        l139 = l138;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                        l140 = s_i32_0;
                                        ops::i32_store8(vm, 0, l140, 0u32, l135)?;
                                        ops::i32_store(vm, 0, l140, 4u32, l139)?;
                                        s_i32_0 = l140;
                                    }
                                }
                                l141 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l141, 0u32)?;
                                'blk_22: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l141, 4u32)?;
                                        l142 = s_i32_0;
                                        s_i32_0 = l142;
                                    } else {
                                        break 'blk_19;
                                    }
                                }
                                l143 = s_i32_0;
                                l144 = l143;
                                l145 = l122;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l144, l145, host)?;
                                'blk_23: {
                                    if s_i32_0 != 0 {
                                        l123 = 1i32;
                                        break 'blk_19;
                                    } else {
                                    }
                                }
                                l146 = l124;
                                l147 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l146, l147, host)?;
                                l124 = s_i64_0;
                                continue 'blk_20;
                                break 'blk_20;
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l123, host)?;
                        'blk_24: {
                            if s_i32_0 != 0 {
                                l148 = l7;
                                l149 = l122;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l148, l149, host)?;
                                l150 = l2;
                                l151 = l122;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l150, l151, host)?;
                            } else {
                            }
                        }
                    }
                    l119 = ops::i32_add(l119, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            l152 = l11;
            l153 = l37;
            l154 = 1114723i64;
            l155 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l156 = s_i32_0;
            ops::i64_store(vm, 0, l156, 0u32, l154)?;
            ops::i64_store(vm, 0, l156, 8u32, l155)?;
            l157 = l156;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l152, l153, l157, host)?;
            l158 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l158, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l158, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    l159 = l11;
                    l160 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l161 = s_i32_0;
                    ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
                    ops::i32_store(vm, 0, l161, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l161, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
                    l162 = l161;
                    s_i32_0 = ops::i32_load(vm, 0, l158, 12u32)?;
                    l163 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l164 = s_i32_0;
                    ops::i32_store(vm, 0, l164, 0u32, l159)?;
                    ops::i32_store8(vm, 0, l164, 4u32, l160)?;
                    ops::i32_store(vm, 0, l164, 8u32, l162)?;
                    ops::i32_store(vm, 0, l164, 12u32, l163)?;
                    l165 = l164;
                    return Ok(l165);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l158, 8u32)?;
            l166 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l166, 0u32)?;
            l167 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l166, 4u32)?;
            l168 = s_i32_0;
            l169 = 0i32;
            'blk_26: {
                'blk_27: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l169, l168) != 0 {
                        break 'blk_26;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l167, ops::i32_mul(l169, 4i32)), 0u32)?;
                    l170 = s_i32_0;
                    'blk_28: {
                        l171 = l11;
                        s_i32_0 = ops::i32_load(vm, 0, l170, 0u32)?;
                        l172 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l171, l172, host)?;
                        l173 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l173, 0u32)?;
                        l11 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l173, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                        'blk_29: {
                            if s_i32_0 != 0 {
                                l174 = l11;
                                l175 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                l176 = s_i32_0;
                                ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                                ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                                l177 = l176;
                                s_i32_0 = ops::i32_load(vm, 0, l173, 8u32)?;
                                l178 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                l179 = s_i32_0;
                                ops::i32_store(vm, 0, l179, 0u32, l174)?;
                                ops::i32_store8(vm, 0, l179, 4u32, l175)?;
                                ops::i32_store(vm, 0, l179, 8u32, l177)?;
                                ops::i32_store(vm, 0, l179, 12u32, l178)?;
                                l180 = l179;
                                return Ok(l180);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l173, 5u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                        'blk_30: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l170, 4u32)?;
                                l181 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l181, host)?;
                                l182 = s_i32_0;
                                l183 = l182;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l183, host)?;
                                'blk_31: {
                                    if s_i32_0 != 0 {
                                        l184 = l11;
                                        l185 = l182;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l184, l185, host)?;
                                        l186 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l186, 0u32)?;
                                        l11 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l186, 4u32)?;
                                        l187 = s_i32_0;
                                        l188 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l187, l188, host)?;
                                        'blk_32: {
                                            if s_i32_0 != 0 {
                                                l189 = l11;
                                                l190 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                l191 = s_i32_0;
                                                ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                                                ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                                                l192 = l191;
                                                s_i32_0 = ops::i32_load(vm, 0, l186, 8u32)?;
                                                l193 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                l194 = s_i32_0;
                                                ops::i32_store(vm, 0, l194, 0u32, l189)?;
                                                ops::i32_store8(vm, 0, l194, 4u32, l190)?;
                                                ops::i32_store(vm, 0, l194, 8u32, l192)?;
                                                ops::i32_store(vm, 0, l194, 12u32, l193)?;
                                                l195 = l194;
                                                return Ok(l195);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l186, 4u32)?;
                                        l196 = s_i32_0;
                                        l197 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l196, l197, host)?;
                                        'blk_33: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l186, 8u32)?;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 18usize, s_i32_0, host)?;
                                                l198 = s_i64_0;
                                                l199 = 1i64;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l198, l199, host)?;
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_34: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l186, 8u32)?;
                                                l200 = s_i32_0;
                                                l201 = 0i64;
                                                l202 = 1114112i64;
                                                l203 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                l204 = s_i32_0;
                                                ops::i64_store(vm, 0, l204, 0u32, l202)?;
                                                ops::i64_store(vm, 0, l204, 8u32, l203)?;
                                                l205 = l204;
                                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l200, l201, l205, host)?;
                                                l206 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l206, host)?;
                                                l207 = s_i32_0;
                                                l208 = 0i32;
                                                l209 = 0i64;
                                                'blk_35: {
                                                    'blk_36: loop {
                                                        vm.deduct_1(host)?;
                                                        l210 = l209;
                                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l7, host)?;
                                                        l211 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l210, l211, host)?;
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            break 'blk_35;
                                                        }
                                                        l212 = l209;
                                                        l213 = l212;
                                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l7, host)?;
                                                        l214 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l213, l214, host)?;
                                                        'blk_37: {
                                                            if s_i32_0 != 0 {
                                                                l215 = 1i32;
                                                                l216 = l7;
                                                                l217 = l212;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l216, l217, host)?;
                                                                l218 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                                l219 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l219, 0u32, l215)?;
                                                                ops::i32_store(vm, 0, l219, 4u32, l218)?;
                                                                s_i32_0 = l219;
                                                            } else {
                                                                l220 = 0i32;
                                                                l221 = 0i64;
                                                                l222 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                                l223 = s_i32_0;
                                                                ops::i64_store(vm, 0, l223, 0u32, l221)?;
                                                                ops::i64_store(vm, 0, l223, 8u32, l222)?;
                                                                l224 = l223;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                                l225 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l225, 0u32, l220)?;
                                                                ops::i32_store(vm, 0, l225, 4u32, l224)?;
                                                                s_i32_0 = l225;
                                                            }
                                                        }
                                                        l226 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l226, 0u32)?;
                                                        'blk_38: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l226, 4u32)?;
                                                                l227 = s_i32_0;
                                                                s_i32_0 = l227;
                                                            } else {
                                                                break 'blk_35;
                                                            }
                                                        }
                                                        l228 = s_i32_0;
                                                        l229 = l228;
                                                        l230 = l207;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l229, l230, host)?;
                                                        'blk_39: {
                                                            if s_i32_0 != 0 {
                                                                l208 = 1i32;
                                                                break 'blk_35;
                                                            } else {
                                                            }
                                                        }
                                                        l231 = l209;
                                                        l232 = 1i64;
                                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l231, l232, host)?;
                                                        l209 = s_i64_0;
                                                        continue 'blk_36;
                                                        break 'blk_36;
                                                    }
                                                }
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l208, host)?;
                                                'blk_40: {
                                                    if s_i32_0 != 0 {
                                                        l233 = l7;
                                                        l234 = l207;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l233, l234, host)?;
                                                        l235 = l2;
                                                        l236 = l207;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l235, l236, host)?;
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
                    l169 = ops::i32_add(l169, 1i32);
                    continue 'blk_27;
                    break 'blk_27;
                }
            }
            l237 = l11;
            l238 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 20i32, host)?;
            l239 = s_i32_0;
            ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
            ops::i32_store(vm, 0, l239, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l239, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l239, 16u32, l238)?;
            l240 = l239;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l237, l240, host)?;
            l241 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l241, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l241, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_41: {
                if s_i32_0 != 0 {
                    l242 = l11;
                    l243 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l244 = s_i32_0;
                    ops::i32_store(vm, 0, l244, 0u32, ops::i32_add(l244, 16i32))?;
                    ops::i32_store(vm, 0, l244, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l244, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l244, 12u32, 1i32)?;
                    l245 = l244;
                    s_i32_0 = ops::i32_load(vm, 0, l241, 12u32)?;
                    l246 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l247 = s_i32_0;
                    ops::i32_store(vm, 0, l247, 0u32, l242)?;
                    ops::i32_store8(vm, 0, l247, 4u32, l243)?;
                    ops::i32_store(vm, 0, l247, 8u32, l245)?;
                    ops::i32_store(vm, 0, l247, 12u32, l246)?;
                    l248 = l247;
                    return Ok(l248);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l241, 8u32)?;
            l249 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l249, 0u32)?;
            l250 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l249, 4u32)?;
            l251 = s_i32_0;
            l252 = 0i32;
            'blk_42: {
                'blk_43: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l252, l251) != 0 {
                        break 'blk_42;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l250, ops::i32_mul(l252, 4i32)), 0u32)?;
                    l253 = s_i32_0;
                    'blk_44: {
                        l254 = l11;
                        l255 = 1i32;
                        l256 = 1114722i64;
                        l257 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                        l258 = s_i32_0;
                        ops::i64_store(vm, 0, l258, 0u32, l256)?;
                        ops::i64_store(vm, 0, l258, 8u32, l257)?;
                        l259 = l258;
                        l260 = 0i32;
                        l261 = 1114112i64;
                        l262 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                        l263 = s_i32_0;
                        ops::i64_store(vm, 0, l263, 0u32, l261)?;
                        ops::i64_store(vm, 0, l263, 8u32, l262)?;
                        l264 = l263;
                        l265 = 1i32;
                        l266 = l253;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l266, host)?;
                        l267 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l254, l255, l259, l260, l264, l265, l267, host)?;
                        l268 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l268, 0u32)?;
                        l11 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l268, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                        'blk_45: {
                            if s_i32_0 != 0 {
                                l269 = l11;
                                l270 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                l271 = s_i32_0;
                                ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
                                ops::i32_store(vm, 0, l271, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l271, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
                                l272 = l271;
                                s_i32_0 = ops::i32_load(vm, 0, l268, 12u32)?;
                                l273 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                l274 = s_i32_0;
                                ops::i32_store(vm, 0, l274, 0u32, l269)?;
                                ops::i32_store8(vm, 0, l274, 4u32, l270)?;
                                ops::i32_store(vm, 0, l274, 8u32, l272)?;
                                ops::i32_store(vm, 0, l274, 12u32, l273)?;
                                l275 = l274;
                                return Ok(l275);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l268, 8u32)?;
                        l276 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l276, 0u32)?;
                        l277 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l276, 4u32)?;
                        l278 = s_i32_0;
                        l279 = 0i32;
                        'blk_46: {
                            'blk_47: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l279, l278) != 0 {
                                    break 'blk_46;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l277, ops::i32_mul(l279, 4i32)), 0u32)?;
                                l280 = s_i32_0;
                                'blk_48: {
                                    s_i32_0 = ops::i32_load(vm, 0, l280, 8u32)?;
                                    l281 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l281, host)?;
                                    l282 = s_i32_0;
                                    l283 = l282;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l283, host)?;
                                    'blk_49: {
                                        if s_i32_0 != 0 {
                                            l284 = l11;
                                            l285 = l282;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l284, l285, host)?;
                                            l286 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l286, 0u32)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l286, 4u32)?;
                                            l287 = s_i32_0;
                                            l288 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l287, l288, host)?;
                                            'blk_50: {
                                                if s_i32_0 != 0 {
                                                    l289 = l11;
                                                    l290 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                    l291 = s_i32_0;
                                                    ops::i32_store(vm, 0, l291, 0u32, ops::i32_add(l291, 16i32))?;
                                                    ops::i32_store(vm, 0, l291, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l291, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l291, 12u32, 1i32)?;
                                                    l292 = l291;
                                                    s_i32_0 = ops::i32_load(vm, 0, l286, 8u32)?;
                                                    l293 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                    l294 = s_i32_0;
                                                    ops::i32_store(vm, 0, l294, 0u32, l289)?;
                                                    ops::i32_store8(vm, 0, l294, 4u32, l290)?;
                                                    ops::i32_store(vm, 0, l294, 8u32, l292)?;
                                                    ops::i32_store(vm, 0, l294, 12u32, l293)?;
                                                    l295 = l294;
                                                    return Ok(l295);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l286, 4u32)?;
                                            l296 = s_i32_0;
                                            l297 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l296, l297, host)?;
                                            'blk_51: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l286, 8u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 18usize, s_i32_0, host)?;
                                                    l298 = s_i64_0;
                                                    l299 = 3i64;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l298, l299, host)?;
                                                    'blk_52: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l286, 8u32)?;
                                                            l300 = s_i32_0;
                                                            l301 = 0i64;
                                                            l302 = 1114112i64;
                                                            l303 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l304 = s_i32_0;
                                                            ops::i64_store(vm, 0, l304, 0u32, l302)?;
                                                            ops::i64_store(vm, 0, l304, 8u32, l303)?;
                                                            l305 = l304;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l300, l301, l305, host)?;
                                                            l306 = s_i32_0;
                                                            l307 = 1114696i64;
                                                            l308 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l309 = s_i32_0;
                                                            ops::i64_store(vm, 0, l309, 0u32, l307)?;
                                                            ops::i64_store(vm, 0, l309, 8u32, l308)?;
                                                            l310 = l309;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l306, l310, host)?;
                                                            'blk_53: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l286, 8u32)?;
                                                                    l311 = s_i32_0;
                                                                    l312 = 2i64;
                                                                    l313 = 1114112i64;
                                                                    l314 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                                    l315 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l315, 0u32, l313)?;
                                                                    ops::i64_store(vm, 0, l315, 8u32, l314)?;
                                                                    l316 = l315;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l311, l312, l316, host)?;
                                                                    l317 = s_i32_0;
                                                                    l318 = 1114723i64;
                                                                    l319 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                                    l320 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l320, 0u32, l318)?;
                                                                    ops::i64_store(vm, 0, l320, 8u32, l319)?;
                                                                    l321 = l320;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l317, l321, host)?;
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
                                                    l322 = l11;
                                                    l323 = l282;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l322, l323, host)?;
                                                    l324 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l324, 0u32)?;
                                                    l11 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l324, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                    'blk_55: {
                                                        if s_i32_0 != 0 {
                                                            l325 = l11;
                                                            l326 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l327 = s_i32_0;
                                                            ops::i32_store(vm, 0, l327, 0u32, ops::i32_add(l327, 16i32))?;
                                                            ops::i32_store(vm, 0, l327, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l327, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l327, 12u32, 1i32)?;
                                                            l328 = l327;
                                                            s_i32_0 = ops::i32_load(vm, 0, l324, 8u32)?;
                                                            l329 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l330 = s_i32_0;
                                                            ops::i32_store(vm, 0, l330, 0u32, l325)?;
                                                            ops::i32_store8(vm, 0, l330, 4u32, l326)?;
                                                            ops::i32_store(vm, 0, l330, 8u32, l328)?;
                                                            ops::i32_store(vm, 0, l330, 12u32, l329)?;
                                                            l331 = l330;
                                                            return Ok(l331);
                                                        } else {
                                                        }
                                                    }
                                                    vm.deduct_1(host)?;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l324, 5u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                    'blk_56: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l286, 8u32)?;
                                                            l332 = s_i32_0;
                                                            l333 = 1i64;
                                                            l334 = 1114112i64;
                                                            l335 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l336 = s_i32_0;
                                                            ops::i64_store(vm, 0, l336, 0u32, l334)?;
                                                            ops::i64_store(vm, 0, l336, 8u32, l335)?;
                                                            l337 = l336;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l332, l333, l337, host)?;
                                                            l338 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l338, host)?;
                                                            l339 = s_i32_0;
                                                            l340 = 0i32;
                                                            l341 = 0i64;
                                                            'blk_57: {
                                                                'blk_58: loop {
                                                                    vm.deduct_1(host)?;
                                                                    l342 = l341;
                                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l7, host)?;
                                                                    l343 = s_i64_0;
                                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l342, l343, host)?;
                                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                                        break 'blk_57;
                                                                    }
                                                                    l344 = l341;
                                                                    l345 = l344;
                                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l7, host)?;
                                                                    l346 = s_i64_0;
                                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l345, l346, host)?;
                                                                    'blk_59: {
                                                                        if s_i32_0 != 0 {
                                                                            l347 = 1i32;
                                                                            l348 = l7;
                                                                            l349 = l344;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l348, l349, host)?;
                                                                            l350 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                                            l351 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l351, 0u32, l347)?;
                                                                            ops::i32_store(vm, 0, l351, 4u32, l350)?;
                                                                            s_i32_0 = l351;
                                                                        } else {
                                                                            l352 = 0i32;
                                                                            l353 = 0i64;
                                                                            l354 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                                            l355 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l355, 0u32, l353)?;
                                                                            ops::i64_store(vm, 0, l355, 8u32, l354)?;
                                                                            l356 = l355;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                                            l357 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l357, 0u32, l352)?;
                                                                            ops::i32_store(vm, 0, l357, 4u32, l356)?;
                                                                            s_i32_0 = l357;
                                                                        }
                                                                    }
                                                                    l358 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l358, 0u32)?;
                                                                    'blk_60: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l358, 4u32)?;
                                                                            l359 = s_i32_0;
                                                                            s_i32_0 = l359;
                                                                        } else {
                                                                            break 'blk_57;
                                                                        }
                                                                    }
                                                                    l360 = s_i32_0;
                                                                    l361 = l360;
                                                                    l362 = l339;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l361, l362, host)?;
                                                                    'blk_61: {
                                                                        if s_i32_0 != 0 {
                                                                            l340 = 1i32;
                                                                            break 'blk_57;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l363 = l341;
                                                                    l364 = 1i64;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l363, l364, host)?;
                                                                    l341 = s_i64_0;
                                                                    continue 'blk_58;
                                                                    break 'blk_58;
                                                                }
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l340, host)?;
                                                            'blk_62: {
                                                                if s_i32_0 != 0 {
                                                                    l365 = l7;
                                                                    l366 = l339;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l365, l366, host)?;
                                                                    l367 = l2;
                                                                    l368 = l339;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l367, l368, host)?;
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
                                l279 = ops::i32_add(l279, 1i32);
                                continue 'blk_47;
                                break 'blk_47;
                            }
                        }
                    }
                    l252 = ops::i32_add(l252, 1i32);
                    continue 'blk_43;
                    break 'blk_43;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l369 = l11;
    l370 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l7, host)?;
    l371 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l372 = s_i32_0;
    ops::i32_store(vm, 0, l372, 0u32, ops::i32_add(l372, 16i32))?;
    ops::i32_store(vm, 0, l372, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l372, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l372, 12u32, 1i32)?;
    l373 = l372;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l374 = s_i32_0;
    ops::i32_store(vm, 0, l374, 0u32, l369)?;
    ops::i32_store8(vm, 0, l374, 4u32, l370)?;
    ops::i32_store(vm, 0, l374, 8u32, l371)?;
    ops::i32_store(vm, 0, l374, 12u32, l373)?;
    l375 = l374;
    return Ok(l375);
    }

    #[inline(never)]
    pub fn f_c48e425cb77c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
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
                                                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                                                    l56 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l56, host)?;
                                                    l57 = s_i32_0;
                                                    l58 = l57;
                                                    l59 = 0i64;
                                                    l60 = 1114112i64;
                                                    l61 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l62 = s_i32_0;
                                                    ops::i64_store(vm, 0, l62, 0u32, l60)?;
                                                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                                                    l63 = l62;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l58, l59, l63, host)?;
                                                    l64 = s_i32_0;
                                                    l65 = l64;
                                                    l66 = 1116333i64;
                                                    l67 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l68 = s_i32_0;
                                                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                                                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                                                    l69 = l68;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l65, l69, host)?;
                                                    'blk_13: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l70 = l64;
                                                            l71 = 1116335i64;
                                                            l72 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l73 = s_i32_0;
                                                            ops::i64_store(vm, 0, l73, 0u32, l71)?;
                                                            ops::i64_store(vm, 0, l73, 8u32, l72)?;
                                                            l74 = l73;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l70, l74, host)?;
                                                            'blk_14: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l75 = l64;
                                                                    l76 = 1116336i64;
                                                                    l77 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l78 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                                                                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                                                                    l79 = l78;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l75, l79, host)?;
                                                                    'blk_15: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l80 = l64;
                                                                            l81 = 1116342i64;
                                                                            l82 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l83 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l83, 0u32, l81)?;
                                                                            ops::i64_store(vm, 0, l83, 8u32, l82)?;
                                                                            l84 = l83;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l80, l84, host)?;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    l85 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = l85;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_7;
                                                        } else {
                                                        }
                                                    }
                                                    l86 = l3;
                                                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                                                    l87 = s_i32_0;
                                                    l88 = l46;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                                    l89 = s_i32_0;
                                                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                                    ops::i32_store(vm, 0, l89, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l89, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l89, 16u32, l88)?;
                                                    l90 = l89;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l86, l87, l90, host)?;
                                                    l91 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                                                    l3 = s_i32_0;
                                                    vm.deduct_1(host)?;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 4u32)?;
                                                    l92 = s_i32_0;
                                                    l93 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l92, l93, host)?;
                                                    'blk_18: {
                                                        if s_i32_0 != 0 {
                                                            l94 = l91;
                                                            return Ok(l94);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 4u32)?;
                                                    l95 = s_i32_0;
                                                    l96 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l95, l96, host)?;
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l91, 8u32)?;
                                                            l97 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l97, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_20: {
                                                        if s_i32_0 != 0 {
                                                            l98 = l3;
                                                            l99 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l91, 8u32)?;
                                                            l100 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l101 = s_i32_0;
                                                            ops::i32_store(vm, 0, l101, 0u32, l98)?;
                                                            ops::i32_store8(vm, 0, l101, 4u32, l99)?;
                                                            ops::i32_store(vm, 0, l101, 8u32, l100)?;
                                                            l102 = l101;
                                                            return Ok(l102);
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
    l103 = l3;
    l104 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l105 = s_i32_0;
    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
    l106 = l105;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l107 = s_i32_0;
    ops::i32_store(vm, 0, l107, 0u32, l103)?;
    ops::i32_store8(vm, 0, l107, 4u32, l104)?;
    ops::i32_store(vm, 0, l107, 8u32, l106)?;
    l108 = l107;
    return Ok(l108);
    }

    #[inline(never)]
    pub fn f_587ed64da2bf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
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
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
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
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    l13 = l2;
    l14 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l14, host)?;
    l15 = s_i32_0;
    l16 = l0;
    l17 = 1114723i64;
    l18 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    l21 = 1114683i64;
    l22 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    l24 = l23;
    l25 = 1114726i64;
    l26 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l27 = s_i32_0;
    ops::i64_store(vm, 0, l27, 0u32, l25)?;
    ops::i64_store(vm, 0, l27, 8u32, l26)?;
    l28 = l27;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l29, 16u32, l20)?;
    ops::i32_store(vm, 0, l29, 20u32, l24)?;
    ops::i32_store(vm, 0, l29, 24u32, l28)?;
    l30 = l29;
    l31 = l30;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l33 = s_i32_0;
    l34 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l34, l33) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
            l35 = s_i32_0;
            'blk_4: {
                l36 = l16;
                l37 = l1;
                l38 = l35;
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l36, l37, l38, host)?;
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                l16 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l40 = l16;
                        l41 = 2i32;
                        s_i32_0 = ops::i32_load(vm, 0, l39, 12u32)?;
                        l42 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                        l43 = s_i32_0;
                        ops::i32_store(vm, 0, l43, 0u32, l40)?;
                        ops::i32_store8(vm, 0, l43, 4u32, l41)?;
                        ops::i32_store(vm, 0, l43, 8u32, l42)?;
                        l44 = l43;
                        return Ok(l44);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                l46 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                l47 = s_i32_0;
                l48 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l48, l47) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l46, ops::i32_mul(l48, 4i32)), 0u32)?;
                        l49 = s_i32_0;
                        'blk_8: {
                            l50 = l16;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                            l51 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l50, l51, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                            l16 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l53 = l16;
                                    l54 = 2i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                                    l55 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, l53)?;
                                    ops::i32_store8(vm, 0, l56, 4u32, l54)?;
                                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                                    l57 = l56;
                                    return Ok(l57);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 5u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                    l58 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l58, host)?;
                                    l59 = s_i32_0;
                                    l60 = l59;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l60, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l61 = l16;
                                            l62 = l59;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l61, l62, host)?;
                                            l63 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
                                            l16 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
                                            l64 = s_i32_0;
                                            l65 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l64, l65, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    l66 = l63;
                                                    return Ok(l66);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
                                            l67 = s_i32_0;
                                            l68 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l67, l68, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                                                    l69 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l69, host)?;
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            l70 = l16;
                                                            l71 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                                                            l72 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                            l73 = s_i32_0;
                                                            ops::i32_store(vm, 0, l73, 0u32, l70)?;
                                                            ops::i32_store8(vm, 0, l73, 4u32, l71)?;
                                                            ops::i32_store(vm, 0, l73, 8u32, l72)?;
                                                            l74 = l73;
                                                            return Ok(l74);
                                                        } else {
                                                        }
                                                    }
                                                    l75 = l16;
                                                    s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                                                    l76 = s_i32_0;
                                                    l77 = l59;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                                    l78 = s_i32_0;
                                                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                                    ops::i32_store(vm, 0, l78, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l78, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l78, 16u32, l77)?;
                                                    l79 = l78;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l75, l76, l79, host)?;
                                                    l80 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l80, 0u32)?;
                                                    l16 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l80, 4u32)?;
                                                    l81 = s_i32_0;
                                                    l82 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l81, l82, host)?;
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            l83 = l80;
                                                            return Ok(l83);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l80, 4u32)?;
                                                    l84 = s_i32_0;
                                                    l85 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l84, l85, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l80, 8u32)?;
                                                            l86 = s_i32_0;
                                                            l87 = l86;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l87, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                            'blk_17: {
                                                                if s_i32_0 != 0 {
                                                                    l88 = l86;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l88, host)?;
                                                                    'blk_18: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l89 = l86;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l89, host)?;
                                                                            'blk_19: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 16usize, l86, host)?;
                                                                                    l90 = s_i64_0;
                                                                                    l91 = 1i64;
                                                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l90, l91, host)?;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_20: {
                                                                if s_i32_0 != 0 {
                                                                    l92 = l86;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l92, host)?;
                                                                    'blk_21: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l93 = l86;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l93, host)?;
                                                                        }
                                                                    }
                                                                    'blk_22: {
                                                                        if s_i32_0 != 0 {
                                                                            l94 = l16;
                                                                            l95 = 1i32;
                                                                            l96 = l86;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                            l97 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l97, 0u32, l94)?;
                                                                            ops::i32_store8(vm, 0, l97, 4u32, l95)?;
                                                                            ops::i32_store(vm, 0, l97, 8u32, l96)?;
                                                                            l98 = l97;
                                                                            return Ok(l98);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 16usize, l86, host)?;
                                                                    l99 = s_i64_0;
                                                                    l100 = 1i64;
                                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l99, l100, host)?;
                                                                    'blk_23: {
                                                                        if s_i32_0 != 0 {
                                                                            vm.deduct_1(host)?;
                                                                            l101 = l86;
                                                                            l102 = 0i64;
                                                                            l103 = 1114112i64;
                                                                            l104 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l105 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l105, 0u32, l103)?;
                                                                            ops::i64_store(vm, 0, l105, 8u32, l104)?;
                                                                            l106 = l105;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l101, l102, l106, host)?;
                                                                            l107 = s_i32_0;
                                                                            l108 = 1114372i64;
                                                                            l109 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l110 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l110, 0u32, l108)?;
                                                                            ops::i64_store(vm, 0, l110, 8u32, l109)?;
                                                                            l111 = l110;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l107, l111, host)?;
                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                        } else {
                                                                            vm.deduct_1(host)?;
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_24: {
                                                                        if s_i32_0 != 0 {
                                                                            l112 = l86;
                                                                            l113 = 0i64;
                                                                            l114 = 1114112i64;
                                                                            l115 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l116 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l116, 0u32, l114)?;
                                                                            ops::i64_store(vm, 0, l116, 8u32, l115)?;
                                                                            l117 = l116;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l112, l113, l117, host)?;
                                                                            l118 = s_i32_0;
                                                                            l119 = l16;
                                                                            l120 = l118;
                                                                            l121 = l15;
                                                                            vm.enter_call()?;
                                                                            let __call_res = Self::f_587ed64da2bf(vm, dispatch, g_map, c_map, l119, l120, l121, host);
                                                                            vm.exit_call();
                                                                            s_i32_0 = __call_res?;
                                                                            l122 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
                                                                            l16 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l122, 4u32)?;
                                                                            l123 = s_i32_0;
                                                                            l124 = 2i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l123, l124, host)?;
                                                                            'blk_25: {
                                                                                if s_i32_0 != 0 {
                                                                                    l125 = l122;
                                                                                    return Ok(l125);
                                                                                } else {
                                                                                }
                                                                            }
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l122, 4u32)?;
                                                                            l126 = s_i32_0;
                                                                            l127 = 1i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l126, l127, host)?;
                                                                            'blk_26: {
                                                                                if s_i32_0 != 0 {
                                                                                    l128 = l16;
                                                                                    l129 = 1i32;
                                                                                    l130 = l86;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                                    l131 = s_i32_0;
                                                                                    ops::i32_store(vm, 0, l131, 0u32, l128)?;
                                                                                    ops::i32_store8(vm, 0, l131, 4u32, l129)?;
                                                                                    ops::i32_store(vm, 0, l131, 8u32, l130)?;
                                                                                    l132 = l131;
                                                                                    return Ok(l132);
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
                                            l133 = l16;
                                            s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                            l134 = s_i32_0;
                                            l135 = l15;
                                            vm.enter_call()?;
                                            let __call_res = Self::f_587ed64da2bf(vm, dispatch, g_map, c_map, l133, l134, l135, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l136 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l136, 0u32)?;
                                            l16 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l136, 4u32)?;
                                            l137 = s_i32_0;
                                            l138 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l137, l138, host)?;
                                            'blk_27: {
                                                if s_i32_0 != 0 {
                                                    l139 = l136;
                                                    return Ok(l139);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l136, 4u32)?;
                                            l140 = s_i32_0;
                                            l141 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l140, l141, host)?;
                                            'blk_28: {
                                                if s_i32_0 != 0 {
                                                    l142 = l136;
                                                    return Ok(l142);
                                                } else {
                                                }
                                            }
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l48 = ops::i32_add(l48, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l34 = ops::i32_add(l34, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l143 = l16;
    l144 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l145 = s_i32_0;
    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
    ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
    l146 = l145;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l147 = s_i32_0;
    ops::i32_store(vm, 0, l147, 0u32, l143)?;
    ops::i32_store8(vm, 0, l147, 4u32, l144)?;
    ops::i32_store(vm, 0, l147, 8u32, l146)?;
    l148 = l147;
    return Ok(l148);
    }

    #[inline(never)]
    pub fn f_202f13ac26e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l171 = s_i32_0;
                ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                l172 = l171;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                l173 = s_i32_0;
                ops::i32_store(vm, 0, l173, 0u32, l164)?;
                ops::i32_store(vm, 0, l173, 4u32, l165)?;
                ops::i32_store(vm, 0, l173, 8u32, l166)?;
                ops::i32_store(vm, 0, l173, 12u32, l167)?;
                ops::i32_store8(vm, 0, l173, 16u32, l168)?;
                ops::i32_store8(vm, 0, l173, 17u32, l169)?;
                vm.deduct_1(host)?;
                ops::i32_store8(vm, 0, l173, 18u32, l170)?;
                ops::i32_store(vm, 0, l173, 20u32, l172)?;
                l174 = l173;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l163, l174, host)?;
            }
            l31 = ops::i32_add(l31, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l175 = l18;
    l176 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l26, host)?;
    l177 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l178 = s_i32_0;
    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
    ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
    l179 = l178;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l180 = s_i32_0;
    ops::i32_store(vm, 0, l180, 0u32, l175)?;
    ops::i32_store8(vm, 0, l180, 4u32, l176)?;
    ops::i32_store(vm, 0, l180, 8u32, l177)?;
    ops::i32_store(vm, 0, l180, 12u32, l179)?;
    l181 = l180;
    return Ok(l181);
    }

    #[inline(never)]
    pub fn f_6dd01a028cc5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l246: i64 = 0i64;
    let mut l247: i64 = 0i64;
    let mut l248: i64 = 0i64;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i64 = 0i64;
    let mut l252: i64 = 0i64;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i64 = 0i64;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i64 = 0i64;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i64 = 0i64;
    let mut l262: i64 = 0i64;
    let mut l263: i64 = 0i64;
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
    let mut l266: i32 = 0i32;
    let mut l267: i64 = 0i64;
    let mut l268: i64 = 0i64;
    let mut l269: i64 = 0i64;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i64 = 0i64;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i64 = 0i64;
    let mut l277: i64 = 0i64;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i64 = 0i64;
    let mut l281: i64 = 0i64;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i64 = 0i64;
    let mut l285: i64 = 0i64;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i64 = 0i64;
    let mut l289: i64 = 0i64;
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
    let mut l326: i32 = 0i32;
    let mut l327: i64 = 0i64;
    let mut l328: i64 = 0i64;
    let mut l329: i64 = 0i64;
    let mut l330: i64 = 0i64;
    let mut l331: i64 = 0i64;
    let mut l332: i64 = 0i64;
    let mut l333: i32 = 0i32;
    let mut l334: i32 = 0i32;
    let mut l335: i64 = 0i64;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i64 = 0i64;
    let mut l340: i64 = 0i64;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i64 = 0i64;
    let mut l350: i64 = 0i64;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i64 = 0i64;
    let mut l357: i32 = 0i32;
    let mut l358: i64 = 0i64;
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
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                        l159 = s_i32_0;
                                        vm.memory_copy(0, 0, l159, l157, 24i32, host)?;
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
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l237 = s_i32_0;
                                                        ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
                                                        ops::i32_store(vm, 0, l237, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l237, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
                                                        l238 = l237;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                        l239 = s_i32_0;
                                                        ops::i32_store(vm, 0, l239, 0u32, l221)?;
                                                        ops::i32_store(vm, 0, l239, 4u32, l225)?;
                                                        ops::i32_store(vm, 0, l239, 8u32, l229)?;
                                                        ops::i32_store(vm, 0, l239, 12u32, l233)?;
                                                        ops::i32_store8(vm, 0, l239, 16u32, l234)?;
                                                        ops::i32_store8(vm, 0, l239, 17u32, l235)?;
                                                        ops::i32_store8(vm, 0, l239, 18u32, l236)?;
                                                        ops::i32_store(vm, 0, l239, 20u32, l238)?;
                                                        l240 = l239;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l241 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l241, 0u32, l217)?;
                                                        ops::i32_store(vm, 0, l241, 4u32, l240)?;
                                                        s_i32_0 = l241;
                                                    }
                                                }
                                                l242 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l242, 0u32)?;
                                                'blk_45: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l242, 4u32)?;
                                                        l243 = s_i32_0;
                                                        l244 = l189;
                                                        l245 = l243;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l244, l245, host)?;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l246 = l192;
                                                l247 = l246;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l28, host)?;
                                                l248 = s_i64_0;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l247, l248, host)?;
                                                'blk_46: {
                                                    if s_i32_0 != 0 {
                                                        l249 = 1i32;
                                                        l250 = l28;
                                                        l251 = l246;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 25usize, l250, l251, host)?;
                                                        l252 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l253 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l253, 0u32, l249)?;
                                                        ops::i64_store(vm, 0, l253, 8u32, l252)?;
                                                        s_i32_0 = l253;
                                                    } else {
                                                        l254 = 0i32;
                                                        l255 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l256 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l256, 0u32, l254)?;
                                                        ops::i64_store(vm, 0, l256, 8u32, l255)?;
                                                        s_i32_0 = l256;
                                                    }
                                                }
                                                l257 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l257, 0u32)?;
                                                'blk_47: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l257, 8u32)?;
                                                        l258 = s_i64_0;
                                                        s_i64_0 = l258;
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
                                        l259 = s_i32_0;
                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l259, host)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
                                        l260 = s_i32_0;
                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l259, host)?;
                                        l261 = s_i64_0;
                                        'blk_48: {
                                            'blk_49: loop {
                                                vm.deduct_1(host)?;
                                                l262 = l261;
                                                l263 = 0i64;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l262, l263, host)?;
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    break 'blk_48;
                                                }
                                                l264 = l261;
                                                l265 = 1i64;
                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 26usize, l264, l265, host)?;
                                                l261 = s_i64_0;
                                                l266 = l259;
                                                l267 = l261;
                                                l268 = l267;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l266, host)?;
                                                l269 = s_i64_0;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l268, l269, host)?;
                                                'blk_50: {
                                                    if s_i32_0 != 0 {
                                                        l270 = 1i32;
                                                        l271 = l266;
                                                        l272 = l267;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, l271, l272, host)?;
                                                        l273 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l274 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l274, 0u32, l270)?;
                                                        ops::i32_store(vm, 0, l274, 4u32, l273)?;
                                                        s_i32_0 = l274;
                                                    } else {
                                                        l275 = 0i32;
                                                        l276 = 0i64;
                                                        l277 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l278 = s_i32_0;
                                                        ops::i64_store(vm, 0, l278, 0u32, l276)?;
                                                        ops::i64_store(vm, 0, l278, 8u32, l277)?;
                                                        l279 = l278;
                                                        l280 = 0i64;
                                                        l281 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l282 = s_i32_0;
                                                        ops::i64_store(vm, 0, l282, 0u32, l280)?;
                                                        ops::i64_store(vm, 0, l282, 8u32, l281)?;
                                                        l283 = l282;
                                                        l284 = 0i64;
                                                        l285 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l286 = s_i32_0;
                                                        ops::i64_store(vm, 0, l286, 0u32, l284)?;
                                                        ops::i64_store(vm, 0, l286, 8u32, l285)?;
                                                        l287 = l286;
                                                        l288 = 0i64;
                                                        l289 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l290 = s_i32_0;
                                                        ops::i64_store(vm, 0, l290, 0u32, l288)?;
                                                        ops::i64_store(vm, 0, l290, 8u32, l289)?;
                                                        l291 = l290;
                                                        l292 = 0i32;
                                                        l293 = 0i32;
                                                        l294 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l295 = s_i32_0;
                                                        ops::i32_store(vm, 0, l295, 0u32, ops::i32_add(l295, 16i32))?;
                                                        ops::i32_store(vm, 0, l295, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l295, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l295, 12u32, 1i32)?;
                                                        l296 = l295;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                        l297 = s_i32_0;
                                                        ops::i32_store(vm, 0, l297, 0u32, l279)?;
                                                        ops::i32_store(vm, 0, l297, 4u32, l283)?;
                                                        ops::i32_store(vm, 0, l297, 8u32, l287)?;
                                                        ops::i32_store(vm, 0, l297, 12u32, l291)?;
                                                        ops::i32_store8(vm, 0, l297, 16u32, l292)?;
                                                        ops::i32_store8(vm, 0, l297, 17u32, l293)?;
                                                        ops::i32_store8(vm, 0, l297, 18u32, l294)?;
                                                        ops::i32_store(vm, 0, l297, 20u32, l296)?;
                                                        l298 = l297;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l299 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l299, 0u32, l275)?;
                                                        ops::i32_store(vm, 0, l299, 4u32, l298)?;
                                                        s_i32_0 = l299;
                                                    }
                                                }
                                                l300 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l300, 0u32)?;
                                                'blk_51: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l300, 4u32)?;
                                                        l301 = s_i32_0;
                                                        l302 = l260;
                                                        l303 = l301;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l302, l303, host)?;
                                                    } else {
                                                    }
                                                }
                                                continue 'blk_49;
                                                break 'blk_49;
                                            }
                                        }
                                        l304 = l14;
                                        l305 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l260, host)?;
                                        l306 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l307 = s_i32_0;
                                        ops::i32_store(vm, 0, l307, 0u32, ops::i32_add(l307, 16i32))?;
                                        ops::i32_store(vm, 0, l307, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l307, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l307, 12u32, 1i32)?;
                                        l308 = l307;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l309 = s_i32_0;
                                        ops::i32_store(vm, 0, l309, 0u32, l304)?;
                                        ops::i32_store8(vm, 0, l309, 4u32, l305)?;
                                        ops::i32_store(vm, 0, l309, 8u32, l306)?;
                                        ops::i32_store(vm, 0, l309, 12u32, l308)?;
                                        l310 = l309;
                                        return Ok(l310);
                                    } else {
                                    }
                                }
                                l311 = l14;
                                s_i32_0 = ops::i32_load(vm, 0, l181, 12u32)?;
                                l312 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l311, l312, host)?;
                                l313 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l313, 0u32)?;
                                l14 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l313, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                'blk_52: {
                                    if s_i32_0 != 0 {
                                        l314 = l14;
                                        l315 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l316 = s_i32_0;
                                        ops::i32_store(vm, 0, l316, 0u32, ops::i32_add(l316, 16i32))?;
                                        ops::i32_store(vm, 0, l316, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l316, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l316, 12u32, 1i32)?;
                                        l317 = l316;
                                        s_i32_0 = ops::i32_load(vm, 0, l313, 12u32)?;
                                        l318 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l319 = s_i32_0;
                                        ops::i32_store(vm, 0, l319, 0u32, l314)?;
                                        ops::i32_store8(vm, 0, l319, 4u32, l315)?;
                                        ops::i32_store(vm, 0, l319, 8u32, l317)?;
                                        ops::i32_store(vm, 0, l319, 12u32, l318)?;
                                        l320 = l319;
                                        return Ok(l320);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l313, 8u32)?;
                                l321 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l321, 0u32)?;
                                l322 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l321, 4u32)?;
                                l323 = s_i32_0;
                                l324 = 0i32;
                                'blk_53: {
                                    'blk_54: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l324, l323) != 0 {
                                            break 'blk_53;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l322, ops::i32_mul(l324, 4i32)), 0u32)?;
                                        l325 = s_i32_0;
                                        'blk_55: {
                                            l326 = 0i32;
                                            l327 = 0i64;
                                            'blk_56: {
                                                'blk_57: loop {
                                                    vm.deduct_1(host)?;
                                                    l328 = l327;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l30, host)?;
                                                    l329 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l328, l329, host)?;
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        break 'blk_56;
                                                    }
                                                    l330 = l327;
                                                    l331 = l330;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l30, host)?;
                                                    l332 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l331, l332, host)?;
                                                    'blk_58: {
                                                        if s_i32_0 != 0 {
                                                            l333 = 1i32;
                                                            l334 = l30;
                                                            l335 = l330;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l334, l335, host)?;
                                                            l336 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l337 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l337, 0u32, l333)?;
                                                            ops::i32_store(vm, 0, l337, 4u32, l336)?;
                                                            s_i32_0 = l337;
                                                        } else {
                                                            l338 = 0i32;
                                                            l339 = 0i64;
                                                            l340 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l341 = s_i32_0;
                                                            ops::i64_store(vm, 0, l341, 0u32, l339)?;
                                                            ops::i64_store(vm, 0, l341, 8u32, l340)?;
                                                            l342 = l341;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l343 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l343, 0u32, l338)?;
                                                            ops::i32_store(vm, 0, l343, 4u32, l342)?;
                                                            s_i32_0 = l343;
                                                        }
                                                    }
                                                    l344 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                                                    'blk_59: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l344, 4u32)?;
                                                            l345 = s_i32_0;
                                                            s_i32_0 = l345;
                                                        } else {
                                                            break 'blk_56;
                                                        }
                                                    }
                                                    l346 = s_i32_0;
                                                    l347 = l346;
                                                    l348 = l325;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l347, l348, host)?;
                                                    'blk_60: {
                                                        if s_i32_0 != 0 {
                                                            l326 = 1i32;
                                                            break 'blk_56;
                                                        } else {
                                                        }
                                                    }
                                                    l349 = l327;
                                                    l350 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l349, l350, host)?;
                                                    l327 = s_i64_0;
                                                    continue 'blk_57;
                                                    break 'blk_57;
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l326, host)?;
                                            'blk_61: {
                                                if s_i32_0 != 0 {
                                                    l351 = l30;
                                                    l352 = l325;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l351, l352, host)?;
                                                    l353 = l27;
                                                    l354 = l325;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l353, l354, host)?;
                                                    l355 = l28;
                                                    l356 = l69;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l355, l356, host)?;
                                                    l357 = l29;
                                                    l358 = l182;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l357, l358, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l324 = ops::i32_add(l324, 1i32);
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
            l359 = l69;
            l360 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l359, l360, host)?;
            l69 = s_i64_0;
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l361 = l14;
    l362 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l363 = s_i32_0;
    ops::i32_store(vm, 0, l363, 0u32, ops::i32_add(l363, 16i32))?;
    ops::i32_store(vm, 0, l363, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l363, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l363, 12u32, 1i32)?;
    l364 = l363;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l365 = s_i32_0;
    ops::i32_store(vm, 0, l365, 0u32, ops::i32_add(l365, 16i32))?;
    ops::i32_store(vm, 0, l365, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l365, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l365, 12u32, 1i32)?;
    l366 = l365;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l367 = s_i32_0;
    ops::i32_store(vm, 0, l367, 0u32, l361)?;
    ops::i32_store8(vm, 0, l367, 4u32, l362)?;
    ops::i32_store(vm, 0, l367, 8u32, l364)?;
    ops::i32_store(vm, 0, l367, 12u32, l366)?;
    l368 = l367;
    return Ok(l368);
    }

    #[inline(never)]
    pub fn f_6c8f594b6d41(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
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
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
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
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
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
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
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
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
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
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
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
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l4 = s_i32_0;
    l5 = 1i32;
    l6 = 1i32;
    l7 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
            l11 = s_i32_0;
            'blk_3: {
                l12 = l11;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l12, host)?;
                l13 = s_i32_0;
                l14 = 1114376i64;
                l15 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                l16 = s_i32_0;
                ops::i64_store(vm, 0, l16, 0u32, l14)?;
                ops::i64_store(vm, 0, l16, 8u32, l15)?;
                l17 = l16;
                l18 = l13;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
                l19 = s_i32_0;
                l20 = l2;
                l21 = l19;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l20, l21, host)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l23 = l22;
                        return Ok(l23);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host)?;
                l24 = s_i64_0;
                l25 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l24, l25, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l26 = l3;
                        s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                        l27 = s_i32_0;
                        l28 = 0i64;
                        l29 = l28;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l27, host)?;
                        l30 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l29, l30, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l31 = 1i32;
                                l32 = l27;
                                l33 = l28;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l32, l33, host)?;
                                l34 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l35 = s_i32_0;
                                ops::i32_store8(vm, 0, l35, 0u32, l31)?;
                                ops::i32_store(vm, 0, l35, 4u32, l34)?;
                                s_i32_0 = l35;
                            } else {
                                l36 = 0i32;
                                l37 = 0i64;
                                l38 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l39 = s_i32_0;
                                ops::i64_store(vm, 0, l39, 0u32, l37)?;
                                ops::i64_store(vm, 0, l39, 8u32, l38)?;
                                l40 = l39;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l41 = s_i32_0;
                                ops::i32_store8(vm, 0, l41, 0u32, l36)?;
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
                                l44 = 0i64;
                                l45 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l46 = s_i32_0;
                                ops::i64_store(vm, 0, l46, 0u32, l44)?;
                                ops::i64_store(vm, 0, l46, 8u32, l45)?;
                                s_i32_0 = l46;
                            }
                        }
                        l47 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l26, l47, host)?;
                    } else {
                        l5 = 0i32;
                        l48 = l3;
                        l49 = 0i64;
                        l50 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l51 = s_i32_0;
                        ops::i64_store(vm, 0, l51, 0u32, l49)?;
                        ops::i64_store(vm, 0, l51, 8u32, l50)?;
                        l52 = l51;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l48, l52, host)?;
                    }
                }
                l53 = l2;
                l54 = l13;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l53, l54, host)?;
                l55 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                'blk_8: {
                    if s_i32_0 != 0 {
                        l56 = l55;
                        return Ok(l56);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host)?;
                l57 = s_i64_0;
                l58 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l57, l58, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        l59 = l4;
                        s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                        l60 = s_i32_0;
                        l61 = 0i64;
                        l62 = l61;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l60, host)?;
                        l63 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l62, l63, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l64 = 1i32;
                                l65 = l60;
                                l66 = l61;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l65, l66, host)?;
                                l67 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l68 = s_i32_0;
                                ops::i32_store8(vm, 0, l68, 0u32, l64)?;
                                ops::i32_store(vm, 0, l68, 4u32, l67)?;
                                s_i32_0 = l68;
                            } else {
                                l69 = 0i32;
                                l70 = 0i64;
                                l71 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l72 = s_i32_0;
                                ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                l73 = l72;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l74 = s_i32_0;
                                ops::i32_store8(vm, 0, l74, 0u32, l69)?;
                                ops::i32_store(vm, 0, l74, 4u32, l73)?;
                                s_i32_0 = l74;
                            }
                        }
                        l75 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                        'blk_11: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                                l76 = s_i32_0;
                                s_i32_0 = l76;
                            } else {
                                l77 = 0i64;
                                l78 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l79 = s_i32_0;
                                ops::i64_store(vm, 0, l79, 0u32, l77)?;
                                ops::i64_store(vm, 0, l79, 8u32, l78)?;
                                s_i32_0 = l79;
                            }
                        }
                        l80 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l59, l80, host)?;
                    } else {
                        l6 = 0i32;
                        l81 = l4;
                        l82 = 0i64;
                        l83 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l84 = s_i32_0;
                        ops::i64_store(vm, 0, l84, 0u32, l82)?;
                        ops::i64_store(vm, 0, l84, 8u32, l83)?;
                        l85 = l84;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l81, l85, host)?;
                    }
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l3, host)?;
    l86 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l4, host)?;
    l87 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l88 = s_i32_0;
    l89 = 0i32;
    l90 = 1i32;
    l91 = 2i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 19i32, host)?;
    l92 = s_i32_0;
    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
    ops::i32_store(vm, 0, l92, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l92, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l92, 16u32, l89)?;
    ops::i32_store8(vm, 0, l92, 17u32, l90)?;
    ops::i32_store8(vm, 0, l92, 18u32, l91)?;
    l93 = l92;
    l94 = l93;
    s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
    l95 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
    l96 = s_i32_0;
    l97 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l97, l96) != 0 {
                break 'blk_12;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l95, ops::i32_mul(l97, 1i32)), 0u32)?;
            l98 = s_i32_0;
            'blk_14: {
                'blk_15: {
                    if l5 != 0 {
                        l99 = l1;
                        l100 = l86;
                        l101 = 1i32;
                        l102 = l98;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l99, l100, l101, l102, host)?;
                        l103 = s_i32_0;
                        l104 = l2;
                        l105 = l103;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l104, l105, host)?;
                        l106 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l106, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l106, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                        'blk_16: {
                            if s_i32_0 != 0 {
                                l107 = l106;
                                return Ok(l107);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l106, 8u32)?;
                        l108 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l108, 0u32)?;
                        l109 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
                        l110 = s_i32_0;
                        l111 = 0i32;
                        'blk_17: {
                            'blk_18: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l111, l110) != 0 {
                                    break 'blk_17;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l109, ops::i32_mul(l111, 4i32)), 0u32)?;
                                l112 = s_i32_0;
                                'blk_19: {
                                    l113 = 0i32;
                                    l114 = 0i64;
                                    'blk_20: {
                                        'blk_21: loop {
                                            vm.deduct_1(host)?;
                                            l115 = l114;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l88, host)?;
                                            l116 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l115, l116, host)?;
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_20;
                                            }
                                            l117 = l114;
                                            l118 = l117;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l88, host)?;
                                            l119 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l118, l119, host)?;
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    l120 = 1i32;
                                                    l121 = l88;
                                                    l122 = l117;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l121, l122, host)?;
                                                    l123 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                                    l124 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l124, 0u32, l120)?;
                                                    ops::i32_store(vm, 0, l124, 4u32, l123)?;
                                                    s_i32_0 = l124;
                                                } else {
                                                    l125 = 0i32;
                                                    l126 = 0i64;
                                                    l127 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                    l128 = s_i32_0;
                                                    ops::i64_store(vm, 0, l128, 0u32, l126)?;
                                                    ops::i64_store(vm, 0, l128, 8u32, l127)?;
                                                    l129 = l128;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                                    l130 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l130, 0u32, l125)?;
                                                    ops::i32_store(vm, 0, l130, 4u32, l129)?;
                                                    s_i32_0 = l130;
                                                }
                                            }
                                            l131 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l131, 0u32)?;
                                            'blk_23: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l131, 4u32)?;
                                                    l132 = s_i32_0;
                                                    s_i32_0 = l132;
                                                } else {
                                                    break 'blk_20;
                                                }
                                            }
                                            l133 = s_i32_0;
                                            l134 = l133;
                                            l135 = l112;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l134, l135, host)?;
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    l113 = 1i32;
                                                    break 'blk_20;
                                                } else {
                                                }
                                            }
                                            l136 = l114;
                                            l137 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l136, l137, host)?;
                                            l114 = s_i64_0;
                                            continue 'blk_21;
                                            break 'blk_21;
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l113, host)?;
                                    'blk_25: {
                                        if s_i32_0 != 0 {
                                            l138 = l88;
                                            l139 = l112;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l138, l139, host)?;
                                        } else {
                                        }
                                    }
                                }
                                l111 = ops::i32_add(l111, 1i32);
                                continue 'blk_18;
                                break 'blk_18;
                            }
                        }
                    } else {
                    }
                }
                'blk_26: {
                    if l6 != 0 {
                        l140 = l1;
                        l141 = l87;
                        l142 = 2i32;
                        l143 = l98;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l140, l141, l142, l143, host)?;
                        l144 = s_i32_0;
                        l145 = l2;
                        l146 = l144;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l145, l146, host)?;
                        l147 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l147, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l147, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                        'blk_27: {
                            if s_i32_0 != 0 {
                                l148 = l147;
                                return Ok(l148);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l147, 8u32)?;
                        l149 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l149, 0u32)?;
                        l150 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l149, 4u32)?;
                        l151 = s_i32_0;
                        l152 = 0i32;
                        'blk_28: {
                            'blk_29: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l152, l151) != 0 {
                                    break 'blk_28;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l150, ops::i32_mul(l152, 4i32)), 0u32)?;
                                l153 = s_i32_0;
                                'blk_30: {
                                    l154 = 0i32;
                                    l155 = 0i64;
                                    'blk_31: {
                                        'blk_32: loop {
                                            vm.deduct_1(host)?;
                                            l156 = l155;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l88, host)?;
                                            l157 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l156, l157, host)?;
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_31;
                                            }
                                            l158 = l155;
                                            l159 = l158;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l88, host)?;
                                            l160 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l159, l160, host)?;
                                            'blk_33: {
                                                if s_i32_0 != 0 {
                                                    l161 = 1i32;
                                                    l162 = l88;
                                                    l163 = l158;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l162, l163, host)?;
                                                    l164 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                                    l165 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l165, 0u32, l161)?;
                                                    ops::i32_store(vm, 0, l165, 4u32, l164)?;
                                                    s_i32_0 = l165;
                                                } else {
                                                    l166 = 0i32;
                                                    l167 = 0i64;
                                                    l168 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                    l169 = s_i32_0;
                                                    ops::i64_store(vm, 0, l169, 0u32, l167)?;
                                                    ops::i64_store(vm, 0, l169, 8u32, l168)?;
                                                    l170 = l169;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                                    l171 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l171, 0u32, l166)?;
                                                    ops::i32_store(vm, 0, l171, 4u32, l170)?;
                                                    s_i32_0 = l171;
                                                }
                                            }
                                            l172 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l172, 0u32)?;
                                            'blk_34: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l172, 4u32)?;
                                                    l173 = s_i32_0;
                                                    s_i32_0 = l173;
                                                } else {
                                                    break 'blk_31;
                                                }
                                            }
                                            l174 = s_i32_0;
                                            l175 = l174;
                                            l176 = l153;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l175, l176, host)?;
                                            'blk_35: {
                                                if s_i32_0 != 0 {
                                                    l154 = 1i32;
                                                    break 'blk_31;
                                                } else {
                                                }
                                            }
                                            l177 = l155;
                                            l178 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l177, l178, host)?;
                                            l155 = s_i64_0;
                                            continue 'blk_32;
                                            break 'blk_32;
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l154, host)?;
                                    'blk_36: {
                                        if s_i32_0 != 0 {
                                            l179 = l88;
                                            l180 = l153;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l179, l180, host)?;
                                        } else {
                                        }
                                    }
                                }
                                l152 = ops::i32_add(l152, 1i32);
                                continue 'blk_29;
                                break 'blk_29;
                            }
                        }
                    } else {
                    }
                }
                l181 = l1;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                l182 = s_i32_0;
                ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                ops::i32_store(vm, 0, l182, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l182, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                l183 = l182;
                l184 = 0i32;
                l185 = l98;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l181, l183, l184, l185, host)?;
                l186 = s_i32_0;
                l187 = l2;
                l188 = l186;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l187, l188, host)?;
                l189 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l189, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l189, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                'blk_37: {
                    if s_i32_0 != 0 {
                        l190 = l189;
                        return Ok(l190);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l189, 8u32)?;
                l191 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l191, 0u32)?;
                l192 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l191, 4u32)?;
                l193 = s_i32_0;
                l194 = 0i32;
                'blk_38: {
                    'blk_39: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l194, l193) != 0 {
                            break 'blk_38;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l192, ops::i32_mul(l194, 4i32)), 0u32)?;
                        l195 = s_i32_0;
                        'blk_40: {
                            l196 = 0i32;
                            l197 = 0i64;
                            'blk_41: {
                                'blk_42: loop {
                                    vm.deduct_1(host)?;
                                    l198 = l197;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l88, host)?;
                                    l199 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l198, l199, host)?;
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        break 'blk_41;
                                    }
                                    l200 = l197;
                                    l201 = l200;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l88, host)?;
                                    l202 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l201, l202, host)?;
                                    'blk_43: {
                                        if s_i32_0 != 0 {
                                            l203 = 1i32;
                                            l204 = l88;
                                            l205 = l200;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l204, l205, host)?;
                                            l206 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                            l207 = s_i32_0;
                                            ops::i32_store8(vm, 0, l207, 0u32, l203)?;
                                            ops::i32_store(vm, 0, l207, 4u32, l206)?;
                                            s_i32_0 = l207;
                                        } else {
                                            l208 = 0i32;
                                            l209 = 0i64;
                                            l210 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l211 = s_i32_0;
                                            ops::i64_store(vm, 0, l211, 0u32, l209)?;
                                            ops::i64_store(vm, 0, l211, 8u32, l210)?;
                                            l212 = l211;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                            l213 = s_i32_0;
                                            ops::i32_store8(vm, 0, l213, 0u32, l208)?;
                                            ops::i32_store(vm, 0, l213, 4u32, l212)?;
                                            s_i32_0 = l213;
                                        }
                                    }
                                    l214 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l214, 0u32)?;
                                    'blk_44: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l214, 4u32)?;
                                            l215 = s_i32_0;
                                            s_i32_0 = l215;
                                        } else {
                                            break 'blk_41;
                                        }
                                    }
                                    l216 = s_i32_0;
                                    l217 = l216;
                                    l218 = l195;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l217, l218, host)?;
                                    'blk_45: {
                                        if s_i32_0 != 0 {
                                            l196 = 1i32;
                                            break 'blk_41;
                                        } else {
                                        }
                                    }
                                    l219 = l197;
                                    l220 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l219, l220, host)?;
                                    l197 = s_i64_0;
                                    continue 'blk_42;
                                    break 'blk_42;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l196, host)?;
                            'blk_46: {
                                if s_i32_0 != 0 {
                                    l221 = l88;
                                    l222 = l195;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l221, l222, host)?;
                                } else {
                                }
                            }
                        }
                        l194 = ops::i32_add(l194, 1i32);
                        continue 'blk_39;
                        break 'blk_39;
                    }
                }
            }
            l97 = ops::i32_add(l97, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l223 = l2;
    l224 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l88, host)?;
    l225 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l226 = s_i32_0;
    ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
    ops::i32_store(vm, 0, l226, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l226, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
    l227 = l226;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l228 = s_i32_0;
    ops::i32_store(vm, 0, l228, 0u32, l223)?;
    ops::i32_store8(vm, 0, l228, 4u32, l224)?;
    ops::i32_store(vm, 0, l228, 8u32, l225)?;
    ops::i32_store(vm, 0, l228, 12u32, l227)?;
    l229 = l228;
    return Ok(l229);
    }

}
