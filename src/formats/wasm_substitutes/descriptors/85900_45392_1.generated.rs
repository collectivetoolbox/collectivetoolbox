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

//! Generated native Rust WebAssembly substitute descriptors `85900_45392_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 2usize, 1usize];
const FN_0_CALLEES: &[usize] = &[398usize];
const FN_1_GLOBALS: &[usize] = &[3usize, 2usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 0usize, 1usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 49usize, 50usize, 51usize, 52usize, 53usize, 54usize, 55usize, 56usize, 57usize, 58usize, 59usize, 60usize, 61usize, 62usize, 63usize, 64usize, 65usize, 66usize, 67usize, 68usize, 69usize, 70usize, 71usize, 72usize, 73usize, 74usize, 75usize, 76usize, 77usize, 78usize, 79usize, 80usize, 81usize, 82usize, 83usize, 84usize, 85usize, 86usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 93usize, 94usize, 95usize, 96usize, 97usize, 98usize, 99usize, 100usize, 101usize, 102usize, 103usize, 104usize, 105usize, 106usize, 107usize, 108usize, 109usize, 110usize, 111usize, 112usize, 113usize, 114usize, 115usize, 116usize, 117usize, 118usize, 119usize, 120usize, 121usize, 122usize, 123usize, 124usize, 125usize, 126usize, 127usize, 128usize, 129usize, 130usize, 131usize, 132usize, 133usize, 134usize, 135usize, 136usize, 137usize, 138usize, 139usize, 140usize, 141usize, 142usize, 143usize, 144usize, 145usize, 146usize, 147usize, 148usize, 149usize, 150usize, 151usize, 152usize, 153usize, 154usize, 155usize, 156usize, 157usize, 158usize, 159usize, 160usize, 161usize, 162usize, 163usize, 164usize, 165usize, 166usize, 167usize, 168usize, 169usize, 170usize, 171usize, 172usize, 173usize, 174usize, 175usize, 176usize, 177usize, 178usize, 179usize, 180usize, 181usize, 182usize, 183usize, 184usize, 185usize, 186usize, 187usize, 188usize, 189usize, 190usize, 191usize, 192usize, 193usize, 194usize, 195usize, 196usize, 197usize, 198usize, 199usize, 200usize, 201usize, 202usize, 203usize, 204usize, 205usize, 206usize, 207usize, 208usize, 209usize, 210usize, 211usize, 212usize, 213usize, 214usize, 215usize, 216usize, 217usize, 218usize, 219usize, 220usize, 221usize, 222usize, 223usize, 224usize, 225usize, 226usize, 227usize, 228usize, 229usize, 230usize, 231usize, 232usize, 233usize, 234usize, 235usize, 236usize, 237usize, 238usize, 239usize, 240usize, 241usize, 242usize, 243usize, 244usize, 245usize, 246usize, 247usize, 248usize, 249usize, 250usize, 251usize, 252usize, 253usize, 254usize, 255usize, 256usize, 257usize, 258usize, 259usize, 260usize, 261usize, 262usize, 263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 269usize, 270usize, 271usize, 272usize, 273usize, 274usize, 275usize, 276usize, 277usize, 278usize, 279usize, 280usize, 281usize, 282usize, 283usize, 284usize, 285usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 292usize, 293usize, 294usize, 295usize, 296usize, 297usize, 298usize, 299usize, 300usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 311usize, 312usize, 313usize, 314usize, 315usize, 316usize, 317usize, 318usize, 319usize, 320usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 327usize, 328usize, 329usize, 330usize, 331usize, 332usize, 333usize, 334usize, 335usize, 336usize, 337usize, 338usize, 339usize, 340usize, 341usize, 342usize, 343usize, 344usize, 345usize, 346usize, 347usize, 348usize, 349usize, 350usize, 351usize, 352usize, 353usize, 354usize, 355usize, 356usize, 357usize, 358usize, 359usize, 360usize, 361usize, 362usize, 363usize, 364usize, 365usize, 366usize, 367usize, 368usize, 369usize, 370usize, 371usize, 372usize, 373usize, 374usize, 375usize, 376usize, 377usize, 378usize, 379usize, 380usize, 381usize, 382usize, 383usize, 384usize, 385usize, 386usize, 387usize, 388usize, 389usize, 390usize, 391usize, 392usize, 393usize, 394usize, 395usize, 396usize, 397usize, 398usize, 399usize, 400usize, 401usize, 402usize, 403usize, 404usize, 405usize, 406usize, 407usize, 408usize, 409usize, 410usize, 411usize, 412usize, 413usize, 414usize, 415usize, 416usize, 417usize, 418usize, 419usize, 420usize, 421usize, 422usize, 423usize, 424usize, 425usize, 426usize, 427usize, 428usize, 429usize, 430usize, 431usize, 432usize, 433usize, 434usize, 435usize, 436usize, 437usize, 438usize, 439usize, 440usize, 441usize, 442usize, 443usize, 444usize, 445usize, 446usize, 447usize, 448usize, 449usize, 450usize, 451usize, 452usize, 453usize, 454usize, 455usize, 456usize, 457usize, 458usize, 459usize, 460usize, 461usize, 462usize, 463usize, 464usize, 465usize, 466usize, 467usize, 468usize, 469usize, 470usize, 471usize, 472usize, 473usize, 474usize, 475usize, 476usize, 477usize, 478usize, 479usize, 480usize, 481usize, 482usize, 483usize, 484usize, 485usize, 486usize, 487usize, 488usize, 489usize, 490usize, 491usize, 492usize, 493usize, 494usize, 495usize, 496usize, 497usize, 498usize, 499usize, 500usize, 501usize, 502usize, 503usize, 504usize, 505usize, 506usize, 507usize, 508usize, 509usize, 510usize, 511usize, 512usize, 513usize, 514usize, 515usize, 516usize, 517usize, 518usize, 519usize, 520usize, 521usize, 522usize, 523usize, 524usize, 525usize, 526usize, 527usize, 528usize, 529usize, 530usize, 531usize, 532usize, 533usize, 534usize, 535usize, 536usize, 537usize, 538usize, 539usize, 540usize, 541usize, 542usize, 543usize, 544usize, 545usize, 546usize, 547usize, 548usize, 549usize, 550usize, 551usize, 552usize, 553usize, 554usize, 555usize, 556usize, 557usize, 558usize, 559usize, 560usize, 561usize, 562usize, 563usize, 564usize, 565usize, 566usize, 567usize, 568usize, 569usize, 570usize, 571usize, 572usize, 573usize, 574usize, 575usize, 576usize, 577usize, 578usize, 579usize, 580usize, 581usize, 582usize, 583usize, 584usize, 585usize, 586usize, 587usize, 588usize, 589usize, 590usize, 591usize, 592usize, 593usize, 594usize, 595usize, 596usize, 597usize, 598usize, 599usize, 600usize, 601usize, 602usize, 603usize, 604usize, 605usize, 606usize, 607usize, 608usize, 609usize, 610usize, 611usize, 612usize, 613usize, 614usize, 615usize, 616usize, 617usize, 618usize, 619usize, 620usize, 621usize, 622usize, 623usize, 624usize, 625usize, 626usize, 627usize, 628usize, 629usize, 630usize, 631usize, 632usize, 633usize, 634usize, 635usize, 636usize, 637usize, 638usize, 639usize, 640usize, 641usize, 642usize, 643usize, 644usize, 645usize, 646usize, 647usize, 648usize, 649usize, 650usize, 651usize, 652usize, 653usize, 654usize, 655usize, 656usize, 657usize, 658usize, 659usize, 660usize, 661usize, 662usize, 663usize, 664usize, 665usize, 666usize, 667usize, 668usize, 669usize, 670usize, 671usize, 672usize, 673usize, 674usize, 675usize, 676usize, 677usize, 678usize, 679usize, 680usize, 681usize, 682usize, 683usize, 684usize, 685usize, 686usize, 687usize, 688usize, 689usize, 690usize, 691usize, 692usize, 693usize, 694usize, 695usize, 696usize, 697usize, 698usize, 699usize, 700usize, 701usize, 702usize, 703usize, 704usize, 705usize, 706usize, 707usize, 708usize, 709usize, 710usize, 711usize, 712usize, 713usize, 714usize, 715usize, 716usize, 717usize, 718usize, 719usize, 720usize, 721usize, 722usize, 723usize, 724usize, 725usize, 726usize, 727usize, 728usize, 729usize, 730usize, 731usize, 732usize, 733usize, 734usize, 735usize, 736usize, 737usize, 738usize, 739usize, 740usize, 741usize, 742usize, 743usize, 744usize, 745usize, 746usize, 747usize, 748usize, 749usize, 750usize, 751usize, 752usize, 753usize, 754usize, 755usize, 756usize, 757usize, 758usize, 759usize, 760usize, 761usize, 762usize, 763usize, 764usize, 765usize, 766usize, 767usize, 768usize, 769usize, 770usize, 771usize, 772usize, 773usize, 774usize, 775usize, 776usize, 777usize, 778usize, 779usize, 780usize, 781usize, 782usize, 783usize, 784usize, 785usize, 786usize, 787usize, 788usize, 789usize, 790usize, 791usize, 792usize, 793usize, 794usize, 795usize, 796usize, 797usize, 798usize, 799usize, 800usize, 801usize, 802usize, 803usize, 804usize, 805usize, 806usize, 807usize, 808usize, 809usize, 810usize, 811usize, 812usize, 813usize, 814usize, 815usize, 816usize, 817usize, 818usize, 819usize, 820usize, 821usize, 822usize, 823usize, 824usize, 825usize, 826usize, 827usize, 828usize, 829usize, 830usize, 831usize, 832usize, 833usize, 834usize, 835usize, 836usize, 837usize, 838usize, 839usize, 840usize, 841usize, 842usize, 843usize, 844usize, 845usize, 846usize, 847usize, 848usize, 849usize, 850usize, 851usize, 852usize, 853usize, 854usize, 855usize, 856usize, 857usize, 858usize, 859usize, 860usize, 861usize, 862usize, 863usize, 864usize, 865usize, 866usize, 867usize, 868usize, 869usize, 870usize, 871usize, 872usize, 873usize, 874usize, 875usize, 876usize, 877usize, 878usize, 879usize, 880usize, 881usize, 882usize, 883usize, 884usize, 885usize, 886usize, 887usize, 888usize, 889usize, 890usize, 891usize, 892usize, 893usize, 894usize, 895usize, 896usize, 897usize, 898usize, 899usize, 900usize, 901usize, 902usize, 903usize, 904usize, 905usize, 906usize, 907usize, 908usize, 909usize, 910usize, 911usize, 912usize, 913usize, 914usize, 915usize, 916usize, 917usize, 918usize, 919usize, 920usize, 921usize, 922usize, 923usize, 924usize, 925usize, 926usize, 927usize, 928usize, 929usize, 930usize, 931usize, 932usize, 933usize, 934usize, 935usize, 936usize, 937usize, 938usize, 939usize, 940usize, 941usize, 942usize, 943usize, 944usize, 945usize, 946usize, 947usize, 948usize, 949usize, 950usize, 951usize, 952usize, 953usize, 954usize, 955usize, 956usize, 957usize, 958usize, 959usize, 960usize, 961usize, 962usize, 963usize, 964usize, 965usize, 966usize, 967usize, 968usize, 969usize, 970usize, 971usize, 972usize, 973usize, 974usize, 975usize, 976usize, 977usize, 978usize, 979usize, 980usize, 981usize, 982usize, 983usize, 984usize, 985usize, 986usize, 987usize, 988usize, 989usize, 990usize, 991usize, 992usize, 993usize, 994usize, 995usize, 996usize, 997usize, 998usize, 999usize, 1000usize, 1001usize, 1002usize, 1003usize, 1004usize, 1005usize, 1006usize, 1007usize, 1008usize, 1009usize, 1010usize, 1011usize, 1012usize, 1013usize, 1014usize, 1015usize, 1016usize, 1017usize, 1018usize, 1019usize, 1020usize, 1021usize, 1022usize, 1023usize, 1024usize, 1025usize, 1026usize, 1027usize, 1028usize, 1029usize, 1030usize, 1031usize, 1032usize, 1033usize, 1034usize, 1035usize, 1036usize, 1037usize, 1038usize, 1039usize, 1040usize, 1041usize, 1042usize, 1043usize, 1044usize, 1045usize, 1046usize, 1047usize, 1048usize, 1049usize, 1050usize, 1051usize, 1052usize, 1053usize, 1054usize, 1055usize, 1056usize, 1057usize, 1058usize, 1059usize, 1060usize, 1061usize, 1062usize, 1063usize, 1064usize, 1065usize, 1066usize, 1067usize, 1068usize, 1069usize, 1070usize, 1071usize, 1072usize, 1073usize, 1074usize, 1075usize, 1076usize, 1077usize, 1078usize, 1079usize, 1080usize, 1081usize, 1082usize, 1083usize, 1084usize, 1085usize, 1086usize, 1087usize, 1088usize, 1089usize, 1090usize, 1091usize, 1092usize, 1093usize, 1094usize, 1095usize, 1096usize, 1097usize, 1098usize, 1099usize, 1100usize, 1101usize, 1102usize, 1103usize, 1104usize, 1105usize, 1106usize, 1107usize, 1108usize, 1109usize, 1110usize, 1111usize, 1112usize, 1113usize, 1114usize, 1115usize, 1116usize, 1117usize, 1118usize, 1119usize, 1120usize, 1121usize, 1122usize, 1123usize, 1124usize, 1125usize, 1126usize, 1127usize, 1128usize, 1129usize, 1130usize, 1131usize, 1132usize, 1133usize, 1134usize, 1135usize, 2usize, 1136usize, 1137usize, 1138usize, 1139usize, 1140usize, 1141usize, 1142usize, 1143usize, 1144usize, 1145usize, 1146usize, 1147usize, 1148usize, 1149usize, 1150usize, 1151usize, 1152usize, 1153usize, 1154usize, 1155usize, 1156usize, 1157usize, 1158usize, 1159usize, 1160usize, 1161usize, 1162usize, 1163usize, 1164usize, 1165usize, 1166usize, 1167usize, 1168usize, 1169usize, 1170usize];
const FN_1_CALLEES: &[usize] = &[398usize, 283usize];
const FN_2_GLOBALS: &[usize] = &[2usize];
const FN_2_CALLEES: &[usize] = &[0usize, 398usize];
const FN_3_GLOBALS: &[usize] = &[2usize];
const FN_3_CALLEES: &[usize] = &[0usize, 398usize];
const FN_4_GLOBALS: &[usize] = &[2usize];
const FN_4_CALLEES: &[usize] = &[0usize, 398usize];
const FN_5_GLOBALS: &[usize] = &[2usize];
const FN_5_CALLEES: &[usize] = &[0usize, 398usize];
const FN_6_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_6_CALLEES: &[usize] = &[0usize, 398usize];
const FN_7_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 398usize];
const FN_8_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_8_CALLEES: &[usize] = &[0usize, 12usize, 398usize];
const FN_9_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_9_CALLEES: &[usize] = &[0usize, 0usize, 398usize];
const FN_10_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_10_CALLEES: &[usize] = &[0usize, 13usize, 398usize];
const FN_11_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_11_CALLEES: &[usize] = &[0usize, 1usize, 398usize];
const FN_12_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_12_CALLEES: &[usize] = &[0usize, 9usize, 398usize];
const FN_13_GLOBALS: &[usize] = &[2usize];
const FN_13_CALLEES: &[usize] = &[0usize, 284usize];
const FN_14_GLOBALS: &[usize] = &[2usize];
const FN_14_CALLEES: &[usize] = &[0usize, 284usize];
const FN_15_GLOBALS: &[usize] = &[2usize];
const FN_15_CALLEES: &[usize] = &[0usize];
const FN_16_GLOBALS: &[usize] = &[2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_GLOBALS: &[usize] = &[2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_GLOBALS: &[usize] = &[2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 2usize];
const FN_19_GLOBALS: &[usize] = &[2usize];
const FN_19_CALLEES: &[usize] = &[0usize, 398usize];
const FN_20_GLOBALS: &[usize] = &[2usize];
const FN_20_CALLEES: &[usize] = &[0usize, 398usize];
const FN_21_GLOBALS: &[usize] = &[2usize];
const FN_21_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 398usize];
const FN_22_GLOBALS: &[usize] = &[2usize];
const FN_22_CALLEES: &[usize] = &[0usize, 1usize, 398usize];
const FN_23_GLOBALS: &[usize] = &[2usize];
const FN_23_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_24_GLOBALS: &[usize] = &[2usize];
const FN_24_CALLEES: &[usize] = &[0usize, 5usize];
const FN_25_GLOBALS: &[usize] = &[2usize];
const FN_25_CALLEES: &[usize] = &[0usize, 1usize];
const FN_26_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_26_CALLEES: &[usize] = &[0usize, 284usize];
const FN_27_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_27_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 398usize];
const FN_28_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_28_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 398usize];
const FN_29_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_29_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 398usize];
const FN_30_GLOBALS: &[usize] = &[2usize];
const FN_30_CALLEES: &[usize] = &[0usize, 398usize];
const FN_31_GLOBALS: &[usize] = &[2usize];
const FN_31_CALLEES: &[usize] = &[0usize, 398usize];
const FN_32_GLOBALS: &[usize] = &[2usize];
const FN_32_CALLEES: &[usize] = &[0usize, 398usize];
const FN_33_GLOBALS: &[usize] = &[2usize];
const FN_33_CALLEES: &[usize] = &[0usize, 398usize];
const FN_34_GLOBALS: &[usize] = &[2usize];
const FN_34_CALLEES: &[usize] = &[0usize, 1usize, 285usize, 0usize, 398usize];
const FN_35_GLOBALS: &[usize] = &[2usize];
const FN_35_CALLEES: &[usize] = &[0usize, 0usize, 285usize, 1usize, 398usize];
const FN_36_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_36_CALLEES: &[usize] = &[0usize, 398usize, 19usize];
const FN_37_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_37_CALLEES: &[usize] = &[0usize, 398usize, 20usize];
const FN_38_GLOBALS: &[usize] = &[2usize];
const FN_38_CALLEES: &[usize] = &[0usize, 19usize, 285usize, 20usize, 17usize];
const FN_39_GLOBALS: &[usize] = &[2usize];
const FN_39_CALLEES: &[usize] = &[0usize, 20usize, 285usize, 19usize, 17usize];
const FN_40_GLOBALS: &[usize] = &[2usize];
const FN_40_CALLEES: &[usize] = &[0usize, 286usize];
const FN_41_GLOBALS: &[usize] = &[2usize];
const FN_41_CALLEES: &[usize] = &[0usize, 286usize];
const FN_42_GLOBALS: &[usize] = &[2usize];
const FN_42_CALLEES: &[usize] = &[0usize, 286usize];
const FN_43_GLOBALS: &[usize] = &[2usize];
const FN_43_CALLEES: &[usize] = &[0usize, 0usize, 285usize];
const FN_44_GLOBALS: &[usize] = &[2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 285usize];
const FN_45_GLOBALS: &[usize] = &[2usize, 11usize, 5usize];
const FN_45_CALLEES: &[usize] = &[0usize, 284usize, 398usize, 2usize, 399usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 287usize];
const FN_46_GLOBALS: &[usize] = &[2usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 398usize];
const FN_47_GLOBALS: &[usize] = &[2usize];
const FN_47_CALLEES: &[usize] = &[0usize, 26usize, 398usize];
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
const FN_58_CALLEES: &[usize] = &[0usize, 288usize, 289usize, 290usize];
const FN_59_GLOBALS: &[usize] = &[2usize];
const FN_59_CALLEES: &[usize] = &[0usize, 398usize];
const FN_60_GLOBALS: &[usize] = &[2usize];
const FN_60_CALLEES: &[usize] = &[0usize, 398usize];
const FN_61_GLOBALS: &[usize] = &[2usize];
const FN_61_CALLEES: &[usize] = &[0usize, 0usize];
const FN_62_GLOBALS: &[usize] = &[2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 1usize, 398usize];
const FN_63_GLOBALS: &[usize] = &[2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 1usize, 398usize];
const FN_64_GLOBALS: &[usize] = &[2usize];
const FN_64_CALLEES: &[usize] = &[0usize, 398usize];
const FN_65_GLOBALS: &[usize] = &[2usize, 95usize, 96usize];
const FN_65_CALLEES: &[usize] = &[0usize];
const FN_66_GLOBALS: &[usize] = &[2usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[2usize, 1079usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 11usize];
const FN_68_GLOBALS: &[usize] = &[2usize];
const FN_68_CALLEES: &[usize] = &[0usize];
const FN_69_GLOBALS: &[usize] = &[2usize, 1079usize];
const FN_69_CALLEES: &[usize] = &[0usize, 22usize, 2usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[2usize];
const FN_70_CALLEES: &[usize] = &[0usize, 15usize, 10usize, 285usize, 286usize, 1usize];
const FN_71_GLOBALS: &[usize] = &[2usize];
const FN_71_CALLEES: &[usize] = &[0usize, 12usize, 1usize, 291usize, 0usize, 285usize, 286usize, 15usize, 10usize, 20usize, 400usize, 292usize];
const FN_72_GLOBALS: &[usize] = &[2usize];
const FN_72_CALLEES: &[usize] = &[0usize, 1usize, 10usize, 0usize, 401usize];
const FN_73_GLOBALS: &[usize] = &[2usize];
const FN_73_CALLEES: &[usize] = &[0usize, 10usize, 12usize, 1usize, 0usize, 0usize, 401usize];
const FN_74_GLOBALS: &[usize] = &[2usize];
const FN_74_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 75usize, 293usize, 1usize, 290usize, 294usize, 295usize, 0usize, 19usize, 17usize, 291usize, 286usize, 2usize, 14usize, 1usize];
const FN_75_GLOBALS: &[usize] = &[2usize];
const FN_75_CALLEES: &[usize] = &[0usize, 0usize, 14usize, 75usize, 293usize, 398usize, 2usize, 288usize, 289usize, 294usize, 1usize, 0usize, 401usize];
const FN_76_GLOBALS: &[usize] = &[2usize, 31usize, 43usize, 172usize, 264usize];
const FN_76_CALLEES: &[usize] = &[0usize, 21usize, 398usize];
const FN_77_GLOBALS: &[usize] = &[2usize, 77usize];
const FN_77_CALLEES: &[usize] = &[0usize, 27usize, 398usize];
const FN_78_GLOBALS: &[usize] = &[2usize, 54usize, 43usize, 55usize, 49usize];
const FN_78_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 2usize, 75usize, 18usize, 21usize, 22usize, 401usize];
const FN_79_GLOBALS: &[usize] = &[2usize, 47usize, 49usize, 50usize, 48usize, 43usize, 264usize];
const FN_79_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 2usize, 21usize, 401usize];
const FN_80_GLOBALS: &[usize] = &[2usize, 11usize, 22usize, 26usize, 23usize, 25usize];
const FN_80_CALLEES: &[usize] = &[0usize, 284usize, 17usize, 398usize, 14usize, 2usize, 15usize, 11usize, 21usize, 286usize, 3usize, 20usize, 2usize, 76usize, 16usize, 401usize];
const FN_81_GLOBALS: &[usize] = &[2usize, 596usize];
const FN_81_CALLEES: &[usize] = &[0usize, 23usize, 0usize, 0usize];
const FN_82_GLOBALS: &[usize] = &[2usize];
const FN_82_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_83_GLOBALS: &[usize] = &[2usize, 26usize, 31usize, 30usize, 32usize];
const FN_83_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 14usize, 21usize, 2usize, 2usize, 4usize, 75usize, 295usize, 286usize, 16usize, 292usize, 2usize, 401usize];
const FN_84_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 40usize, 41usize];
const FN_84_CALLEES: &[usize] = &[0usize, 21usize];
const FN_85_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 39usize, 42usize, 43usize];
const FN_85_CALLEES: &[usize] = &[0usize, 77usize, 21usize, 1usize];
const FN_86_GLOBALS: &[usize] = &[2usize];
const FN_86_CALLEES: &[usize] = &[0usize, 77usize, 30usize, 0usize];
const FN_87_GLOBALS: &[usize] = &[2usize, 264usize, 43usize];
const FN_87_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 77usize, 21usize, 1usize];
const FN_88_GLOBALS: &[usize] = &[2usize, 54usize, 55usize, 264usize, 43usize];
const FN_88_CALLEES: &[usize] = &[0usize, 77usize, 21usize, 398usize, 10usize, 1usize, 401usize, 12usize, 1usize];
const FN_89_GLOBALS: &[usize] = &[2usize, 47usize, 49usize, 50usize, 48usize, 264usize, 43usize];
const FN_89_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 398usize, 77usize, 21usize, 14usize, 401usize, 2usize];
const FN_90_GLOBALS: &[usize] = &[2usize, 22usize, 25usize, 26usize, 27usize, 23usize];
const FN_90_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 77usize, 21usize, 22usize, 23usize, 10usize, 401usize, 285usize, 400usize, 1usize];
const FN_91_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_91_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 398usize, 19usize, 0usize, 17usize];
const FN_92_GLOBALS: &[usize] = &[2usize, 31usize, 596usize, 26usize, 27usize, 30usize, 32usize];
const FN_92_CALLEES: &[usize] = &[0usize, 77usize, 21usize, 398usize, 1usize, 5usize, 23usize, 31usize, 10usize, 401usize, 285usize, 400usize, 292usize, 295usize, 1usize];
const FN_93_GLOBALS: &[usize] = &[2usize];
const FN_93_CALLEES: &[usize] = &[0usize, 75usize, 293usize, 290usize, 294usize, 295usize];
const FN_94_GLOBALS: &[usize] = &[2usize];
const FN_94_CALLEES: &[usize] = &[0usize, 398usize, 31usize, 296usize, 297usize, 10usize, 75usize, 5usize, 0usize, 401usize];
const FN_95_GLOBALS: &[usize] = &[2usize];
const FN_95_CALLEES: &[usize] = &[0usize, 15usize];
const FN_96_GLOBALS: &[usize] = &[2usize];
const FN_96_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 2usize];
const FN_97_GLOBALS: &[usize] = &[2usize];
const FN_97_CALLEES: &[usize] = &[0usize, 32usize, 398usize];
const FN_98_GLOBALS: &[usize] = &[2usize];
const FN_98_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 77usize, 2usize, 1usize, 401usize, 2usize, 32usize, 298usize];
const FN_99_GLOBALS: &[usize] = &[2usize];
const FN_99_CALLEES: &[usize] = &[0usize, 398usize, 2usize, 0usize, 1usize, 14usize, 4usize, 77usize, 401usize];
const FN_100_GLOBALS: &[usize] = &[2usize];
const FN_100_CALLEES: &[usize] = &[0usize, 14usize];
const FN_101_GLOBALS: &[usize] = &[2usize, 332usize, 333usize];
const FN_101_CALLEES: &[usize] = &[0usize, 21usize];
const FN_102_GLOBALS: &[usize] = &[2usize, 327usize, 340usize, 334usize, 337usize, 353usize, 356usize];
const FN_102_CALLEES: &[usize] = &[0usize, 21usize];
const FN_103_GLOBALS: &[usize] = &[2usize, 321usize, 326usize, 328usize, 329usize, 331usize, 338usize, 339usize, 352usize, 357usize, 358usize];
const FN_103_CALLEES: &[usize] = &[0usize, 21usize];
const FN_104_GLOBALS: &[usize] = &[2usize, 203usize, 209usize, 44usize, 47usize, 50usize, 52usize, 57usize, 58usize, 60usize, 61usize, 373usize, 71usize, 73usize, 77usize, 92usize, 93usize, 99usize, 100usize, 118usize, 119usize, 121usize, 140usize, 141usize, 166usize, 172usize, 194usize, 264usize];
const FN_104_CALLEES: &[usize] = &[0usize, 21usize];
const FN_105_GLOBALS: &[usize] = &[2usize, 596usize, 600usize, 604usize, 609usize, 611usize, 612usize, 1071usize, 1072usize, 1073usize];
const FN_105_CALLEES: &[usize] = &[0usize, 23usize];
const FN_106_GLOBALS: &[usize] = &[2usize, 140usize, 142usize, 166usize, 202usize];
const FN_106_CALLEES: &[usize] = &[0usize, 21usize];
const FN_107_GLOBALS: &[usize] = &[2usize, 280usize, 314usize, 345usize, 350usize, 359usize];
const FN_107_CALLEES: &[usize] = &[0usize, 21usize];
const FN_108_GLOBALS: &[usize] = &[2usize, 246usize, 263usize, 276usize, 279usize, 317usize, 340usize, 352usize, 358usize, 362usize, 367usize, 51usize, 56usize, 196usize, 47usize];
const FN_108_CALLEES: &[usize] = &[0usize, 21usize];
const FN_109_GLOBALS: &[usize] = &[2usize, 608usize, 609usize, 742usize, 881usize, 596usize];
const FN_109_CALLEES: &[usize] = &[0usize, 23usize];
const FN_110_GLOBALS: &[usize] = &[2usize];
const FN_110_CALLEES: &[usize] = &[0usize, 1usize, 75usize, 294usize];
const FN_111_GLOBALS: &[usize] = &[2usize];
const FN_111_CALLEES: &[usize] = &[0usize, 14usize, 1usize, 31usize, 2usize, 401usize, 2usize, 0usize];
const FN_112_GLOBALS: &[usize] = &[2usize];
const FN_112_CALLEES: &[usize] = &[0usize, 398usize, 2usize, 0usize, 77usize, 1usize, 10usize, 5usize, 401usize];
const FN_113_GLOBALS: &[usize] = &[2usize];
const FN_113_CALLEES: &[usize] = &[0usize, 288usize, 289usize];
const FN_114_GLOBALS: &[usize] = &[2usize];
const FN_114_CALLEES: &[usize] = &[0usize, 288usize, 289usize, 290usize];
const FN_115_GLOBALS: &[usize] = &[2usize];
const FN_115_CALLEES: &[usize] = &[0usize, 43usize, 42usize];
const FN_116_GLOBALS: &[usize] = &[2usize];
const FN_116_CALLEES: &[usize] = &[0usize, 42usize, 300usize, 398usize, 288usize, 289usize, 301usize];
const FN_117_GLOBALS: &[usize] = &[2usize];
const FN_117_CALLEES: &[usize] = &[0usize, 288usize, 289usize, 301usize];
const FN_118_GLOBALS: &[usize] = &[2usize];
const FN_118_CALLEES: &[usize] = &[0usize, 75usize, 46usize, 294usize, 1usize];
const FN_119_GLOBALS: &[usize] = &[2usize];
const FN_119_CALLEES: &[usize] = &[0usize, 46usize];
const FN_120_GLOBALS: &[usize] = &[2usize];
const FN_120_CALLEES: &[usize] = &[0usize, 31usize, 302usize];
const FN_121_GLOBALS: &[usize] = &[2usize];
const FN_121_CALLEES: &[usize] = &[0usize, 2usize, 31usize, 302usize];
const FN_122_GLOBALS: &[usize] = &[2usize];
const FN_122_CALLEES: &[usize] = &[0usize, 48usize, 398usize, 31usize];
const FN_123_GLOBALS: &[usize] = &[2usize];
const FN_123_CALLEES: &[usize] = &[0usize, 49usize, 398usize, 2usize, 31usize];
const FN_124_GLOBALS: &[usize] = &[2usize];
const FN_124_CALLEES: &[usize] = &[0usize, 75usize, 290usize, 398usize, 1usize];
const FN_125_GLOBALS: &[usize] = &[2usize];
const FN_125_CALLEES: &[usize] = &[0usize, 2usize, 75usize, 290usize, 398usize];
const FN_126_GLOBALS: &[usize] = &[2usize];
const FN_126_CALLEES: &[usize] = &[0usize, 75usize, 290usize, 1usize, 2usize, 31usize];
const FN_127_GLOBALS: &[usize] = &[2usize];
const FN_127_CALLEES: &[usize] = &[0usize, 290usize];
const FN_128_GLOBALS: &[usize] = &[2usize];
const FN_128_CALLEES: &[usize] = &[0usize, 398usize, 10usize, 12usize, 301usize, 1usize, 2usize, 78usize, 401usize];
const FN_129_GLOBALS: &[usize] = &[2usize];
const FN_129_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 45usize];
const FN_130_GLOBALS: &[usize] = &[2usize];
const FN_130_CALLEES: &[usize] = &[0usize, 14usize, 75usize, 293usize, 18usize, 2usize, 1usize, 398usize, 294usize, 303usize, 401usize];
const FN_131_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 39usize, 43usize, 264usize];
const FN_131_CALLEES: &[usize] = &[0usize, 18usize, 398usize, 49usize, 1usize, 14usize, 2usize, 21usize, 401usize];
const FN_132_GLOBALS: &[usize] = &[2usize];
const FN_132_CALLEES: &[usize] = &[0usize, 75usize, 43usize, 44usize, 1usize];
const FN_133_GLOBALS: &[usize] = &[2usize];
const FN_133_CALLEES: &[usize] = &[0usize, 50usize, 398usize, 3usize, 45usize];
const FN_134_GLOBALS: &[usize] = &[2usize, 1126usize];
const FN_134_CALLEES: &[usize] = &[0usize, 0usize, 47usize, 398usize, 3usize, 45usize];
const FN_135_GLOBALS: &[usize] = &[2usize, 1128usize, 1127usize];
const FN_135_CALLEES: &[usize] = &[0usize, 398usize, 0usize, 47usize, 3usize, 45usize];
const FN_136_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_136_CALLEES: &[usize] = &[0usize, 398usize, 0usize, 75usize, 42usize, 15usize, 300usize, 2usize, 13usize, 1usize];
const FN_137_GLOBALS: &[usize] = &[2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 2usize, 47usize, 398usize, 45usize, 75usize, 290usize, 31usize, 42usize, 0usize, 300usize, 1usize, 288usize, 289usize, 301usize, 11usize, 18usize, 51usize, 4usize, 17usize, 14usize, 16usize];
const FN_138_GLOBALS: &[usize] = &[2usize, 267usize];
const FN_138_CALLEES: &[usize] = &[0usize, 21usize];
const FN_139_GLOBALS: &[usize] = &[2usize];
const FN_139_CALLEES: &[usize] = &[0usize, 398usize, 75usize, 290usize, 31usize];
const FN_140_GLOBALS: &[usize] = &[2usize, 11usize, 600usize, 604usize, 606usize, 608usize, 605usize, 607usize, 609usize];
const FN_140_CALLEES: &[usize] = &[0usize, 52usize, 398usize, 31usize, 1usize, 302usize, 23usize, 0usize, 0usize, 3usize, 45usize, 55usize, 51usize, 3usize, 284usize, 0usize];
const FN_141_GLOBALS: &[usize] = &[2usize];
const FN_141_CALLEES: &[usize] = &[0usize, 398usize, 2usize];
const FN_142_GLOBALS: &[usize] = &[2usize];
const FN_142_CALLEES: &[usize] = &[0usize, 2usize, 47usize, 398usize, 50usize, 31usize, 48usize, 296usize, 45usize, 52usize];
const FN_143_GLOBALS: &[usize] = &[2usize];
const FN_143_CALLEES: &[usize] = &[0usize, 10usize, 75usize, 1usize, 290usize, 401usize, 398usize, 3usize, 45usize, 1usize, 296usize, 45usize, 292usize, 288usize, 289usize];
const FN_144_GLOBALS: &[usize] = &[2usize];
const FN_144_CALLEES: &[usize] = &[0usize, 290usize];
const FN_145_GLOBALS: &[usize] = &[2usize, 1132usize, 1133usize, 1134usize, 1130usize, 1129usize];
const FN_145_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 75usize, 290usize, 2usize, 398usize, 3usize, 296usize, 3usize, 45usize, 0usize, 2usize, 31usize, 54usize, 0usize, 55usize, 288usize, 401usize];
const FN_146_GLOBALS: &[usize] = &[2usize];
const FN_146_CALLEES: &[usize] = &[0usize, 77usize, 2usize];
const FN_147_GLOBALS: &[usize] = &[2usize];
const FN_147_CALLEES: &[usize] = &[0usize, 1usize];
const FN_148_GLOBALS: &[usize] = &[2usize];
const FN_148_CALLEES: &[usize] = &[0usize, 2usize, 3usize, 1usize, 0usize, 398usize];
const FN_149_GLOBALS: &[usize] = &[2usize, 1134usize];
const FN_149_CALLEES: &[usize] = &[0usize, 77usize, 294usize, 398usize, 1usize];
const FN_150_GLOBALS: &[usize] = &[2usize, 1134usize];
const FN_150_CALLEES: &[usize] = &[0usize, 2usize, 14usize, 77usize, 294usize, 398usize, 3usize, 296usize, 45usize, 54usize, 4usize, 1usize, 401usize];
const FN_151_GLOBALS: &[usize] = &[2usize, 1132usize];
const FN_151_CALLEES: &[usize] = &[0usize, 4usize, 398usize, 45usize, 77usize, 294usize, 3usize, 1usize];
const FN_152_GLOBALS: &[usize] = &[2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 398usize, 2usize, 75usize, 290usize, 1usize, 31usize];
const FN_153_GLOBALS: &[usize] = &[2usize, 1132usize, 1133usize, 1129usize];
const FN_153_CALLEES: &[usize] = &[0usize, 8usize, 398usize, 77usize, 290usize, 4usize, 1usize, 2usize, 8usize, 56usize, 302usize];
const FN_154_GLOBALS: &[usize] = &[2usize, 1134usize];
const FN_154_CALLEES: &[usize] = &[0usize, 77usize, 2usize, 290usize, 8usize];
const FN_155_GLOBALS: &[usize] = &[2usize, 238usize, 239usize];
const FN_155_CALLEES: &[usize] = &[0usize, 77usize, 0usize, 1usize, 14usize, 2usize, 4usize, 401usize];
const FN_156_GLOBALS: &[usize] = &[2usize, 223usize, 224usize, 228usize, 37usize, 38usize];
const FN_156_CALLEES: &[usize] = &[0usize, 77usize, 21usize];
const FN_157_GLOBALS: &[usize] = &[2usize];
const FN_157_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 3usize, 45usize];
const FN_158_GLOBALS: &[usize] = &[2usize, 238usize, 239usize];
const FN_158_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 14usize, 2usize, 4usize, 401usize];
const FN_159_GLOBALS: &[usize] = &[2usize, 268usize];
const FN_159_CALLEES: &[usize] = &[0usize, 2usize, 77usize, 398usize, 283usize];
const FN_160_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_160_CALLEES: &[usize] = &[0usize, 8usize, 398usize, 77usize, 294usize, 56usize, 302usize];
const FN_161_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_161_CALLEES: &[usize] = &[0usize, 4usize, 398usize, 3usize, 45usize, 77usize, 294usize, 50usize, 51usize, 4usize, 2usize, 1usize, 296usize];
const FN_162_GLOBALS: &[usize] = &[2usize];
const FN_162_CALLEES: &[usize] = &[0usize, 288usize, 289usize];
const FN_163_GLOBALS: &[usize] = &[2usize];
const FN_163_CALLEES: &[usize] = &[0usize, 288usize, 289usize, 290usize];
const FN_164_GLOBALS: &[usize] = &[2usize];
const FN_164_CALLEES: &[usize] = &[0usize, 398usize];
const FN_165_GLOBALS: &[usize] = &[2usize];
const FN_165_CALLEES: &[usize] = &[0usize];
const FN_166_GLOBALS: &[usize] = &[2usize];
const FN_166_CALLEES: &[usize] = &[0usize, 9usize, 398usize, 304usize];
const FN_167_GLOBALS: &[usize] = &[2usize];
const FN_167_CALLEES: &[usize] = &[0usize, 10usize];
const FN_168_GLOBALS: &[usize] = &[2usize];
const FN_168_CALLEES: &[usize] = &[0usize, 16usize, 9usize, 0usize, 401usize];
const FN_169_GLOBALS: &[usize] = &[2usize, 313usize, 349usize];
const FN_169_CALLEES: &[usize] = &[0usize, 35usize, 21usize];
const FN_170_GLOBALS: &[usize] = &[2usize];
const FN_170_CALLEES: &[usize] = &[0usize, 288usize, 289usize, 290usize];
const FN_171_GLOBALS: &[usize] = &[2usize, 30usize, 26usize, 27usize];
const FN_171_CALLEES: &[usize] = &[0usize, 21usize];
const FN_172_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_172_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 1usize, 77usize, 21usize];
const FN_173_GLOBALS: &[usize] = &[2usize, 43usize, 31usize];
const FN_173_CALLEES: &[usize] = &[0usize, 77usize, 21usize, 1usize, 1usize, 11usize];
const FN_174_GLOBALS: &[usize] = &[2usize, 43usize, 8usize, 31usize, 32usize];
const FN_174_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 21usize, 1usize, 398usize, 2usize, 2usize, 32usize, 4usize, 401usize];
const FN_175_GLOBALS: &[usize] = &[2usize, 43usize, 31usize, 32usize];
const FN_175_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 21usize, 1usize, 2usize, 2usize, 32usize, 4usize, 401usize];
const FN_176_GLOBALS: &[usize] = &[2usize, 43usize, 31usize];
const FN_176_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 21usize, 1usize, 32usize, 2usize, 11usize, 398usize, 401usize];
const FN_177_GLOBALS: &[usize] = &[2usize];
const FN_177_CALLEES: &[usize] = &[0usize, 77usize, 1usize, 14usize, 4usize, 401usize];
const FN_178_GLOBALS: &[usize] = &[2usize];
const FN_178_CALLEES: &[usize] = &[0usize, 66usize, 14usize, 2usize, 1usize, 2usize, 401usize, 1usize, 32usize, 305usize, 398usize];
const FN_179_GLOBALS: &[usize] = &[2usize];
const FN_179_CALLEES: &[usize] = &[0usize, 41usize];
const FN_180_GLOBALS: &[usize] = &[2usize];
const FN_180_CALLEES: &[usize] = &[0usize];
const FN_181_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_181_CALLEES: &[usize] = &[0usize, 25usize, 402usize, 26usize, 398usize, 64usize];
const FN_182_GLOBALS: &[usize] = &[2usize];
const FN_182_CALLEES: &[usize] = &[0usize, 402usize];
const FN_183_GLOBALS: &[usize] = &[2usize, 32usize, 43usize, 31usize, 30usize];
const FN_183_CALLEES: &[usize] = &[0usize, 398usize, 1usize, 77usize, 21usize, 1usize, 63usize, 0usize, 0usize, 2usize];
const FN_184_GLOBALS: &[usize] = &[2usize];
const FN_184_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 45usize, 44usize, 52usize, 302usize];
const FN_185_GLOBALS: &[usize] = &[2usize];
const FN_185_CALLEES: &[usize] = &[0usize, 52usize, 398usize, 49usize, 3usize, 45usize, 3usize, 51usize];
const FN_186_GLOBALS: &[usize] = &[2usize, 89usize, 626usize, 71usize, 94usize, 625usize, 91usize, 51usize, 90usize, 72usize];
const FN_186_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 14usize, 2usize, 77usize, 75usize, 18usize, 401usize, 39usize, 4usize];
const FN_187_GLOBALS: &[usize] = &[2usize, 1072usize];
const FN_187_CALLEES: &[usize] = &[0usize, 77usize, 299usize];
const FN_188_GLOBALS: &[usize] = &[2usize, 341usize];
const FN_188_CALLEES: &[usize] = &[0usize, 77usize, 21usize, 398usize, 32usize];
const FN_189_GLOBALS: &[usize] = &[2usize, 1134usize];
const FN_189_CALLEES: &[usize] = &[0usize, 77usize, 294usize, 398usize, 3usize, 296usize, 45usize, 1usize];
const FN_190_GLOBALS: &[usize] = &[2usize, 1071usize, 600usize, 605usize, 604usize, 607usize, 606usize, 1072usize, 1073usize, 361usize, 341usize, 342usize];
const FN_190_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 45usize, 77usize, 302usize, 296usize, 50usize, 28usize, 283usize, 52usize, 27usize, 32usize];
const FN_191_GLOBALS: &[usize] = &[2usize];
const FN_191_CALLEES: &[usize] = &[0usize, 398usize, 51usize, 44usize, 2usize, 77usize, 297usize, 32usize, 302usize];
const FN_192_GLOBALS: &[usize] = &[2usize, 341usize, 342usize, 362usize, 363usize];
const FN_192_CALLEES: &[usize] = &[0usize, 2usize, 77usize, 398usize, 302usize, 283usize];
const FN_193_GLOBALS: &[usize] = &[2usize, 360usize, 71usize, 49usize, 57usize, 50usize, 73usize, 72usize];
const FN_193_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 14usize, 2usize, 77usize, 4usize, 401usize];
const FN_194_GLOBALS: &[usize] = &[2usize, 1145usize, 1129usize, 1133usize];
const FN_194_CALLEES: &[usize] = &[0usize, 12usize, 398usize, 45usize, 77usize, 294usize, 3usize, 64usize, 1usize, 14usize, 290usize, 401usize, 73usize, 65usize, 2usize, 44usize, 5usize];
const FN_195_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_195_CALLEES: &[usize] = &[0usize, 12usize, 398usize, 45usize, 77usize, 294usize, 3usize, 64usize, 2usize, 296usize, 290usize, 302usize, 1usize, 51usize, 44usize, 5usize];
const FN_196_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_196_CALLEES: &[usize] = &[0usize, 398usize, 296usize, 3usize, 45usize, 77usize, 294usize, 50usize, 52usize, 2usize, 0usize, 1usize];
const FN_197_GLOBALS: &[usize] = &[2usize];
const FN_197_CALLEES: &[usize] = &[0usize, 398usize, 44usize, 3usize, 45usize, 2usize, 77usize, 0usize, 32usize, 5usize];
const FN_198_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_198_CALLEES: &[usize] = &[0usize, 12usize, 398usize, 45usize, 77usize, 294usize, 3usize, 64usize, 2usize, 0usize, 6usize, 1usize];
const FN_199_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_199_CALLEES: &[usize] = &[0usize, 12usize, 398usize, 45usize, 77usize, 294usize, 3usize, 64usize, 2usize, 296usize, 290usize, 50usize, 51usize, 52usize, 0usize, 1usize, 6usize];
const FN_200_GLOBALS: &[usize] = &[2usize, 1129usize, 77usize];
const FN_200_CALLEES: &[usize] = &[0usize, 12usize, 398usize, 45usize, 77usize, 294usize, 3usize, 50usize, 52usize, 296usize, 0usize, 1usize, 4usize];
const FN_201_GLOBALS: &[usize] = &[2usize, 227usize, 77usize];
const FN_201_CALLEES: &[usize] = &[0usize, 398usize, 50usize, 52usize, 27usize, 283usize, 52usize, 296usize, 3usize, 45usize, 0usize, 28usize, 44usize, 2usize, 77usize, 302usize, 32usize, 5usize, 6usize];
const FN_202_GLOBALS: &[usize] = &[2usize, 1129usize, 1133usize];
const FN_202_CALLEES: &[usize] = &[0usize, 398usize, 77usize, 294usize, 296usize, 3usize, 45usize, 50usize, 64usize, 1usize, 14usize, 12usize, 290usize, 401usize, 73usize, 65usize, 0usize, 2usize, 2usize, 44usize, 297usize, 2usize, 2usize, 32usize, 5usize];
const FN_203_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_203_CALLEES: &[usize] = &[0usize, 77usize, 294usize, 398usize, 50usize, 64usize, 44usize, 5usize, 7usize];
const FN_204_GLOBALS: &[usize] = &[2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 398usize, 51usize, 44usize, 77usize, 297usize, 2usize, 302usize, 32usize, 5usize];
const FN_205_GLOBALS: &[usize] = &[2usize, 285usize, 292usize, 300usize, 297usize, 298usize, 299usize, 311usize, 350usize, 359usize];
const FN_205_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 302usize];
const FN_206_GLOBALS: &[usize] = &[2usize, 280usize, 281usize, 282usize, 283usize, 284usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 293usize, 294usize, 295usize, 296usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 312usize, 314usize, 346usize, 347usize, 348usize];
const FN_206_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 302usize];
const FN_207_GLOBALS: &[usize] = &[2usize, 313usize, 349usize];
const FN_207_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 302usize];
const FN_208_GLOBALS: &[usize] = &[2usize];
const FN_208_CALLEES: &[usize] = &[0usize, 302usize];
const FN_209_GLOBALS: &[usize] = &[2usize, 1071usize, 600usize, 605usize, 604usize, 607usize, 606usize, 609usize, 608usize, 596usize, 742usize, 1072usize, 1073usize, 196usize, 51usize, 881usize, 364usize, 365usize, 366usize, 361usize, 367usize, 341usize, 342usize, 362usize, 363usize];
const FN_209_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 45usize, 77usize, 302usize, 50usize, 66usize, 28usize, 283usize, 52usize, 27usize, 32usize];
const FN_210_GLOBALS: &[usize] = &[2usize, 1133usize];
const FN_210_CALLEES: &[usize] = &[0usize, 14usize, 12usize, 398usize, 3usize, 45usize, 77usize, 290usize, 401usize, 73usize, 65usize, 1usize, 0usize, 2usize];
const FN_211_GLOBALS: &[usize] = &[2usize, 1145usize, 1129usize];
const FN_211_CALLEES: &[usize] = &[0usize, 12usize, 398usize, 45usize, 77usize, 294usize, 3usize, 64usize, 1usize, 1usize, 44usize, 1usize];
const FN_212_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_212_CALLEES: &[usize] = &[0usize, 12usize, 398usize, 45usize, 77usize, 294usize, 3usize, 64usize, 0usize, 296usize, 290usize, 302usize, 1usize, 51usize, 44usize, 1usize];
const FN_213_GLOBALS: &[usize] = &[2usize];
const FN_213_CALLEES: &[usize] = &[0usize, 398usize, 44usize, 3usize, 45usize, 2usize, 77usize, 0usize, 32usize, 1usize];
const FN_214_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_214_CALLEES: &[usize] = &[0usize, 398usize, 296usize, 3usize, 45usize, 77usize, 290usize, 50usize, 51usize, 52usize, 2usize, 0usize, 1usize];
const FN_215_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_215_CALLEES: &[usize] = &[0usize, 12usize, 398usize, 45usize, 77usize, 294usize, 3usize, 64usize, 0usize, 0usize, 2usize, 1usize];
const FN_216_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_216_CALLEES: &[usize] = &[0usize, 12usize, 398usize, 45usize, 77usize, 294usize, 3usize, 64usize, 0usize, 0usize, 51usize, 2usize, 1usize];
const FN_217_GLOBALS: &[usize] = &[2usize, 1129usize, 77usize];
const FN_217_CALLEES: &[usize] = &[0usize, 12usize, 398usize, 45usize, 77usize, 294usize, 3usize, 50usize, 52usize, 296usize, 0usize, 1usize, 2usize];
const FN_218_GLOBALS: &[usize] = &[2usize, 227usize, 77usize];
const FN_218_CALLEES: &[usize] = &[0usize, 398usize, 50usize, 52usize, 27usize, 283usize, 52usize, 296usize, 3usize, 45usize, 0usize, 28usize, 44usize, 2usize, 77usize, 302usize, 32usize, 1usize, 2usize];
const FN_219_GLOBALS: &[usize] = &[2usize];
const FN_219_CALLEES: &[usize] = &[0usize, 398usize, 44usize, 77usize, 297usize, 296usize, 3usize, 45usize, 2usize, 51usize, 2usize, 32usize, 1usize];
const FN_220_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_220_CALLEES: &[usize] = &[0usize, 398usize, 77usize, 294usize, 296usize, 3usize, 45usize, 50usize, 64usize, 1usize, 1usize, 0usize, 4usize];
const FN_221_GLOBALS: &[usize] = &[2usize];
const FN_221_CALLEES: &[usize] = &[0usize, 290usize];
const FN_222_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_222_CALLEES: &[usize] = &[0usize, 398usize, 50usize, 3usize, 45usize, 2usize, 64usize, 1usize, 77usize, 290usize, 77usize, 1usize, 296usize, 44usize, 1usize, 4usize];
const FN_223_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_223_CALLEES: &[usize] = &[0usize, 77usize, 294usize, 2usize, 75usize, 290usize, 31usize, 398usize, 50usize, 1usize, 0usize, 9usize];
const FN_224_GLOBALS: &[usize] = &[2usize];
const FN_224_CALLEES: &[usize] = &[0usize, 398usize, 51usize, 44usize, 77usize, 297usize, 2usize, 302usize, 32usize, 1usize];
const FN_225_GLOBALS: &[usize] = &[2usize, 1146usize];
const FN_225_CALLEES: &[usize] = &[0usize, 66usize];
const FN_226_GLOBALS: &[usize] = &[2usize, 1147usize];
const FN_226_CALLEES: &[usize] = &[0usize, 66usize];
const FN_227_GLOBALS: &[usize] = &[2usize, 327usize, 292usize, 300usize, 297usize, 298usize, 299usize, 311usize, 350usize, 334usize, 335usize, 336usize, 337usize, 340usize, 353usize, 354usize, 355usize, 356usize, 359usize];
const FN_227_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 302usize];
const FN_228_GLOBALS: &[usize] = &[2usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 328usize, 329usize, 295usize, 296usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 331usize, 314usize, 346usize, 347usize, 348usize, 338usize, 339usize, 352usize, 357usize, 358usize];
const FN_228_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 302usize];
const FN_229_GLOBALS: &[usize] = &[2usize, 332usize, 333usize];
const FN_229_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 302usize];
const FN_230_GLOBALS: &[usize] = &[2usize];
const FN_230_CALLEES: &[usize] = &[0usize, 2usize, 77usize, 302usize, 398usize];
const FN_231_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 77usize, 294usize, 297usize, 290usize, 48usize];
const FN_232_GLOBALS: &[usize] = &[2usize, 1134usize, 1133usize];
const FN_232_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 1usize, 2usize, 77usize, 294usize, 290usize, 4usize];
const FN_233_GLOBALS: &[usize] = &[2usize, 1133usize, 1132usize, 1134usize];
const FN_233_CALLEES: &[usize] = &[0usize, 77usize, 290usize, 1usize, 13usize, 6usize, 398usize, 2usize, 294usize];
const FN_234_GLOBALS: &[usize] = &[2usize];
const FN_234_CALLEES: &[usize] = &[0usize, 302usize, 14usize, 398usize, 2usize, 401usize, 296usize, 3usize, 45usize, 283usize];
const FN_235_GLOBALS: &[usize] = &[2usize, 1134usize, 1129usize];
const FN_235_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 2usize, 401usize, 77usize, 290usize, 1usize, 294usize, 302usize, 50usize, 52usize, 49usize, 48usize, 6usize, 0usize, 7usize];
const FN_236_GLOBALS: &[usize] = &[2usize, 1134usize, 1129usize];
const FN_236_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 77usize, 290usize, 1usize, 13usize, 6usize, 302usize, 296usize, 45usize, 283usize, 2usize, 7usize, 48usize, 8usize, 3usize, 401usize];
const FN_237_GLOBALS: &[usize] = &[2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 2usize, 77usize, 302usize, 398usize];
const FN_238_GLOBALS: &[usize] = &[2usize];
const FN_238_CALLEES: &[usize] = &[0usize, 66usize, 398usize, 302usize];
const FN_239_GLOBALS: &[usize] = &[2usize];
const FN_239_CALLEES: &[usize] = &[0usize, 0usize, 2usize, 398usize, 3usize, 3usize, 45usize];
const FN_240_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_240_CALLEES: &[usize] = &[0usize, 77usize, 294usize, 398usize, 297usize, 1usize, 290usize, 50usize, 52usize, 49usize];
const FN_241_GLOBALS: &[usize] = &[2usize, 1133usize, 1129usize];
const FN_241_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 50usize, 2usize, 1usize, 64usize, 290usize, 2usize, 52usize, 75usize, 31usize, 0usize];
const FN_242_GLOBALS: &[usize] = &[2usize, 1134usize, 1133usize, 1132usize, 1129usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 77usize, 290usize, 0usize];
const FN_243_GLOBALS: &[usize] = &[2usize, 1134usize, 1129usize];
const FN_243_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 290usize, 294usize, 1usize, 4usize, 398usize, 302usize, 51usize, 2usize, 0usize, 401usize];
const FN_244_GLOBALS: &[usize] = &[2usize, 1134usize, 1133usize];
const FN_244_CALLEES: &[usize] = &[0usize, 9usize, 398usize, 1usize, 2usize, 77usize, 294usize, 290usize, 2usize, 72usize, 3usize, 296usize, 45usize];
const FN_245_GLOBALS: &[usize] = &[2usize, 1133usize, 1132usize, 1134usize];
const FN_245_CALLEES: &[usize] = &[0usize, 77usize, 290usize, 1usize, 13usize, 8usize, 398usize, 2usize, 294usize];
const FN_246_GLOBALS: &[usize] = &[2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 302usize, 14usize, 398usize, 2usize, 401usize, 296usize, 45usize, 3usize, 283usize];
const FN_247_GLOBALS: &[usize] = &[2usize, 1134usize, 1129usize];
const FN_247_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 14usize, 2usize, 401usize, 77usize, 290usize, 294usize, 1usize, 4usize, 48usize, 8usize, 0usize, 9usize];
const FN_248_GLOBALS: &[usize] = &[2usize, 1134usize, 1129usize];
const FN_248_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 77usize, 290usize, 1usize, 13usize, 8usize, 66usize, 296usize, 45usize, 283usize, 2usize, 9usize, 48usize, 10usize, 3usize, 401usize];
const FN_249_GLOBALS: &[usize] = &[2usize];
const FN_249_CALLEES: &[usize] = &[0usize, 398usize];
const FN_250_GLOBALS: &[usize] = &[2usize];
const FN_250_CALLEES: &[usize] = &[0usize, 398usize, 304usize];
const FN_251_GLOBALS: &[usize] = &[2usize];
const FN_251_CALLEES: &[usize] = &[0usize, 398usize];
const FN_252_GLOBALS: &[usize] = &[2usize, 279usize];
const FN_252_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 2usize, 4usize, 401usize];
const FN_253_GLOBALS: &[usize] = &[2usize];
const FN_253_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 294usize, 3usize, 45usize];
const FN_254_GLOBALS: &[usize] = &[2usize];
const FN_254_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 290usize, 12usize, 8usize, 77usize, 3usize, 45usize];
const FN_255_GLOBALS: &[usize] = &[2usize];
const FN_255_CALLEES: &[usize] = &[0usize, 5usize, 306usize, 290usize, 398usize, 296usize, 3usize, 45usize];
const FN_256_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_256_CALLEES: &[usize] = &[0usize, 4usize, 398usize, 296usize, 3usize, 45usize, 77usize, 294usize, 31usize, 302usize, 0usize, 51usize, 0usize, 28usize, 1usize];
const FN_257_GLOBALS: &[usize] = &[2usize];
const FN_257_CALLEES: &[usize] = &[0usize, 398usize];
const FN_258_GLOBALS: &[usize] = &[2usize];
const FN_258_CALLEES: &[usize] = &[0usize, 398usize, 304usize];
const FN_259_GLOBALS: &[usize] = &[2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 398usize];
const FN_260_GLOBALS: &[usize] = &[2usize];
const FN_260_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 294usize, 3usize, 45usize];
const FN_261_GLOBALS: &[usize] = &[2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 290usize, 13usize, 8usize, 77usize, 3usize, 45usize];
const FN_262_GLOBALS: &[usize] = &[2usize];
const FN_262_CALLEES: &[usize] = &[0usize, 14usize, 1usize, 398usize, 290usize, 13usize, 2usize, 2usize, 401usize];
const FN_263_GLOBALS: &[usize] = &[2usize];
const FN_263_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 0usize, 70usize, 398usize];
const FN_264_GLOBALS: &[usize] = &[2usize, 1133usize];
const FN_264_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 4usize, 77usize, 290usize, 1usize, 13usize, 401usize, 2usize, 2usize];
const FN_265_GLOBALS: &[usize] = &[2usize];
const FN_265_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 45usize, 2usize, 283usize, 14usize, 4usize, 2usize, 77usize, 3usize, 1usize, 1usize, 58usize, 401usize];
const FN_266_GLOBALS: &[usize] = &[2usize];
const FN_266_CALLEES: &[usize] = &[0usize, 0usize, 398usize, 57usize];
const FN_267_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_267_CALLEES: &[usize] = &[0usize, 77usize, 290usize, 398usize, 302usize, 1usize, 48usize, 296usize, 3usize, 45usize, 2usize, 0usize, 8usize, 2usize, 1usize];
const FN_268_GLOBALS: &[usize] = &[2usize, 275usize];
const FN_268_CALLEES: &[usize] = &[0usize, 398usize, 1usize, 14usize, 2usize, 5usize, 294usize, 2usize, 4usize, 1usize, 17usize, 2usize, 70usize, 290usize, 401usize, 57usize];
const FN_269_GLOBALS: &[usize] = &[2usize, 275usize];
const FN_269_CALLEES: &[usize] = &[0usize, 17usize, 398usize, 1usize, 70usize, 304usize, 2usize, 14usize, 2usize, 5usize, 306usize, 4usize, 1usize, 290usize, 1usize, 294usize, 296usize, 3usize, 45usize, 13usize, 1usize, 401usize, 57usize];
const FN_270_GLOBALS: &[usize] = &[2usize];
const FN_270_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 398usize, 1usize, 70usize, 2usize, 2usize, 77usize, 1usize, 0usize, 0usize, 0usize];
const FN_271_GLOBALS: &[usize] = &[2usize, 269usize];
const FN_271_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 398usize, 1usize, 70usize, 2usize, 2usize, 77usize, 1usize, 0usize, 0usize, 283usize, 59usize, 0usize, 0usize];
const FN_272_GLOBALS: &[usize] = &[2usize, 270usize];
const FN_272_CALLEES: &[usize] = &[0usize, 0usize, 398usize, 5usize, 2usize, 77usize, 17usize, 1usize, 70usize, 2usize, 1usize, 283usize, 28usize, 0usize, 0usize, 59usize, 0usize, 0usize];
const FN_273_GLOBALS: &[usize] = &[2usize, 273usize, 77usize, 236usize, 267usize, 237usize];
const FN_273_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 0usize, 17usize, 0usize, 70usize, 0usize, 1usize, 0usize, 1usize, 283usize, 77usize, 3usize, 45usize, 2usize, 8usize, 1usize, 0usize, 14usize, 2usize, 4usize, 401usize];
const FN_274_GLOBALS: &[usize] = &[2usize, 1129usize, 223usize, 77usize, 224usize];
const FN_274_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 77usize, 290usize, 48usize, 3usize, 45usize, 0usize, 4usize, 2usize, 1usize, 283usize, 28usize, 0usize, 1usize, 17usize, 0usize, 70usize, 296usize, 0usize];
const FN_275_GLOBALS: &[usize] = &[2usize, 1129usize, 226usize];
const FN_275_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 77usize, 290usize, 48usize, 3usize, 45usize, 0usize, 6usize, 2usize, 1usize, 283usize, 28usize, 0usize, 1usize, 17usize, 0usize, 70usize, 0usize];
const FN_276_GLOBALS: &[usize] = &[2usize];
const FN_276_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 2usize];
const FN_277_GLOBALS: &[usize] = &[2usize, 345usize, 309usize, 310usize];
const FN_277_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 398usize, 1usize, 70usize, 45usize, 3usize, 2usize, 1usize, 302usize, 283usize];
const FN_278_GLOBALS: &[usize] = &[2usize, 240usize, 73usize, 241usize, 1129usize, 244usize, 245usize];
const FN_278_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 296usize, 3usize, 45usize, 1usize, 0usize, 1usize, 14usize, 2usize, 2usize, 4usize, 77usize, 401usize, 294usize, 51usize, 50usize, 52usize, 27usize, 0usize, 28usize];
const FN_279_GLOBALS: &[usize] = &[2usize, 315usize, 316usize];
const FN_279_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 398usize, 1usize, 70usize, 2usize, 0usize, 13usize, 302usize, 1usize, 283usize];
const FN_280_GLOBALS: &[usize] = &[2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 4usize, 0usize, 5usize];
const FN_281_GLOBALS: &[usize] = &[2usize, 1129usize, 343usize, 344usize, 227usize];
const FN_281_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 2usize, 296usize, 3usize, 45usize, 77usize, 290usize, 302usize, 72usize, 1usize, 1usize, 0usize, 14usize, 2usize, 4usize, 401usize, 50usize, 52usize, 283usize, 27usize, 52usize, 0usize, 28usize];
const FN_282_GLOBALS: &[usize] = &[2usize, 236usize, 237usize];
const FN_282_CALLEES: &[usize] = &[0usize, 52usize, 398usize, 1usize, 53usize, 296usize, 3usize, 45usize, 2usize, 8usize, 0usize, 0usize, 1usize, 14usize, 2usize, 27usize, 4usize, 401usize];
const FN_283_GLOBALS: &[usize] = &[2usize, 343usize, 344usize, 236usize, 237usize];
const FN_283_CALLEES: &[usize] = &[0usize, 3usize, 398usize, 8usize, 3usize, 45usize, 1usize, 0usize, 1usize, 14usize, 2usize, 4usize, 401usize, 64usize, 2usize, 48usize, 296usize, 52usize, 50usize, 0usize, 7usize, 0usize, 67usize, 1usize, 0usize, 28usize];
const FN_284_GLOBALS: &[usize] = &[2usize, 1130usize, 1132usize, 1133usize, 271usize, 272usize, 275usize, 274usize];
const FN_284_CALLEES: &[usize] = &[0usize, 4usize, 398usize, 77usize, 1usize, 13usize, 290usize, 29usize, 296usize, 3usize, 45usize, 302usize, 19usize, 2usize, 3usize, 4usize, 3usize, 6usize, 74usize, 1usize, 0usize, 283usize, 75usize, 76usize, 7usize];
const FN_285_GLOBALS: &[usize] = &[2usize, 1129usize, 1132usize, 1133usize, 233usize, 1134usize, 234usize, 77usize, 274usize, 235usize];
const FN_285_CALLEES: &[usize] = &[0usize, 77usize, 1usize, 290usize, 398usize, 3usize, 45usize, 14usize, 4usize, 3usize, 294usize, 297usize, 2usize, 2usize, 4usize, 302usize, 296usize, 401usize];
const FN_286_GLOBALS: &[usize] = &[2usize, 1134usize, 1129usize, 238usize, 239usize];
const FN_286_CALLEES: &[usize] = &[0usize, 14usize, 1usize, 77usize, 398usize, 3usize, 45usize, 290usize, 4usize, 4usize, 3usize, 302usize, 1usize, 2usize, 283usize, 296usize, 1usize, 401usize];
const FN_287_GLOBALS: &[usize] = &[2usize, 1134usize, 1133usize, 230usize, 228usize, 231usize, 232usize, 229usize];
const FN_287_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 2usize, 77usize, 1usize, 14usize, 294usize, 290usize, 4usize, 2usize, 4usize, 28usize, 71usize, 304usize, 2usize, 1usize, 1usize, 401usize, 19usize, 38usize];
const FN_288_GLOBALS: &[usize] = &[2usize, 1129usize, 220usize, 1133usize, 222usize, 77usize, 221usize];
const FN_288_CALLEES: &[usize] = &[0usize, 77usize, 1usize, 398usize, 3usize, 45usize, 294usize, 51usize, 3usize, 14usize, 4usize, 2usize, 70usize, 4usize, 290usize, 296usize, 302usize, 50usize, 52usize, 27usize, 0usize, 28usize, 8usize, 1usize, 401usize];
const FN_289_GLOBALS: &[usize] = &[2usize, 1129usize, 1133usize, 1132usize, 242usize, 243usize];
const FN_289_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 3usize, 45usize, 77usize, 294usize, 51usize, 1usize, 14usize, 8usize, 4usize, 290usize, 296usize, 2usize, 4usize, 1usize, 3usize, 401usize, 2usize, 19usize, 38usize, 28usize];
const FN_290_GLOBALS: &[usize] = &[2usize, 1129usize, 224usize];
const FN_290_CALLEES: &[usize] = &[0usize, 1usize, 77usize, 290usize, 398usize, 48usize, 296usize, 3usize, 45usize, 302usize, 4usize, 2usize, 1usize, 14usize, 4usize, 2usize, 38usize, 28usize, 401usize];
const FN_291_GLOBALS: &[usize] = &[2usize, 1129usize, 225usize];
const FN_291_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 3usize, 45usize, 77usize, 294usize, 302usize, 50usize, 52usize, 49usize, 296usize, 52usize, 0usize, 48usize, 0usize, 4usize, 2usize, 1usize, 14usize, 4usize, 2usize, 38usize, 28usize, 401usize];
const FN_292_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_292_CALLEES: &[usize] = &[0usize, 77usize, 294usize, 398usize, 3usize, 45usize, 302usize, 0usize, 296usize, 0usize, 1usize, 48usize, 0usize];
const FN_293_GLOBALS: &[usize] = &[2usize, 77usize, 1129usize, 219usize, 217usize, 218usize];
const FN_293_CALLEES: &[usize] = &[0usize, 2usize, 4usize, 398usize, 14usize, 4usize, 77usize, 290usize, 302usize, 296usize, 3usize, 45usize, 1usize, 294usize, 4usize, 46usize, 1usize, 70usize, 283usize, 14usize, 401usize, 5usize, 0usize, 2usize];
const FN_294_GLOBALS: &[usize] = &[2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 56usize, 398usize, 83usize];
const FN_295_GLOBALS: &[usize] = &[2usize, 346usize, 347usize, 348usize, 349usize, 350usize, 333usize];
const FN_295_CALLEES: &[usize] = &[0usize, 21usize];
const FN_296_GLOBALS: &[usize] = &[2usize];
const FN_296_CALLEES: &[usize] = &[0usize, 288usize, 289usize];
const FN_297_GLOBALS: &[usize] = &[2usize];
const FN_297_CALLEES: &[usize] = &[0usize, 10usize, 86usize, 1usize, 401usize];
const FN_298_GLOBALS: &[usize] = &[2usize];
const FN_298_CALLEES: &[usize] = &[0usize, 398usize];
const FN_299_GLOBALS: &[usize] = &[2usize];
const FN_299_CALLEES: &[usize] = &[0usize, 398usize];
const FN_300_GLOBALS: &[usize] = &[2usize];
const FN_300_CALLEES: &[usize] = &[0usize, 0usize];
const FN_301_GLOBALS: &[usize] = &[2usize];
const FN_301_CALLEES: &[usize] = &[0usize];
const FN_302_GLOBALS: &[usize] = &[2usize];
const FN_302_CALLEES: &[usize] = &[0usize, 398usize];
const FN_303_GLOBALS: &[usize] = &[2usize];
const FN_303_CALLEES: &[usize] = &[0usize, 4usize];
const FN_304_GLOBALS: &[usize] = &[2usize];
const FN_304_CALLEES: &[usize] = &[0usize, 398usize];
const FN_305_GLOBALS: &[usize] = &[2usize];
const FN_305_CALLEES: &[usize] = &[0usize, 398usize];
const FN_306_GLOBALS: &[usize] = &[2usize];
const FN_306_CALLEES: &[usize] = &[0usize, 398usize];
const FN_307_GLOBALS: &[usize] = &[2usize, 1148usize, 4usize];
const FN_307_CALLEES: &[usize] = &[0usize, 88usize, 398usize];
const FN_308_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_308_CALLEES: &[usize] = &[0usize, 90usize, 398usize, 89usize];
const FN_309_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_309_CALLEES: &[usize] = &[0usize, 398usize];
const FN_310_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_310_CALLEES: &[usize] = &[0usize, 96usize, 398usize, 17usize];
const FN_311_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_311_CALLEES: &[usize] = &[0usize, 398usize];
const FN_312_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_312_CALLEES: &[usize] = &[0usize, 11usize, 398usize];
const FN_313_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_313_CALLEES: &[usize] = &[0usize, 12usize, 398usize];
const FN_314_GLOBALS: &[usize] = &[2usize];
const FN_314_CALLEES: &[usize] = &[0usize, 307usize];
const FN_315_GLOBALS: &[usize] = &[2usize];
const FN_315_CALLEES: &[usize] = &[0usize, 307usize];
const FN_316_GLOBALS: &[usize] = &[2usize];
const FN_316_CALLEES: &[usize] = &[0usize];
const FN_317_GLOBALS: &[usize] = &[2usize];
const FN_317_CALLEES: &[usize] = &[0usize, 73usize];
const FN_318_GLOBALS: &[usize] = &[2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 73usize];
const FN_319_GLOBALS: &[usize] = &[2usize];
const FN_319_CALLEES: &[usize] = &[0usize, 73usize];
const FN_320_GLOBALS: &[usize] = &[2usize];
const FN_320_CALLEES: &[usize] = &[0usize, 89usize, 6usize, 88usize];
const FN_321_GLOBALS: &[usize] = &[2usize];
const FN_321_CALLEES: &[usize] = &[0usize, 89usize, 7usize, 88usize];
const FN_322_GLOBALS: &[usize] = &[2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 89usize, 8usize, 88usize];
const FN_323_GLOBALS: &[usize] = &[2usize, 1148usize];
const FN_323_CALLEES: &[usize] = &[0usize, 78usize];
const FN_324_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_324_CALLEES: &[usize] = &[0usize, 90usize, 89usize, 7usize];
const FN_325_GLOBALS: &[usize] = &[2usize, 1151usize, 1148usize, 4usize];
const FN_325_CALLEES: &[usize] = &[0usize, 307usize, 398usize, 101usize];
const FN_326_GLOBALS: &[usize] = &[2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 77usize];
const FN_327_GLOBALS: &[usize] = &[2usize];
const FN_327_CALLEES: &[usize] = &[0usize, 78usize];
const FN_328_GLOBALS: &[usize] = &[2usize, 1148usize];
const FN_328_CALLEES: &[usize] = &[0usize, 307usize, 102usize, 11usize, 8usize, 90usize, 0usize, 3usize];
const FN_329_GLOBALS: &[usize] = &[2usize, 1148usize, 1151usize, 1150usize];
const FN_329_CALLEES: &[usize] = &[0usize, 307usize];
const FN_330_GLOBALS: &[usize] = &[2usize, 1148usize, 4usize];
const FN_330_CALLEES: &[usize] = &[0usize, 80usize, 77usize, 398usize];
const FN_331_GLOBALS: &[usize] = &[2usize, 1148usize, 4usize];
const FN_331_CALLEES: &[usize] = &[0usize, 81usize, 78usize, 398usize];
const FN_332_GLOBALS: &[usize] = &[2usize, 1148usize, 4usize];
const FN_332_CALLEES: &[usize] = &[0usize, 82usize, 79usize, 398usize];
const FN_333_GLOBALS: &[usize] = &[2usize, 1148usize, 5usize, 1151usize, 1150usize, 4usize];
const FN_333_CALLEES: &[usize] = &[0usize, 307usize, 398usize, 102usize, 26usize, 88usize, 90usize, 101usize];
const FN_334_GLOBALS: &[usize] = &[2usize, 1148usize, 5usize, 1151usize, 1150usize];
const FN_334_CALLEES: &[usize] = &[0usize, 307usize, 398usize, 102usize, 26usize, 88usize, 90usize, 101usize];
const FN_335_GLOBALS: &[usize] = &[2usize];
const FN_335_CALLEES: &[usize] = &[0usize, 88usize, 90usize, 398usize, 77usize, 78usize];
const FN_336_GLOBALS: &[usize] = &[2usize];
const FN_336_CALLEES: &[usize] = &[0usize, 398usize];
const FN_337_GLOBALS: &[usize] = &[2usize];
const FN_337_CALLEES: &[usize] = &[0usize, 398usize];
const FN_338_GLOBALS: &[usize] = &[2usize];
const FN_338_CALLEES: &[usize] = &[0usize, 398usize];
const FN_339_GLOBALS: &[usize] = &[2usize];
const FN_339_CALLEES: &[usize] = &[0usize, 398usize];
const FN_340_GLOBALS: &[usize] = &[2usize, 1148usize, 4usize];
const FN_340_CALLEES: &[usize] = &[0usize, 398usize, 89usize, 19usize, 88usize];
const FN_341_GLOBALS: &[usize] = &[2usize, 1148usize, 4usize];
const FN_341_CALLEES: &[usize] = &[0usize, 398usize, 0usize, 285usize, 1usize, 2usize];
const FN_342_GLOBALS: &[usize] = &[2usize];
const FN_342_CALLEES: &[usize] = &[0usize, 89usize, 10usize];
const FN_343_GLOBALS: &[usize] = &[2usize];
const FN_343_CALLEES: &[usize] = &[0usize, 89usize, 11usize];
const FN_344_GLOBALS: &[usize] = &[2usize];
const FN_344_CALLEES: &[usize] = &[0usize, 89usize, 12usize];
const FN_345_GLOBALS: &[usize] = &[2usize, 1151usize];
const FN_345_CALLEES: &[usize] = &[0usize, 307usize];
const FN_346_GLOBALS: &[usize] = &[2usize];
const FN_346_CALLEES: &[usize] = &[0usize, 103usize];
const FN_347_GLOBALS: &[usize] = &[2usize];
const FN_347_CALLEES: &[usize] = &[0usize, 84usize];
const FN_348_GLOBALS: &[usize] = &[2usize];
const FN_348_CALLEES: &[usize] = &[0usize, 85usize];
const FN_349_GLOBALS: &[usize] = &[2usize];
const FN_349_CALLEES: &[usize] = &[0usize, 86usize];
const FN_350_GLOBALS: &[usize] = &[2usize];
const FN_350_CALLEES: &[usize] = &[0usize, 87usize];
const FN_351_GLOBALS: &[usize] = &[2usize];
const FN_351_CALLEES: &[usize] = &[0usize, 83usize, 88usize];
const FN_352_GLOBALS: &[usize] = &[2usize];
const FN_352_CALLEES: &[usize] = &[0usize, 88usize];
const FN_353_GLOBALS: &[usize] = &[2usize];
const FN_353_CALLEES: &[usize] = &[0usize, 89usize];
const FN_354_GLOBALS: &[usize] = &[2usize];
const FN_354_CALLEES: &[usize] = &[0usize, 93usize];
const FN_355_GLOBALS: &[usize] = &[2usize];
const FN_355_CALLEES: &[usize] = &[0usize, 94usize];
const FN_356_GLOBALS: &[usize] = &[2usize];
const FN_356_CALLEES: &[usize] = &[0usize, 2usize, 79usize, 33usize];
const FN_357_GLOBALS: &[usize] = &[2usize, 1153usize];
const FN_357_CALLEES: &[usize] = &[0usize, 110usize, 398usize];
const FN_358_GLOBALS: &[usize] = &[2usize];
const FN_358_CALLEES: &[usize] = &[0usize];
const FN_359_GLOBALS: &[usize] = &[2usize, 1153usize];
const FN_359_CALLEES: &[usize] = &[0usize, 11usize, 0usize, 398usize];
const FN_360_GLOBALS: &[usize] = &[2usize, 1153usize];
const FN_360_CALLEES: &[usize] = &[0usize, 398usize];
const FN_361_GLOBALS: &[usize] = &[2usize];
const FN_361_CALLEES: &[usize] = &[0usize, 112usize];
const FN_362_GLOBALS: &[usize] = &[2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 11usize, 0usize, 398usize, 104usize];
const FN_363_GLOBALS: &[usize] = &[2usize];
const FN_363_CALLEES: &[usize] = &[0usize, 102usize, 114usize, 90usize, 104usize];
const FN_364_GLOBALS: &[usize] = &[2usize];
const FN_364_CALLEES: &[usize] = &[0usize, 6usize, 104usize, 1usize];
const FN_365_GLOBALS: &[usize] = &[2usize];
const FN_365_CALLEES: &[usize] = &[0usize, 7usize];
const FN_366_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_366_CALLEES: &[usize] = &[0usize, 398usize, 79usize, 1usize, 0usize];
const FN_367_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_367_CALLEES: &[usize] = &[0usize, 398usize, 117usize];
const FN_368_GLOBALS: &[usize] = &[2usize, 1148usize, 4usize, 1151usize];
const FN_368_CALLEES: &[usize] = &[0usize, 117usize, 398usize, 0usize, 284usize, 94usize, 103usize];
const FN_369_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_369_CALLEES: &[usize] = &[0usize, 118usize, 398usize, 3usize];
const FN_370_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_370_CALLEES: &[usize] = &[0usize, 118usize, 398usize, 4usize];
const FN_371_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_371_CALLEES: &[usize] = &[0usize, 118usize, 398usize, 5usize];
const FN_372_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_372_CALLEES: &[usize] = &[0usize, 119usize, 398usize, 96usize];
const FN_373_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_373_CALLEES: &[usize] = &[0usize, 119usize, 398usize, 97usize];
const FN_374_GLOBALS: &[usize] = &[2usize];
const FN_374_CALLEES: &[usize] = &[0usize, 1usize, 15usize, 76usize, 1usize, 11usize, 0usize, 0usize, 3usize, 401usize, 104usize];
const FN_375_GLOBALS: &[usize] = &[2usize];
const FN_375_CALLEES: &[usize] = &[0usize, 2usize, 79usize];
const FN_376_GLOBALS: &[usize] = &[2usize];
const FN_376_CALLEES: &[usize] = &[0usize, 106usize, 403usize];
const FN_377_GLOBALS: &[usize] = &[2usize];
const FN_377_CALLEES: &[usize] = &[0usize, 308usize];
const FN_378_GLOBALS: &[usize] = &[2usize];
const FN_378_CALLEES: &[usize] = &[0usize, 308usize];
const FN_379_GLOBALS: &[usize] = &[2usize];
const FN_379_CALLEES: &[usize] = &[0usize, 107usize];
const FN_380_GLOBALS: &[usize] = &[2usize];
const FN_380_CALLEES: &[usize] = &[0usize, 107usize];
const FN_381_GLOBALS: &[usize] = &[2usize];
const FN_381_CALLEES: &[usize] = &[0usize, 107usize];
const FN_382_GLOBALS: &[usize] = &[2usize];
const FN_382_CALLEES: &[usize] = &[0usize, 107usize];
const FN_383_GLOBALS: &[usize] = &[2usize, 1153usize];
const FN_383_CALLEES: &[usize] = &[0usize, 111usize, 398usize];
const FN_384_GLOBALS: &[usize] = &[2usize];
const FN_384_CALLEES: &[usize] = &[0usize, 398usize];
const FN_385_GLOBALS: &[usize] = &[2usize];
const FN_385_CALLEES: &[usize] = &[0usize, 1usize, 15usize, 79usize, 11usize, 3usize, 0usize, 401usize];
const FN_386_GLOBALS: &[usize] = &[2usize];
const FN_386_CALLEES: &[usize] = &[0usize, 15usize, 79usize, 1usize, 2usize, 11usize, 3usize, 401usize, 110usize];
const FN_387_GLOBALS: &[usize] = &[2usize];
const FN_387_CALLEES: &[usize] = &[0usize, 398usize, 1usize, 80usize, 79usize, 76usize, 0usize, 11usize, 0usize, 0usize, 401usize, 110usize];
const FN_388_GLOBALS: &[usize] = &[2usize, 1153usize];
const FN_388_CALLEES: &[usize] = &[0usize, 114usize, 104usize, 106usize, 115usize];
const FN_389_GLOBALS: &[usize] = &[2usize];
const FN_389_CALLEES: &[usize] = &[0usize, 125usize, 117usize];
const FN_390_GLOBALS: &[usize] = &[2usize];
const FN_390_CALLEES: &[usize] = &[0usize, 116usize, 104usize];
const FN_391_GLOBALS: &[usize] = &[2usize];
const FN_391_CALLEES: &[usize] = &[0usize, 76usize, 2usize, 79usize];
const FN_392_GLOBALS: &[usize] = &[2usize];
const FN_392_CALLEES: &[usize] = &[0usize, 106usize, 398usize, 79usize, 80usize, 2usize, 1usize, 11usize, 0usize, 401usize, 110usize, 1usize, 285usize, 0usize, 0usize, 310usize, 76usize, 303usize, 120usize];
const FN_393_GLOBALS: &[usize] = &[2usize, 1153usize, 5usize];
const FN_393_CALLEES: &[usize] = &[0usize, 111usize, 398usize, 121usize, 104usize];
const FN_394_GLOBALS: &[usize] = &[2usize, 1153usize, 5usize];
const FN_394_CALLEES: &[usize] = &[0usize, 111usize, 398usize, 121usize, 104usize];
const FN_395_GLOBALS: &[usize] = &[2usize];
const FN_395_CALLEES: &[usize] = &[0usize, 123usize, 126usize, 117usize, 398usize];
const FN_396_GLOBALS: &[usize] = &[2usize];
const FN_396_CALLEES: &[usize] = &[0usize, 121usize, 104usize];
const FN_397_GLOBALS: &[usize] = &[2usize];
const FN_397_CALLEES: &[usize] = &[0usize];
const FN_398_GLOBALS: &[usize] = &[2usize];
const FN_398_CALLEES: &[usize] = &[0usize];
const FN_399_GLOBALS: &[usize] = &[2usize];
const FN_399_CALLEES: &[usize] = &[0usize];
const FN_400_GLOBALS: &[usize] = &[2usize];
const FN_400_CALLEES: &[usize] = &[0usize];
const FN_401_GLOBALS: &[usize] = &[2usize];
const FN_401_CALLEES: &[usize] = &[0usize, 111usize];
const FN_402_GLOBALS: &[usize] = &[2usize];
const FN_402_CALLEES: &[usize] = &[0usize, 122usize];
const FN_403_GLOBALS: &[usize] = &[2usize];
const FN_403_CALLEES: &[usize] = &[0usize, 123usize];
const FN_404_GLOBALS: &[usize] = &[2usize];
const FN_404_CALLEES: &[usize] = &[0usize, 123usize];
const FN_405_GLOBALS: &[usize] = &[2usize];
const FN_405_CALLEES: &[usize] = &[0usize, 124usize];
const FN_406_GLOBALS: &[usize] = &[2usize, 62usize, 596usize];
const FN_406_CALLEES: &[usize] = &[0usize, 49usize, 398usize, 3usize, 296usize, 45usize, 14usize, 77usize, 1usize, 2usize, 10usize, 12usize, 1usize, 401usize, 18usize, 50usize, 51usize, 23usize, 0usize, 4usize, 52usize];
const FN_407_GLOBALS: &[usize] = &[2usize, 22usize, 596usize, 26usize, 23usize, 25usize];
const FN_407_CALLEES: &[usize] = &[0usize, 398usize, 2usize, 79usize, 0usize, 1usize, 14usize, 2usize, 11usize, 310usize, 285usize, 303usize, 21usize, 286usize, 16usize, 401usize];
const FN_408_GLOBALS: &[usize] = &[2usize, 1153usize];
const FN_408_CALLEES: &[usize] = &[0usize, 398usize, 50usize, 3usize, 45usize, 75usize, 290usize, 31usize, 112usize, 42usize, 119usize, 300usize, 113usize, 117usize, 1usize, 134usize];
const FN_409_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_409_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 75usize, 55usize, 290usize, 1usize, 3usize, 45usize, 288usize, 31usize, 0usize];
const FN_410_GLOBALS: &[usize] = &[2usize, 1132usize, 1133usize, 1134usize, 1131usize, 1130usize];
const FN_410_CALLEES: &[usize] = &[0usize, 2usize, 1usize, 14usize, 75usize, 290usize, 2usize, 398usize, 3usize, 296usize, 3usize, 45usize, 0usize, 2usize, 31usize, 54usize, 0usize, 18usize, 1usize, 401usize];
const FN_411_GLOBALS: &[usize] = &[2usize];
const FN_411_CALLEES: &[usize] = &[0usize, 14usize, 1usize, 398usize, 290usize, 12usize, 4usize, 2usize, 401usize];
const FN_412_GLOBALS: &[usize] = &[2usize];
const FN_412_CALLEES: &[usize] = &[0usize, 0usize, 15usize, 3usize, 69usize, 398usize];
const FN_413_GLOBALS: &[usize] = &[2usize, 1133usize];
const FN_413_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 4usize, 77usize, 290usize, 1usize, 12usize, 401usize, 4usize, 2usize];
const FN_414_GLOBALS: &[usize] = &[2usize];
const FN_414_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 45usize, 3usize, 283usize, 14usize, 4usize, 2usize, 77usize, 3usize, 1usize, 3usize, 58usize, 401usize];
const FN_415_GLOBALS: &[usize] = &[2usize];
const FN_415_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 57usize];
const FN_416_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_416_CALLEES: &[usize] = &[0usize, 77usize, 290usize, 398usize, 302usize, 1usize, 48usize, 296usize, 3usize, 45usize, 2usize, 1usize, 10usize, 4usize, 1usize];
const FN_417_GLOBALS: &[usize] = &[2usize, 275usize];
const FN_417_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 14usize, 2usize, 9usize, 294usize, 2usize, 4usize, 1usize, 15usize, 4usize, 69usize, 290usize, 401usize, 57usize];
const FN_418_GLOBALS: &[usize] = &[2usize, 275usize];
const FN_418_CALLEES: &[usize] = &[0usize, 15usize, 398usize, 0usize, 69usize, 304usize, 4usize, 14usize, 2usize, 9usize, 306usize, 4usize, 1usize, 290usize, 1usize, 294usize, 296usize, 3usize, 45usize, 12usize, 0usize, 401usize, 57usize];
const FN_419_GLOBALS: &[usize] = &[2usize];
const FN_419_CALLEES: &[usize] = &[0usize, 0usize, 15usize, 398usize, 0usize, 69usize, 4usize, 2usize, 77usize, 1usize, 0usize, 1usize, 2usize];
const FN_420_GLOBALS: &[usize] = &[2usize, 269usize];
const FN_420_CALLEES: &[usize] = &[0usize, 0usize, 15usize, 398usize, 0usize, 69usize, 4usize, 2usize, 77usize, 1usize, 0usize, 2usize, 283usize, 59usize, 3usize, 0usize];
const FN_421_GLOBALS: &[usize] = &[2usize, 270usize];
const FN_421_CALLEES: &[usize] = &[0usize, 0usize, 398usize, 3usize, 2usize, 77usize, 15usize, 0usize, 69usize, 4usize, 1usize, 283usize, 28usize, 0usize, 2usize, 59usize, 3usize, 0usize];
const FN_422_GLOBALS: &[usize] = &[2usize, 1129usize, 77usize, 278usize];
const FN_422_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 398usize, 3usize, 45usize, 77usize, 294usize, 51usize, 0usize, 8usize, 3usize, 3usize, 296usize, 28usize, 283usize, 2usize, 0usize, 3usize, 4usize, 1usize, 14usize, 4usize, 2usize, 401usize];
const FN_423_GLOBALS: &[usize] = &[2usize];
const FN_423_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 0usize, 3usize, 4usize, 1usize];
const FN_424_GLOBALS: &[usize] = &[2usize, 1133usize, 276usize, 77usize, 277usize, 1129usize];
const FN_424_CALLEES: &[usize] = &[0usize, 0usize, 15usize, 398usize, 0usize, 69usize, 4usize, 8usize, 77usize, 290usize, 4usize, 283usize, 1usize, 12usize, 14usize, 3usize, 45usize, 3usize, 302usize, 296usize, 0usize, 4usize, 8usize, 401usize, 2usize];
const FN_425_GLOBALS: &[usize] = &[2usize, 273usize, 77usize, 236usize, 267usize, 237usize];
const FN_425_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 0usize, 15usize, 3usize, 69usize, 0usize, 1usize, 0usize, 3usize, 283usize, 77usize, 3usize, 45usize, 2usize, 8usize, 81usize, 4usize, 0usize, 0usize, 14usize, 2usize, 4usize, 401usize];
const FN_426_GLOBALS: &[usize] = &[2usize, 1129usize, 223usize, 77usize, 224usize];
const FN_426_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 77usize, 290usize, 48usize, 3usize, 45usize, 0usize, 2usize, 2usize, 1usize, 283usize, 28usize, 0usize, 3usize, 15usize, 3usize, 69usize, 296usize, 0usize];
const FN_427_GLOBALS: &[usize] = &[2usize, 1129usize, 226usize];
const FN_427_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 77usize, 290usize, 48usize, 3usize, 45usize, 0usize, 4usize, 2usize, 1usize, 283usize, 28usize, 0usize, 3usize, 15usize, 3usize, 69usize, 0usize];
const FN_428_GLOBALS: &[usize] = &[2usize];
const FN_428_CALLEES: &[usize] = &[0usize, 8usize, 9usize, 10usize];
const FN_429_GLOBALS: &[usize] = &[2usize, 320usize, 345usize, 330usize, 319usize];
const FN_429_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 4usize, 0usize, 77usize, 283usize, 0usize, 15usize, 0usize, 69usize, 45usize, 1usize, 4usize, 0usize];
const FN_430_GLOBALS: &[usize] = &[2usize, 1129usize, 1133usize, 254usize, 252usize, 253usize];
const FN_430_CALLEES: &[usize] = &[0usize, 398usize, 296usize, 3usize, 45usize, 77usize, 294usize, 51usize, 50usize, 52usize, 27usize, 0usize, 28usize, 1usize, 14usize, 4usize, 290usize, 12usize, 4usize, 2usize, 4usize, 401usize];
const FN_431_GLOBALS: &[usize] = &[2usize, 240usize, 73usize, 241usize];
const FN_431_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 296usize, 3usize, 45usize, 2usize, 0usize, 1usize, 14usize, 2usize, 2usize, 4usize, 77usize, 401usize, 5usize];
const FN_432_GLOBALS: &[usize] = &[2usize, 317usize, 315usize, 318usize, 316usize];
const FN_432_CALLEES: &[usize] = &[0usize, 0usize, 15usize, 398usize, 0usize, 69usize, 4usize, 1usize, 12usize, 302usize, 0usize, 283usize];
const FN_433_GLOBALS: &[usize] = &[2usize, 362usize, 259usize, 260usize, 363usize, 261usize, 262usize];
const FN_433_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 45usize, 77usize, 21usize, 32usize, 302usize, 283usize, 4usize, 0usize];
const FN_434_GLOBALS: &[usize] = &[2usize, 196usize, 263usize, 77usize, 258usize];
const FN_434_CALLEES: &[usize] = &[0usize, 52usize, 398usize, 31usize, 1usize, 302usize, 3usize, 45usize, 52usize, 39usize, 78usize, 28usize, 283usize, 64usize, 48usize, 44usize, 1usize, 1usize, 50usize, 27usize, 0usize, 0usize, 4usize, 0usize, 77usize];
const FN_435_GLOBALS: &[usize] = &[2usize, 1129usize, 343usize, 344usize, 227usize];
const FN_435_CALLEES: &[usize] = &[0usize, 2usize, 398usize, 0usize, 296usize, 3usize, 45usize, 77usize, 290usize, 302usize, 72usize, 1usize, 2usize, 0usize, 14usize, 2usize, 4usize, 401usize, 50usize, 56usize, 1usize, 16usize, 52usize, 283usize, 27usize, 52usize, 0usize, 28usize];
const FN_436_GLOBALS: &[usize] = &[2usize, 1133usize, 275usize, 1132usize];
const FN_436_CALLEES: &[usize] = &[0usize, 14usize, 4usize, 398usize, 2usize, 3usize, 45usize, 77usize, 296usize, 3usize, 290usize, 1usize, 401usize, 57usize, 4usize, 58usize];
const FN_437_GLOBALS: &[usize] = &[2usize, 1134usize, 1133usize, 275usize];
const FN_437_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 45usize, 3usize, 283usize, 14usize, 77usize, 294usize, 296usize, 3usize, 4usize, 2usize, 2usize, 290usize, 1usize, 401usize, 57usize, 3usize, 58usize];
const FN_438_GLOBALS: &[usize] = &[2usize, 1133usize, 1132usize, 230usize, 236usize, 265usize, 266usize, 237usize];
const FN_438_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 0usize, 398usize, 14usize, 4usize, 296usize, 3usize, 45usize, 77usize, 3usize, 290usize, 2usize, 2usize, 4usize, 28usize, 71usize, 304usize, 311usize, 0usize, 0usize, 15usize, 3usize, 69usize, 0usize, 401usize, 0usize, 16usize];
const FN_439_GLOBALS: &[usize] = &[2usize, 236usize, 237usize];
const FN_439_CALLEES: &[usize] = &[0usize, 52usize, 398usize, 4usize, 53usize, 296usize, 3usize, 45usize, 2usize, 8usize, 81usize, 0usize, 0usize, 1usize, 14usize, 2usize, 27usize, 4usize, 401usize];
const FN_440_GLOBALS: &[usize] = &[2usize, 343usize, 344usize, 236usize, 237usize];
const FN_440_CALLEES: &[usize] = &[0usize, 3usize, 398usize, 10usize, 5usize, 3usize, 45usize, 2usize, 0usize, 1usize, 14usize, 2usize, 4usize, 401usize, 64usize, 6usize, 48usize, 15usize, 52usize, 50usize, 52usize, 2usize, 3usize, 0usize, 68usize, 4usize, 0usize, 28usize];
const FN_441_GLOBALS: &[usize] = &[2usize, 271usize, 272usize, 275usize];
const FN_441_CALLEES: &[usize] = &[0usize, 79usize, 398usize, 3usize, 296usize, 45usize, 302usize, 19usize, 5usize, 6usize, 7usize, 9usize, 11usize, 12usize, 1usize, 13usize, 80usize, 4usize, 0usize, 77usize, 283usize, 81usize, 82usize, 14usize, 16usize];
const FN_442_GLOBALS: &[usize] = &[2usize, 1130usize, 1131usize, 51usize, 1132usize, 1133usize];
const FN_442_CALLEES: &[usize] = &[0usize, 4usize, 398usize, 77usize, 1usize, 12usize, 290usize, 29usize, 39usize, 296usize, 3usize, 45usize, 56usize, 17usize, 16usize];
const FN_443_GLOBALS: &[usize] = &[2usize, 1129usize, 1132usize, 1133usize, 233usize, 1134usize, 234usize, 77usize, 235usize];
const FN_443_CALLEES: &[usize] = &[0usize, 77usize, 1usize, 290usize, 398usize, 3usize, 45usize, 14usize, 4usize, 3usize, 294usize, 297usize, 2usize, 4usize, 4usize, 302usize, 296usize, 401usize];
const FN_444_GLOBALS: &[usize] = &[2usize, 1134usize, 1129usize];
const FN_444_CALLEES: &[usize] = &[0usize, 14usize, 1usize, 77usize, 398usize, 3usize, 45usize, 290usize, 4usize, 4usize, 3usize, 302usize, 2usize, 3usize, 283usize, 401usize, 2usize, 296usize, 3usize, 58usize, 59usize];
const FN_445_GLOBALS: &[usize] = &[2usize, 1134usize, 1133usize, 56usize, 230usize, 228usize, 231usize, 232usize, 229usize];
const FN_445_CALLEES: &[usize] = &[0usize, 9usize, 398usize, 2usize, 77usize, 1usize, 14usize, 294usize, 290usize, 2usize, 2usize, 401usize, 3usize, 296usize, 45usize, 72usize, 0usize, 4usize, 28usize, 71usize, 304usize, 311usize, 4usize, 1usize, 0usize, 19usize, 38usize];
const FN_446_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_446_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 3usize, 45usize, 77usize, 294usize, 51usize, 1usize];
const FN_447_GLOBALS: &[usize] = &[2usize, 248usize];
const FN_447_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 45usize, 1usize, 2usize, 1usize, 1usize, 14usize, 4usize, 2usize, 19usize, 38usize, 28usize, 401usize];
const FN_448_GLOBALS: &[usize] = &[2usize, 1133usize, 1132usize, 251usize];
const FN_448_CALLEES: &[usize] = &[0usize, 4usize, 398usize, 77usize, 290usize, 3usize, 45usize, 14usize, 283usize, 296usize, 2usize, 4usize, 2usize, 28usize, 1usize, 1usize, 401usize];
const FN_449_GLOBALS: &[usize] = &[2usize, 1132usize, 251usize];
const FN_449_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 4usize, 398usize, 77usize, 3usize, 45usize, 283usize, 296usize, 290usize, 2usize, 4usize, 2usize, 28usize, 401usize];
const FN_450_GLOBALS: &[usize] = &[2usize, 249usize, 250usize];
const FN_450_CALLEES: &[usize] = &[0usize, 398usize, 0usize, 8usize, 77usize, 0usize, 0usize, 1usize, 14usize, 4usize, 2usize, 19usize, 38usize, 28usize, 401usize];
const FN_451_GLOBALS: &[usize] = &[2usize, 1129usize, 257usize, 77usize];
const FN_451_CALLEES: &[usize] = &[0usize, 398usize, 77usize, 294usize, 3usize, 45usize, 50usize, 0usize, 1usize, 14usize, 4usize, 2usize, 28usize, 401usize, 52usize, 64usize, 2usize];
const FN_452_GLOBALS: &[usize] = &[2usize, 1133usize, 1132usize];
const FN_452_CALLEES: &[usize] = &[0usize, 4usize, 398usize, 77usize, 290usize, 1usize, 45usize, 1usize, 14usize, 283usize, 3usize, 296usize, 6usize, 4usize, 401usize];
const FN_453_GLOBALS: &[usize] = &[2usize, 1132usize];
const FN_453_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 4usize, 398usize, 77usize, 3usize, 45usize, 283usize, 290usize, 6usize, 4usize, 401usize];
const FN_454_GLOBALS: &[usize] = &[2usize, 255usize, 256usize];
const FN_454_CALLEES: &[usize] = &[0usize, 398usize, 0usize, 8usize, 77usize, 1usize, 1usize, 1usize, 14usize, 4usize, 2usize, 19usize, 38usize, 28usize, 401usize];
const FN_455_GLOBALS: &[usize] = &[2usize, 1129usize, 224usize];
const FN_455_CALLEES: &[usize] = &[0usize, 1usize, 77usize, 290usize, 398usize, 48usize, 296usize, 3usize, 45usize, 302usize, 2usize, 4usize, 1usize, 14usize, 4usize, 2usize, 38usize, 28usize, 401usize];
const FN_456_GLOBALS: &[usize] = &[2usize, 1129usize, 225usize];
const FN_456_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 3usize, 45usize, 77usize, 294usize, 302usize, 50usize, 52usize, 49usize, 296usize, 52usize, 0usize, 0usize, 1usize, 48usize, 1usize, 2usize, 4usize, 1usize, 14usize, 4usize, 2usize, 38usize, 28usize, 401usize];
const FN_457_GLOBALS: &[usize] = &[2usize, 1129usize];
const FN_457_CALLEES: &[usize] = &[0usize, 77usize, 294usize, 398usize, 3usize, 45usize, 302usize, 0usize, 0usize, 1usize, 296usize, 2usize, 3usize, 48usize, 1usize];
const FN_458_GLOBALS: &[usize] = &[2usize];
const FN_458_CALLEES: &[usize] = &[0usize, 398usize, 2usize];
const FN_459_GLOBALS: &[usize] = &[2usize, 77usize, 1129usize, 219usize];
const FN_459_CALLEES: &[usize] = &[0usize, 4usize, 0usize, 14usize, 4usize, 398usize, 77usize, 290usize, 302usize, 296usize, 3usize, 45usize, 1usize, 294usize, 4usize, 1usize, 70usize, 283usize, 14usize, 401usize];
const FN_460_GLOBALS: &[usize] = &[2usize, 246usize, 247usize];
const FN_460_CALLEES: &[usize] = &[0usize, 2usize, 129usize, 398usize, 11usize, 14usize, 16usize, 4usize, 283usize, 296usize, 4usize, 77usize, 3usize, 45usize, 1usize, 0usize, 401usize, 1usize, 2usize];
const FN_461_GLOBALS: &[usize] = &[2usize];
const FN_461_CALLEES: &[usize] = &[0usize, 130usize, 398usize];
const FN_462_GLOBALS: &[usize] = &[2usize];
const FN_462_CALLEES: &[usize] = &[0usize, 128usize, 398usize, 130usize];
const FN_463_GLOBALS: &[usize] = &[2usize];
const FN_463_CALLEES: &[usize] = &[0usize, 132usize, 398usize];
const FN_464_GLOBALS: &[usize] = &[2usize];
const FN_464_CALLEES: &[usize] = &[0usize, 132usize];
const FN_465_GLOBALS: &[usize] = &[2usize];
const FN_465_CALLEES: &[usize] = &[0usize, 133usize];
const FN_466_GLOBALS: &[usize] = &[2usize];
const FN_466_CALLEES: &[usize] = &[0usize, 133usize, 398usize, 25usize];
const FN_467_GLOBALS: &[usize] = &[2usize];
const FN_467_CALLEES: &[usize] = &[0usize, 136usize];
const FN_468_GLOBALS: &[usize] = &[2usize];
const FN_468_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 3usize, 4usize, 7usize];
const FN_469_GLOBALS: &[usize] = &[2usize];
const FN_469_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 3usize];
const FN_470_GLOBALS: &[usize] = &[2usize];
const FN_470_CALLEES: &[usize] = &[0usize, 138usize, 398usize];
const FN_471_GLOBALS: &[usize] = &[2usize];
const FN_471_CALLEES: &[usize] = &[0usize, 138usize, 398usize];
const FN_472_GLOBALS: &[usize] = &[2usize];
const FN_472_CALLEES: &[usize] = &[0usize, 138usize, 398usize];
const FN_473_GLOBALS: &[usize] = &[2usize];
const FN_473_CALLEES: &[usize] = &[0usize, 138usize, 398usize];
const FN_474_GLOBALS: &[usize] = &[2usize];
const FN_474_CALLEES: &[usize] = &[0usize, 118usize, 34usize, 398usize];
const FN_475_GLOBALS: &[usize] = &[2usize];
const FN_475_CALLEES: &[usize] = &[0usize, 398usize, 1usize, 34usize];
const FN_476_GLOBALS: &[usize] = &[2usize];
const FN_476_CALLEES: &[usize] = &[0usize, 398usize, 1usize, 13usize, 34usize];
const FN_477_GLOBALS: &[usize] = &[2usize];
const FN_477_CALLEES: &[usize] = &[0usize, 398usize, 1usize, 6usize, 34usize];
const FN_478_GLOBALS: &[usize] = &[2usize];
const FN_478_CALLEES: &[usize] = &[0usize, 398usize, 7usize, 33usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_479_GLOBALS: &[usize] = &[2usize];
const FN_479_CALLEES: &[usize] = &[0usize, 398usize, 7usize, 33usize, 5usize, 3usize, 7usize, 4usize, 0usize, 11usize];
const FN_480_GLOBALS: &[usize] = &[2usize];
const FN_480_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 2usize, 401usize];
const FN_481_GLOBALS: &[usize] = &[2usize];
const FN_481_CALLEES: &[usize] = &[0usize, 398usize, 284usize, 34usize, 14usize, 4usize, 28usize, 6usize, 2usize, 27usize, 401usize, 148usize];
const FN_482_GLOBALS: &[usize] = &[2usize];
const FN_482_CALLEES: &[usize] = &[0usize, 398usize, 34usize, 14usize, 1usize, 2usize, 401usize, 148usize];
const FN_483_GLOBALS: &[usize] = &[2usize];
const FN_483_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 33usize, 284usize, 19usize, 4usize, 4usize];
const FN_484_GLOBALS: &[usize] = &[2usize];
const FN_484_CALLEES: &[usize] = &[0usize, 67usize, 151usize];
const FN_485_GLOBALS: &[usize] = &[2usize];
const FN_485_CALLEES: &[usize] = &[0usize, 398usize, 1usize, 149usize, 283usize, 65usize];
const FN_486_GLOBALS: &[usize] = &[2usize];
const FN_486_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 33usize, 284usize, 19usize, 4usize, 13usize, 34usize, 20usize, 1usize];
const FN_487_GLOBALS: &[usize] = &[2usize];
const FN_487_CALLEES: &[usize] = &[0usize, 67usize, 154usize];
const FN_488_GLOBALS: &[usize] = &[2usize];
const FN_488_CALLEES: &[usize] = &[0usize, 138usize, 398usize, 150usize, 283usize, 1usize, 149usize, 65usize];
const FN_489_GLOBALS: &[usize] = &[2usize];
const FN_489_CALLEES: &[usize] = &[0usize, 398usize];
const FN_490_GLOBALS: &[usize] = &[2usize];
const FN_490_CALLEES: &[usize] = &[0usize];
const FN_491_GLOBALS: &[usize] = &[2usize];
const FN_491_CALLEES: &[usize] = &[0usize];
const FN_492_GLOBALS: &[usize] = &[2usize];
const FN_492_CALLEES: &[usize] = &[0usize, 25usize];
const FN_493_GLOBALS: &[usize] = &[2usize];
const FN_493_CALLEES: &[usize] = &[0usize, 26usize, 398usize];
const FN_494_GLOBALS: &[usize] = &[2usize];
const FN_494_CALLEES: &[usize] = &[0usize, 398usize, 63usize];
const FN_495_GLOBALS: &[usize] = &[2usize];
const FN_495_CALLEES: &[usize] = &[0usize, 398usize, 41usize];
const FN_496_GLOBALS: &[usize] = &[2usize];
const FN_496_CALLEES: &[usize] = &[0usize, 398usize, 10usize, 5usize, 77usize, 1usize, 401usize];
const FN_497_GLOBALS: &[usize] = &[2usize];
const FN_497_CALLEES: &[usize] = &[0usize, 398usize];
const FN_498_GLOBALS: &[usize] = &[2usize];
const FN_498_CALLEES: &[usize] = &[0usize, 398usize];
const FN_499_GLOBALS: &[usize] = &[2usize];
const FN_499_CALLEES: &[usize] = &[0usize, 398usize];
const FN_500_GLOBALS: &[usize] = &[2usize, 1156usize];
const FN_500_CALLEES: &[usize] = &[0usize, 298usize];
const FN_501_GLOBALS: &[usize] = &[2usize, 267usize, 155usize];
const FN_501_CALLEES: &[usize] = &[0usize, 299usize];
const FN_502_GLOBALS: &[usize] = &[2usize];
const FN_502_CALLEES: &[usize] = &[0usize, 398usize, 111usize, 14usize, 112usize, 124usize, 118usize, 6usize, 34usize, 2usize, 122usize, 401usize, 77usize, 65usize];
const FN_503_GLOBALS: &[usize] = &[2usize];
const FN_503_CALLEES: &[usize] = &[0usize, 398usize, 110usize, 125usize, 168usize, 162usize];
const FN_504_GLOBALS: &[usize] = &[2usize];
const FN_504_CALLEES: &[usize] = &[0usize, 398usize, 165usize];
const FN_505_GLOBALS: &[usize] = &[2usize];
const FN_505_CALLEES: &[usize] = &[0usize, 398usize, 113usize, 169usize, 162usize, 116usize, 112usize, 7usize, 6usize, 115usize, 114usize];
const FN_506_GLOBALS: &[usize] = &[2usize];
const FN_506_CALLEES: &[usize] = &[0usize, 398usize, 156usize, 162usize];
const FN_507_GLOBALS: &[usize] = &[2usize];
const FN_507_CALLEES: &[usize] = &[0usize, 398usize, 156usize, 162usize];
const FN_508_GLOBALS: &[usize] = &[2usize];
const FN_508_CALLEES: &[usize] = &[0usize, 398usize, 77usize, 162usize, 14usize, 2usize, 401usize, 63usize, 173usize];
const FN_509_GLOBALS: &[usize] = &[2usize, 285usize, 327usize, 292usize, 300usize, 297usize, 298usize, 299usize, 311usize, 350usize, 334usize, 335usize, 336usize, 337usize, 340usize, 353usize, 354usize, 355usize, 356usize, 359usize];
const FN_509_CALLEES: &[usize] = &[0usize, 21usize, 398usize];
const FN_510_GLOBALS: &[usize] = &[2usize, 280usize, 321usize, 281usize, 322usize, 282usize, 323usize, 283usize, 324usize, 284usize, 325usize, 326usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 293usize, 328usize, 294usize, 329usize, 295usize, 296usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 312usize, 331usize, 314usize, 346usize, 347usize, 348usize, 338usize, 339usize, 352usize, 357usize, 358usize];
const FN_510_CALLEES: &[usize] = &[0usize, 21usize, 398usize];
const FN_511_GLOBALS: &[usize] = &[2usize, 313usize, 332usize, 349usize, 333usize];
const FN_511_CALLEES: &[usize] = &[0usize, 21usize, 398usize];
const FN_512_GLOBALS: &[usize] = &[2usize, 285usize];
const FN_512_CALLEES: &[usize] = &[0usize, 21usize, 175usize];
const FN_513_GLOBALS: &[usize] = &[2usize, 280usize, 281usize, 282usize, 283usize, 284usize, 293usize, 294usize, 312usize];
const FN_513_CALLEES: &[usize] = &[0usize, 21usize, 176usize];
const FN_514_GLOBALS: &[usize] = &[2usize];
const FN_514_CALLEES: &[usize] = &[0usize, 14usize, 4usize, 401usize];
const FN_515_GLOBALS: &[usize] = &[2usize];
const FN_515_CALLEES: &[usize] = &[0usize, 298usize];
const FN_516_GLOBALS: &[usize] = &[2usize, 77usize];
const FN_516_CALLEES: &[usize] = &[0usize, 27usize, 398usize];
const FN_517_GLOBALS: &[usize] = &[2usize, 54usize, 49usize, 43usize, 264usize, 55usize];
const FN_517_CALLEES: &[usize] = &[0usize, 67usize, 398usize, 14usize, 2usize, 142usize, 299usize, 401usize];
const FN_518_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 39usize, 43usize, 264usize];
const FN_518_CALLEES: &[usize] = &[0usize, 67usize, 14usize, 2usize, 398usize, 299usize, 401usize];
const FN_519_GLOBALS: &[usize] = &[2usize];
const FN_519_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 183usize, 2usize, 401usize, 180usize];
const FN_520_GLOBALS: &[usize] = &[2usize];
const FN_520_CALLEES: &[usize] = &[0usize, 182usize, 27usize, 398usize];
const FN_521_GLOBALS: &[usize] = &[2usize];
const FN_521_CALLEES: &[usize] = &[0usize, 182usize, 27usize, 398usize];
const FN_522_GLOBALS: &[usize] = &[2usize, 89usize, 626usize, 71usize, 94usize, 625usize, 91usize, 51usize, 90usize, 72usize];
const FN_522_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 2usize, 77usize, 67usize, 299usize, 39usize, 4usize, 401usize];
const FN_523_GLOBALS: &[usize] = &[2usize, 1071usize, 600usize, 605usize, 604usize, 607usize, 606usize, 609usize, 608usize, 596usize, 742usize, 196usize, 51usize, 881usize, 364usize, 365usize, 366usize, 1072usize, 1073usize, 362usize, 363usize, 341usize, 342usize, 360usize, 71usize, 49usize, 57usize, 50usize, 73usize, 72usize, 361usize, 367usize];
const FN_523_CALLEES: &[usize] = &[0usize, 398usize, 77usize, 283usize, 14usize, 2usize, 4usize, 401usize, 186usize];
const FN_524_GLOBALS: &[usize] = &[2usize, 77usize];
const FN_524_CALLEES: &[usize] = &[0usize, 188usize, 398usize];
const FN_525_GLOBALS: &[usize] = &[2usize, 22usize, 26usize, 23usize, 25usize];
const FN_525_CALLEES: &[usize] = &[0usize, 398usize, 111usize, 17usize, 15usize, 112usize, 124usize, 121usize, 3usize, 122usize, 401usize, 14usize, 2usize, 79usize, 16usize];
const FN_526_GLOBALS: &[usize] = &[2usize];
const FN_526_CALLEES: &[usize] = &[0usize, 398usize, 110usize, 125usize, 118usize, 0usize, 5usize];
const FN_527_GLOBALS: &[usize] = &[2usize, 600usize, 604usize, 606usize, 608usize, 605usize, 607usize, 609usize, 596usize];
const FN_527_CALLEES: &[usize] = &[0usize, 23usize, 2usize, 0usize, 1usize, 0usize, 116usize, 138usize, 7usize, 115usize];
const FN_528_GLOBALS: &[usize] = &[2usize, 1104usize, 1105usize, 1108usize, 1107usize, 267usize];
const FN_528_CALLEES: &[usize] = &[0usize, 290usize, 14usize, 2usize, 401usize, 283usize, 398usize, 312usize, 298usize, 137usize];
const FN_529_GLOBALS: &[usize] = &[2usize, 56usize, 230usize];
const FN_529_CALLEES: &[usize] = &[0usize, 398usize, 77usize, 14usize, 2usize, 188usize, 4usize, 182usize, 401usize, 180usize];
const FN_530_GLOBALS: &[usize] = &[2usize, 231usize, 233usize, 234usize, 77usize, 274usize, 235usize, 232usize];
const FN_530_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 2usize, 196usize, 4usize, 290usize, 77usize, 401usize, 180usize];
const FN_531_GLOBALS: &[usize] = &[2usize];
const FN_531_CALLEES: &[usize] = &[0usize, 191usize, 398usize];
const FN_532_GLOBALS: &[usize] = &[2usize, 265usize, 266usize];
const FN_532_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 188usize, 139usize, 196usize, 180usize];
const FN_533_GLOBALS: &[usize] = &[2usize];
const FN_533_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 3usize, 193usize];
const FN_534_GLOBALS: &[usize] = &[2usize, 228usize, 229usize];
const FN_534_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 184usize, 19usize, 181usize, 188usize, 182usize, 139usize, 191usize, 196usize, 180usize];
const FN_535_GLOBALS: &[usize] = &[2usize, 1083usize, 51usize, 1084usize, 196usize, 1085usize, 263usize, 1089usize, 252usize, 254usize, 253usize, 1090usize, 77usize, 258usize, 1091usize, 259usize, 1092usize, 1093usize, 1094usize, 260usize, 261usize, 262usize, 1096usize, 317usize, 1098usize, 318usize, 1124usize, 319usize, 1125usize, 1118usize, 320usize, 279usize, 1112usize, 276usize, 278usize, 277usize];
const FN_535_CALLEES: &[usize] = &[0usize, 290usize, 39usize, 398usize, 77usize, 166usize, 182usize, 283usize, 14usize, 2usize, 185usize, 196usize, 180usize, 401usize, 188usize, 184usize];
const FN_536_GLOBALS: &[usize] = &[2usize, 1100usize, 227usize, 1101usize, 77usize, 223usize, 1102usize, 224usize, 1103usize, 226usize, 1104usize, 1105usize, 1106usize, 1107usize, 236usize, 237usize, 1108usize, 238usize, 239usize, 1109usize, 268usize, 1110usize, 269usize, 1111usize, 270usize, 1113usize, 271usize, 1114usize, 272usize, 1116usize, 274usize, 1117usize, 275usize, 1115usize, 273usize];
const FN_536_CALLEES: &[usize] = &[0usize, 290usize, 77usize, 398usize, 189usize, 185usize, 180usize, 196usize, 188usize, 182usize, 181usize, 195usize, 193usize, 14usize, 2usize, 401usize, 183usize, 283usize];
const FN_537_GLOBALS: &[usize] = &[2usize, 1080usize, 1081usize, 1082usize, 1086usize, 343usize, 344usize, 1087usize, 240usize, 73usize, 241usize, 1088usize, 244usize, 245usize, 1095usize, 315usize, 1097usize, 316usize, 1099usize, 345usize, 1119usize, 1120usize, 1121usize, 1122usize, 1123usize, 310usize, 330usize, 309usize];
const FN_537_CALLEES: &[usize] = &[0usize, 290usize, 19usize, 398usize, 190usize, 29usize, 77usize, 14usize, 2usize, 188usize, 401usize, 180usize, 2usize, 185usize, 175usize, 16usize, 283usize, 176usize, 177usize, 141usize, 140usize];
const FN_538_GLOBALS: &[usize] = &[2usize, 242usize, 243usize, 225usize, 224usize, 248usize, 249usize, 251usize, 250usize, 255usize, 257usize, 256usize];
const FN_538_CALLEES: &[usize] = &[0usize, 183usize, 398usize, 14usize, 184usize, 2usize, 19usize, 181usize, 182usize, 188usize, 401usize, 180usize, 196usize, 195usize, 189usize];
const FN_539_GLOBALS: &[usize] = &[2usize];
const FN_539_CALLEES: &[usize] = &[0usize, 398usize, 197usize];
const FN_540_GLOBALS: &[usize] = &[2usize, 246usize, 217usize, 247usize, 218usize, 219usize, 77usize, 220usize, 222usize, 221usize];
const FN_540_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 2usize, 184usize, 187usize, 185usize, 182usize, 197usize, 401usize, 180usize];
const FN_541_GLOBALS: &[usize] = &[2usize];
const FN_541_CALLEES: &[usize] = &[0usize, 75usize, 398usize, 289usize, 288usize, 60usize, 290usize, 293usize, 306usize];
const FN_542_GLOBALS: &[usize] = &[2usize];
const FN_542_CALLEES: &[usize] = &[0usize, 288usize, 289usize, 398usize];
const FN_543_GLOBALS: &[usize] = &[2usize];
const FN_543_CALLEES: &[usize] = &[0usize, 398usize, 295usize];
const FN_544_GLOBALS: &[usize] = &[2usize];
const FN_544_CALLEES: &[usize] = &[0usize, 10usize, 398usize, 5usize, 288usize, 290usize, 313usize, 1usize, 314usize, 401usize];
const FN_545_GLOBALS: &[usize] = &[2usize];
const FN_545_CALLEES: &[usize] = &[0usize, 10usize, 5usize, 75usize, 398usize, 290usize, 1usize, 202usize, 201usize, 292usize, 288usize, 289usize, 401usize];
const FN_546_GLOBALS: &[usize] = &[2usize];
const FN_546_CALLEES: &[usize] = &[0usize, 75usize, 398usize, 315usize, 290usize];
const FN_547_GLOBALS: &[usize] = &[2usize];
const FN_547_CALLEES: &[usize] = &[0usize, 10usize, 1usize, 75usize, 398usize, 290usize, 315usize, 288usize, 289usize, 62usize, 5usize, 203usize, 401usize];
const FN_548_GLOBALS: &[usize] = &[2usize];
const FN_548_CALLEES: &[usize] = &[0usize, 75usize, 398usize, 290usize, 315usize];
const FN_549_GLOBALS: &[usize] = &[2usize];
const FN_549_CALLEES: &[usize] = &[0usize, 200usize, 398usize, 10usize, 75usize, 290usize, 315usize, 1usize, 21usize, 22usize, 5usize, 7usize, 288usize, 289usize, 61usize, 23usize, 62usize, 401usize];
const FN_550_GLOBALS: &[usize] = &[2usize];
const FN_550_CALLEES: &[usize] = &[0usize, 142usize];
const FN_551_GLOBALS: &[usize] = &[2usize];
const FN_551_CALLEES: &[usize] = &[0usize, 142usize];
const FN_552_GLOBALS: &[usize] = &[2usize];
const FN_552_CALLEES: &[usize] = &[0usize, 10usize, 75usize, 398usize, 290usize, 1usize, 293usize, 306usize, 292usize, 288usize, 289usize, 401usize];
const FN_553_GLOBALS: &[usize] = &[2usize];
const FN_553_CALLEES: &[usize] = &[0usize, 398usize];
const FN_554_GLOBALS: &[usize] = &[2usize, 1135usize];
const FN_554_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 141usize];
const FN_555_GLOBALS: &[usize] = &[2usize, 1135usize];
const FN_555_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 138usize, 33usize, 7usize, 34usize, 141usize];
const FN_556_GLOBALS: &[usize] = &[2usize];
const FN_556_CALLEES: &[usize] = &[0usize, 141usize, 142usize];
const FN_557_GLOBALS: &[usize] = &[2usize];
const FN_557_CALLEES: &[usize] = &[0usize, 24usize, 398usize];
const FN_558_GLOBALS: &[usize] = &[2usize, 95usize, 96usize];
const FN_558_CALLEES: &[usize] = &[0usize, 24usize, 21usize, 398usize];
const FN_559_GLOBALS: &[usize] = &[2usize, 43usize, 264usize];
const FN_559_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 24usize, 21usize];
const FN_560_GLOBALS: &[usize] = &[2usize, 77usize];
const FN_560_CALLEES: &[usize] = &[0usize, 24usize, 21usize, 398usize, 27usize];
const FN_561_GLOBALS: &[usize] = &[2usize];
const FN_561_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 3usize, 5usize];
const FN_562_GLOBALS: &[usize] = &[2usize, 54usize, 55usize, 43usize];
const FN_562_CALLEES: &[usize] = &[0usize, 21usize, 15usize, 398usize, 14usize, 24usize, 77usize, 207usize, 2usize, 401usize, 65usize];
const FN_563_GLOBALS: &[usize] = &[2usize, 54usize];
const FN_563_CALLEES: &[usize] = &[0usize, 24usize, 21usize, 29usize, 398usize, 27usize];
const FN_564_GLOBALS: &[usize] = &[2usize, 54usize];
const FN_564_CALLEES: &[usize] = &[0usize, 24usize, 21usize, 29usize, 398usize, 27usize];
const FN_565_GLOBALS: &[usize] = &[2usize, 48usize, 43usize];
const FN_565_CALLEES: &[usize] = &[0usize, 14usize, 24usize, 21usize, 77usize, 398usize, 2usize, 401usize];
const FN_566_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 40usize, 41usize, 39usize, 42usize, 43usize];
const FN_566_CALLEES: &[usize] = &[0usize, 14usize, 24usize, 21usize, 5usize, 77usize, 398usize, 207usize, 2usize, 401usize, 298usize, 65usize];
const FN_567_GLOBALS: &[usize] = &[2usize, 89usize, 625usize, 47usize, 49usize, 51usize, 50usize, 90usize];
const FN_567_CALLEES: &[usize] = &[0usize, 21usize, 15usize, 398usize, 25usize, 23usize, 32usize, 207usize, 65usize];
const FN_568_GLOBALS: &[usize] = &[2usize, 89usize, 626usize, 71usize, 94usize, 625usize, 91usize, 72usize, 90usize];
const FN_568_CALLEES: &[usize] = &[0usize, 21usize, 15usize, 398usize, 25usize, 23usize, 24usize, 14usize, 33usize, 2usize, 401usize];
const FN_569_GLOBALS: &[usize] = &[2usize, 26usize, 27usize, 30usize];
const FN_569_CALLEES: &[usize] = &[0usize, 141usize, 398usize, 21usize, 400usize];
const FN_570_GLOBALS: &[usize] = &[2usize, 22usize, 596usize, 25usize, 23usize];
const FN_570_CALLEES: &[usize] = &[0usize, 21usize, 15usize, 398usize, 25usize, 23usize, 24usize, 77usize, 208usize, 288usize];
const FN_571_GLOBALS: &[usize] = &[2usize, 22usize, 1135usize, 25usize, 23usize, 596usize, 600usize, 604usize, 606usize, 608usize, 605usize, 607usize, 609usize];
const FN_571_CALLEES: &[usize] = &[0usize, 21usize, 15usize, 398usize, 25usize, 24usize, 77usize, 208usize, 288usize, 119usize, 113usize, 117usize, 308usize, 125usize, 23usize, 122usize, 121usize, 120usize, 118usize, 124usize, 123usize, 119usize];
const FN_572_GLOBALS: &[usize] = &[2usize, 31usize, 22usize, 32usize];
const FN_572_CALLEES: &[usize] = &[0usize, 21usize, 15usize, 398usize, 24usize, 35usize, 10usize, 77usize, 208usize, 1usize, 401usize, 75usize, 288usize, 292usize, 295usize, 293usize];
const FN_573_GLOBALS: &[usize] = &[2usize, 1135usize, 49usize, 341usize, 342usize, 360usize, 361usize, 196usize, 51usize, 362usize, 363usize, 364usize, 365usize, 366usize, 367usize];
const FN_573_CALLEES: &[usize] = &[0usize, 25usize, 24usize, 21usize];
const FN_574_GLOBALS: &[usize] = &[2usize, 49usize, 43usize, 50usize];
const FN_574_CALLEES: &[usize] = &[0usize, 24usize, 21usize, 398usize, 40usize];
const FN_575_GLOBALS: &[usize] = &[2usize, 49usize, 50usize, 362usize, 363usize, 341usize, 342usize, 360usize, 71usize, 22usize, 72usize, 73usize, 361usize, 367usize, 196usize, 51usize, 364usize, 365usize, 366usize, 1071usize, 600usize, 605usize, 604usize, 607usize, 606usize, 609usize, 608usize, 596usize, 742usize, 881usize, 1072usize, 1073usize];
const FN_575_CALLEES: &[usize] = &[0usize, 24usize, 21usize, 398usize, 15usize, 135usize, 35usize, 39usize, 14usize, 2usize, 401usize, 31usize, 165usize, 25usize, 23usize];
const FN_576_GLOBALS: &[usize] = &[2usize, 77usize];
const FN_576_CALLEES: &[usize] = &[0usize, 24usize, 21usize, 398usize, 40usize];
const FN_577_GLOBALS: &[usize] = &[2usize, 47usize, 49usize, 50usize, 51usize, 1083usize, 196usize, 48usize, 1084usize];
const FN_577_CALLEES: &[usize] = &[0usize, 5usize, 21usize, 15usize, 398usize, 24usize, 32usize, 136usize, 27usize];
const FN_578_GLOBALS: &[usize] = &[2usize, 230usize, 56usize];
const FN_578_CALLEES: &[usize] = &[0usize, 14usize, 24usize, 21usize, 5usize, 40usize, 398usize, 29usize, 2usize, 15usize, 401usize];
const FN_579_GLOBALS: &[usize] = &[2usize, 231usize, 232usize, 233usize, 234usize, 77usize, 274usize, 235usize];
const FN_579_CALLEES: &[usize] = &[0usize, 5usize, 21usize, 15usize, 398usize, 14usize, 24usize, 17usize, 2usize, 401usize];
const FN_580_GLOBALS: &[usize] = &[2usize, 265usize, 266usize];
const FN_580_CALLEES: &[usize] = &[0usize, 5usize, 21usize, 15usize, 398usize, 40usize, 13usize, 17usize];
const FN_581_GLOBALS: &[usize] = &[2usize, 228usize, 231usize, 229usize, 1108usize];
const FN_581_CALLEES: &[usize] = &[0usize, 5usize, 21usize, 15usize, 398usize, 26usize, 28usize, 40usize, 29usize, 13usize, 14usize, 24usize, 14usize, 2usize, 17usize, 401usize, 294usize, 143usize];
const FN_582_GLOBALS: &[usize] = &[2usize, 276usize, 278usize, 77usize, 277usize, 1112usize];
const FN_582_CALLEES: &[usize] = &[0usize, 5usize, 21usize, 15usize, 398usize, 17usize, 14usize, 11usize, 24usize, 29usize, 41usize, 2usize, 136usize, 401usize];
const FN_583_GLOBALS: &[usize] = &[2usize, 47usize, 252usize, 253usize, 254usize, 1089usize, 258usize, 77usize, 1090usize, 259usize, 1091usize, 260usize, 261usize, 262usize, 1092usize, 1093usize, 1094usize, 263usize, 1085usize, 317usize, 1096usize, 318usize, 1098usize, 319usize, 330usize, 1124usize, 1122usize, 320usize, 279usize, 1125usize, 1118usize, 276usize];
const FN_583_CALLEES: &[usize] = &[0usize, 5usize, 21usize, 12usize, 398usize, 30usize, 14usize, 24usize, 15usize, 29usize, 17usize, 2usize, 401usize, 136usize, 40usize, 166usize, 16usize];
const FN_584_GLOBALS: &[usize] = &[2usize, 227usize, 1100usize, 223usize, 77usize, 1101usize, 224usize, 1102usize, 226usize, 1103usize, 228usize, 1104usize, 265usize, 1105usize, 236usize, 237usize, 1106usize, 1107usize];
const FN_584_CALLEES: &[usize] = &[0usize, 5usize, 21usize, 41usize, 398usize, 30usize, 136usize, 40usize, 29usize, 24usize, 17usize, 28usize, 10usize, 15usize, 14usize, 2usize, 15usize, 401usize, 2usize];
const FN_585_GLOBALS: &[usize] = &[2usize, 238usize, 239usize, 1117usize, 1108usize, 268usize, 1109usize, 269usize, 1110usize, 270usize, 1111usize, 271usize, 272usize, 274usize, 275usize, 1113usize, 1114usize, 1116usize, 273usize, 77usize, 1115usize];
const FN_585_CALLEES: &[usize] = &[0usize, 5usize, 21usize, 14usize, 11usize, 398usize, 2usize, 24usize, 17usize, 401usize, 136usize, 40usize, 29usize];
const FN_586_GLOBALS: &[usize] = &[2usize, 95usize, 96usize, 1080usize, 22usize, 1081usize, 31usize, 1082usize, 343usize, 344usize, 1086usize, 240usize, 73usize, 241usize, 1087usize, 244usize, 245usize, 1088usize, 315usize, 1095usize, 316usize, 1097usize, 345usize, 1099usize, 309usize, 310usize, 1122usize, 1123usize, 1119usize, 1120usize, 1121usize];
const FN_586_CALLEES: &[usize] = &[0usize, 398usize, 5usize, 24usize, 21usize, 136usize, 36usize, 37usize, 40usize, 14usize, 2usize, 15usize, 401usize, 35usize, 38usize, 39usize, 30usize, 11usize, 175usize, 176usize, 177usize, 1usize, 0usize];
const FN_587_GLOBALS: &[usize] = &[2usize, 225usize, 224usize, 242usize, 243usize, 228usize, 248usize, 249usize, 250usize, 251usize, 255usize, 256usize, 257usize];
const FN_587_CALLEES: &[usize] = &[0usize, 5usize, 24usize, 21usize, 28usize, 398usize, 40usize, 29usize, 17usize, 143usize, 26usize, 14usize, 2usize, 401usize, 10usize, 11usize, 15usize, 41usize];
const FN_588_GLOBALS: &[usize] = &[2usize, 218usize, 217usize, 246usize, 247usize, 77usize, 219usize, 220usize, 221usize, 222usize];
const FN_588_CALLEES: &[usize] = &[0usize, 24usize, 21usize, 398usize, 11usize, 34usize, 14usize, 283usize, 5usize, 30usize, 29usize, 2usize, 401usize, 11usize];
const FN_589_GLOBALS: &[usize] = &[2usize];
const FN_589_CALLEES: &[usize] = &[0usize, 11usize, 398usize, 18usize, 283usize];
const FN_590_GLOBALS: &[usize] = &[2usize];
const FN_590_CALLEES: &[usize] = &[0usize, 14usize, 11usize, 398usize, 18usize, 283usize, 2usize, 401usize];
const FN_591_GLOBALS: &[usize] = &[2usize];
const FN_591_CALLEES: &[usize] = &[0usize, 11usize, 398usize, 11usize];
const FN_592_GLOBALS: &[usize] = &[2usize];
const FN_592_CALLEES: &[usize] = &[0usize, 11usize, 398usize, 15usize];
const FN_593_GLOBALS: &[usize] = &[2usize];
const FN_593_CALLEES: &[usize] = &[0usize, 11usize, 398usize, 14usize];
const FN_594_GLOBALS: &[usize] = &[2usize, 1104usize, 1105usize, 1107usize];
const FN_594_CALLEES: &[usize] = &[0usize, 290usize, 14usize, 2usize, 398usize, 167usize, 401usize];
const FN_595_GLOBALS: &[usize] = &[2usize, 1157usize, 1158usize, 1159usize];
const FN_595_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_596_GLOBALS: &[usize] = &[2usize];
const FN_596_CALLEES: &[usize] = &[0usize, 10usize, 33usize, 211usize, 1usize, 4usize, 213usize, 145usize, 401usize];
const FN_597_GLOBALS: &[usize] = &[2usize];
const FN_597_CALLEES: &[usize] = &[0usize, 400usize, 398usize];
const FN_598_GLOBALS: &[usize] = &[2usize];
const FN_598_CALLEES: &[usize] = &[0usize, 398usize, 310usize];
const FN_599_GLOBALS: &[usize] = &[2usize];
const FN_599_CALLEES: &[usize] = &[0usize, 77usize, 398usize];
const FN_600_GLOBALS: &[usize] = &[2usize];
const FN_600_CALLEES: &[usize] = &[0usize, 75usize, 398usize];
const FN_601_GLOBALS: &[usize] = &[2usize];
const FN_601_CALLEES: &[usize] = &[0usize, 14usize, 145usize, 2usize, 401usize];
const FN_602_GLOBALS: &[usize] = &[2usize];
const FN_602_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 299usize];
const FN_603_GLOBALS: &[usize] = &[2usize];
const FN_603_CALLEES: &[usize] = &[0usize, 17usize, 294usize];
const FN_604_GLOBALS: &[usize] = &[2usize];
const FN_604_CALLEES: &[usize] = &[0usize, 284usize];
const FN_605_GLOBALS: &[usize] = &[2usize];
const FN_605_CALLEES: &[usize] = &[0usize, 148usize, 14usize, 4usize, 2usize, 401usize];
const FN_606_GLOBALS: &[usize] = &[2usize];
const FN_606_CALLEES: &[usize] = &[0usize, 299usize];
const FN_607_GLOBALS: &[usize] = &[2usize];
const FN_607_CALLEES: &[usize] = &[0usize, 147usize];
const FN_608_GLOBALS: &[usize] = &[2usize, 1161usize, 1162usize];
const FN_608_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_609_GLOBALS: &[usize] = &[2usize];
const FN_609_CALLEES: &[usize] = &[0usize, 398usize, 284usize, 10usize, 4usize, 28usize, 5usize, 1usize, 27usize, 401usize, 17usize];
const FN_610_GLOBALS: &[usize] = &[2usize];
const FN_610_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 5usize, 10usize, 1usize, 216usize, 5usize, 401usize, 7usize];
const FN_611_GLOBALS: &[usize] = &[2usize];
const FN_611_CALLEES: &[usize] = &[0usize, 33usize, 0usize];
const FN_612_GLOBALS: &[usize] = &[2usize];
const FN_612_CALLEES: &[usize] = &[0usize, 0usize];
const FN_613_GLOBALS: &[usize] = &[2usize];
const FN_613_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 2usize, 401usize];
const FN_614_GLOBALS: &[usize] = &[2usize];
const FN_614_CALLEES: &[usize] = &[0usize, 4usize, 77usize, 398usize, 148usize];
const FN_615_GLOBALS: &[usize] = &[2usize];
const FN_615_CALLEES: &[usize] = &[0usize, 4usize, 77usize, 398usize, 148usize, 14usize, 4usize, 2usize, 401usize, 1usize];
const FN_616_GLOBALS: &[usize] = &[2usize];
const FN_616_CALLEES: &[usize] = &[0usize, 151usize, 14usize, 4usize, 2usize, 401usize];
const FN_617_GLOBALS: &[usize] = &[2usize, 1144usize];
const FN_617_CALLEES: &[usize] = &[0usize, 21usize, 23usize, 33usize, 215usize];
const FN_618_GLOBALS: &[usize] = &[2usize, 1161usize, 1162usize];
const FN_618_CALLEES: &[usize] = &[0usize, 33usize, 5usize, 3usize];
const FN_619_GLOBALS: &[usize] = &[2usize];
const FN_619_CALLEES: &[usize] = &[0usize, 17usize, 288usize, 289usize, 290usize];
const FN_620_GLOBALS: &[usize] = &[2usize];
const FN_620_CALLEES: &[usize] = &[0usize, 10usize, 33usize, 398usize, 4usize, 5usize, 1usize, 401usize];
const FN_621_GLOBALS: &[usize] = &[2usize, 111usize, 43usize, 112usize];
const FN_621_CALLEES: &[usize] = &[0usize, 214usize, 14usize, 2usize, 299usize, 401usize];
const FN_622_GLOBALS: &[usize] = &[2usize];
const FN_622_CALLEES: &[usize] = &[0usize, 398usize, 222usize];
const FN_623_GLOBALS: &[usize] = &[2usize, 111usize];
const FN_623_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 299usize];
const FN_624_GLOBALS: &[usize] = &[2usize, 37usize, 38usize];
const FN_624_CALLEES: &[usize] = &[0usize, 21usize];
const FN_625_GLOBALS: &[usize] = &[2usize, 40usize, 41usize];
const FN_625_CALLEES: &[usize] = &[0usize, 21usize];
const FN_626_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize, 264usize];
const FN_626_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize];
const FN_627_GLOBALS: &[usize] = &[2usize];
const FN_627_CALLEES: &[usize] = &[0usize, 5usize, 32usize, 398usize];
const FN_628_GLOBALS: &[usize] = &[2usize];
const FN_628_CALLEES: &[usize] = &[0usize, 10usize, 33usize, 398usize, 4usize, 5usize, 1usize, 401usize, 17usize, 290usize, 31usize, 147usize, 61usize];
const FN_629_GLOBALS: &[usize] = &[2usize, 47usize, 49usize, 51usize, 48usize, 264usize, 43usize];
const FN_629_CALLEES: &[usize] = &[0usize, 398usize, 296usize, 222usize, 16usize, 299usize, 4usize, 14usize, 2usize, 401usize];
const FN_630_GLOBALS: &[usize] = &[2usize, 47usize, 43usize, 48usize];
const FN_630_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize];
const FN_631_GLOBALS: &[usize] = &[2usize, 1144usize, 1164usize];
const FN_631_CALLEES: &[usize] = &[0usize, 21usize, 23usize, 33usize, 5usize];
const FN_632_GLOBALS: &[usize] = &[2usize, 47usize, 49usize, 61usize, 43usize, 48usize];
const FN_632_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize];
const FN_633_GLOBALS: &[usize] = &[2usize];
const FN_633_CALLEES: &[usize] = &[0usize, 4usize, 38usize];
const FN_634_GLOBALS: &[usize] = &[2usize, 1144usize];
const FN_634_CALLEES: &[usize] = &[0usize, 21usize, 41usize];
const FN_635_GLOBALS: &[usize] = &[2usize, 197usize, 43usize, 264usize, 31usize, 172usize];
const FN_635_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 299usize, 296usize, 222usize, 33usize, 215usize];
const FN_636_GLOBALS: &[usize] = &[2usize, 208usize];
const FN_636_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize, 231usize];
const FN_637_GLOBALS: &[usize] = &[2usize, 217usize, 246usize, 228usize, 265usize, 242usize, 248usize, 249usize, 255usize, 224usize, 225usize];
const FN_637_CALLEES: &[usize] = &[0usize, 227usize, 398usize, 16usize, 21usize];
const FN_638_GLOBALS: &[usize] = &[2usize, 1144usize, 203usize, 209usize];
const FN_638_CALLEES: &[usize] = &[0usize, 21usize];
const FN_639_GLOBALS: &[usize] = &[2usize, 1144usize, 47usize, 54usize, 43usize, 264usize, 31usize, 32usize, 37usize, 38usize, 40usize, 41usize, 48usize, 55usize];
const FN_639_CALLEES: &[usize] = &[0usize, 21usize, 0usize, 398usize, 16usize, 5usize, 299usize];
const FN_640_GLOBALS: &[usize] = &[2usize];
const FN_640_CALLEES: &[usize] = &[0usize, 4usize, 39usize];
const FN_641_GLOBALS: &[usize] = &[2usize, 208usize, 118usize, 119usize, 209usize];
const FN_641_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize];
const FN_642_GLOBALS: &[usize] = &[2usize, 1144usize];
const FN_642_CALLEES: &[usize] = &[0usize, 21usize, 40usize];
const FN_643_GLOBALS: &[usize] = &[2usize, 43usize, 264usize, 37usize, 38usize, 40usize, 41usize, 31usize, 32usize, 54usize, 55usize, 47usize, 48usize, 1144usize, 22usize];
const FN_643_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize, 5usize, 1usize, 42usize, 23usize, 43usize];
const FN_644_GLOBALS: &[usize] = &[2usize];
const FN_644_CALLEES: &[usize] = &[0usize, 31usize, 398usize, 302usize];
const FN_645_GLOBALS: &[usize] = &[2usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize];
const FN_645_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize];
const FN_646_GLOBALS: &[usize] = &[2usize, 54usize, 43usize, 55usize];
const FN_646_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize];
const FN_647_GLOBALS: &[usize] = &[2usize, 51usize];
const FN_647_CALLEES: &[usize] = &[0usize, 4usize, 299usize, 10usize, 33usize, 398usize, 4usize, 2usize, 5usize, 1usize, 401usize];
const FN_648_GLOBALS: &[usize] = &[2usize, 43usize, 31usize, 32usize];
const FN_648_CALLEES: &[usize] = &[0usize, 14usize, 21usize, 2usize, 401usize];
const FN_649_GLOBALS: &[usize] = &[2usize, 54usize, 49usize, 43usize, 50usize, 1144usize, 55usize, 264usize];
const FN_649_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize, 222usize, 296usize, 23usize, 14usize, 2usize, 401usize];
const FN_650_GLOBALS: &[usize] = &[2usize, 43usize, 264usize];
const FN_650_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize];
const FN_651_GLOBALS: &[usize] = &[2usize, 1160usize];
const FN_651_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 2usize, 401usize];
const FN_652_GLOBALS: &[usize] = &[2usize, 31usize, 43usize, 172usize, 264usize, 156usize];
const FN_652_CALLEES: &[usize] = &[0usize, 14usize, 4usize, 299usize, 2usize, 401usize];
const FN_653_GLOBALS: &[usize] = &[2usize, 43usize, 264usize];
const FN_653_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 299usize];
const FN_654_GLOBALS: &[usize] = &[2usize];
const FN_654_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 146usize];
const FN_655_GLOBALS: &[usize] = &[2usize];
const FN_655_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 14usize, 4usize, 2usize, 401usize, 1usize];
const FN_656_GLOBALS: &[usize] = &[2usize];
const FN_656_CALLEES: &[usize] = &[0usize, 172usize, 3usize, 18usize, 398usize, 25usize, 69usize, 302usize, 222usize, 26usize, 224usize, 8usize];
const FN_657_GLOBALS: &[usize] = &[2usize, 213usize, 197usize, 156usize, 77usize];
const FN_657_CALLEES: &[usize] = &[0usize, 398usize, 155usize, 16usize, 299usize, 222usize, 33usize];
const FN_658_GLOBALS: &[usize] = &[2usize, 213usize, 173usize, 31usize, 43usize, 172usize, 156usize, 174usize, 77usize, 51usize];
const FN_658_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 34usize, 299usize, 401usize, 155usize, 398usize, 16usize, 4usize, 222usize];
const FN_659_GLOBALS: &[usize] = &[2usize, 1144usize, 43usize, 264usize, 55usize, 48usize, 172usize, 196usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 54usize, 47usize, 49usize, 61usize, 71usize, 50usize];
const FN_659_CALLEES: &[usize] = &[0usize, 219usize, 398usize, 14usize, 16usize, 21usize, 2usize, 218usize, 2usize, 290usize, 4usize, 19usize, 32usize, 20usize, 3usize, 401usize];
const FN_660_GLOBALS: &[usize] = &[2usize];
const FN_660_CALLEES: &[usize] = &[0usize, 156usize, 294usize, 398usize, 7usize];
const FN_661_GLOBALS: &[usize] = &[2usize, 213usize, 173usize, 156usize, 174usize, 71usize, 72usize, 73usize];
const FN_661_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 2usize, 4usize, 401usize, 155usize, 16usize, 299usize, 296usize, 222usize, 33usize];
const FN_662_GLOBALS: &[usize] = &[2usize, 213usize, 156usize, 71usize, 72usize, 173usize, 174usize, 73usize];
const FN_662_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 398usize, 6usize, 4usize, 401usize, 155usize, 16usize, 299usize, 222usize, 33usize, 296usize, 48usize];
const FN_663_GLOBALS: &[usize] = &[2usize, 202usize];
const FN_663_CALLEES: &[usize] = &[0usize, 34usize, 398usize, 0usize];
const FN_664_GLOBALS: &[usize] = &[2usize];
const FN_664_CALLEES: &[usize] = &[0usize, 0usize, 398usize];
const FN_665_GLOBALS: &[usize] = &[2usize, 140usize, 166usize];
const FN_665_CALLEES: &[usize] = &[0usize, 0usize, 398usize, 14usize, 34usize, 2usize, 401usize];
const FN_666_GLOBALS: &[usize] = &[2usize, 142usize, 171usize];
const FN_666_CALLEES: &[usize] = &[0usize, 215usize, 156usize, 290usize, 398usize, 16usize, 299usize, 34usize, 4usize, 0usize];
const FN_667_GLOBALS: &[usize] = &[2usize];
const FN_667_CALLEES: &[usize] = &[0usize, 299usize, 398usize, 33usize, 14usize, 2usize, 82usize, 34usize, 6usize, 148usize, 149usize, 7usize, 4usize];
const FN_668_GLOBALS: &[usize] = &[2usize, 1160usize];
const FN_668_CALLEES: &[usize] = &[0usize, 14usize, 33usize, 2usize, 398usize, 82usize, 34usize, 6usize, 148usize, 149usize, 7usize, 4usize];
const FN_669_GLOBALS: &[usize] = &[2usize, 167usize, 127usize, 170usize, 265usize];
const FN_669_CALLEES: &[usize] = &[0usize, 398usize, 8usize, 159usize, 33usize, 215usize, 156usize, 290usize, 240usize, 7usize, 235usize, 227usize, 16usize, 21usize];
const FN_670_GLOBALS: &[usize] = &[2usize, 167usize, 127usize, 170usize];
const FN_670_CALLEES: &[usize] = &[0usize, 33usize, 148usize, 398usize, 149usize, 8usize, 159usize, 215usize, 20usize, 290usize];
const FN_671_GLOBALS: &[usize] = &[2usize];
const FN_671_CALLEES: &[usize] = &[0usize, 398usize, 11usize];
const FN_672_GLOBALS: &[usize] = &[2usize, 208usize, 209usize];
const FN_672_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize, 32usize];
const FN_673_GLOBALS: &[usize] = &[2usize, 43usize, 264usize, 31usize, 22usize, 32usize, 23usize, 54usize, 55usize, 1144usize, 208usize, 47usize, 209usize, 48usize, 1166usize, 1161usize];
const FN_673_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 16usize, 21usize, 2usize, 38usize, 33usize, 0usize, 290usize, 4usize, 23usize, 39usize, 215usize, 1usize, 5usize, 2usize, 401usize];
const FN_674_GLOBALS: &[usize] = &[2usize];
const FN_674_CALLEES: &[usize] = &[0usize, 247usize, 398usize, 0usize];
const FN_675_GLOBALS: &[usize] = &[2usize];
const FN_675_CALLEES: &[usize] = &[0usize, 15usize, 249usize];
const FN_676_GLOBALS: &[usize] = &[2usize, 43usize, 264usize, 31usize, 32usize, 22usize, 23usize, 54usize, 55usize, 1144usize, 1166usize, 1161usize];
const FN_676_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize, 38usize, 23usize, 39usize, 33usize, 215usize, 5usize, 2usize];
const FN_677_GLOBALS: &[usize] = &[2usize, 213usize, 173usize, 31usize, 43usize, 172usize, 156usize, 174usize];
const FN_677_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 34usize, 299usize, 401usize, 172usize, 25usize, 69usize, 398usize, 302usize, 222usize, 31usize, 26usize, 296usize, 32usize];
const FN_678_GLOBALS: &[usize] = &[2usize];
const FN_678_CALLEES: &[usize] = &[0usize, 294usize, 398usize, 26usize, 222usize];
const FN_679_GLOBALS: &[usize] = &[2usize];
const FN_679_CALLEES: &[usize] = &[0usize, 165usize, 249usize];
const FN_680_GLOBALS: &[usize] = &[2usize];
const FN_680_CALLEES: &[usize] = &[0usize, 14usize, 249usize];
const FN_681_GLOBALS: &[usize] = &[2usize];
const FN_681_CALLEES: &[usize] = &[0usize, 69usize, 398usize, 302usize, 222usize, 31usize, 26usize, 296usize, 32usize];
const FN_682_GLOBALS: &[usize] = &[2usize];
const FN_682_CALLEES: &[usize] = &[0usize, 398usize, 26usize, 222usize];
const FN_683_GLOBALS: &[usize] = &[2usize, 51usize, 212usize, 197usize, 31usize, 43usize, 172usize, 264usize];
const FN_683_CALLEES: &[usize] = &[0usize, 39usize, 25usize, 398usize, 34usize, 14usize, 2usize, 299usize, 401usize, 10usize, 5usize, 165usize];
const FN_684_GLOBALS: &[usize] = &[2usize];
const FN_684_CALLEES: &[usize] = &[0usize, 238usize, 162usize, 398usize, 25usize, 14usize];
const FN_685_GLOBALS: &[usize] = &[2usize, 166usize];
const FN_685_CALLEES: &[usize] = &[0usize, 34usize, 398usize, 0usize, 33usize, 215usize, 157usize, 290usize, 244usize, 220usize];
const FN_686_GLOBALS: &[usize] = &[2usize, 130usize];
const FN_686_CALLEES: &[usize] = &[0usize, 8usize, 398usize, 33usize, 215usize, 157usize, 290usize, 244usize, 220usize];
const FN_687_GLOBALS: &[usize] = &[2usize, 128usize];
const FN_687_CALLEES: &[usize] = &[0usize, 34usize, 8usize, 398usize, 33usize, 215usize, 157usize, 290usize, 221usize, 147usize];
const FN_688_GLOBALS: &[usize] = &[2usize, 142usize];
const FN_688_CALLEES: &[usize] = &[0usize, 398usize, 0usize, 33usize, 215usize, 16usize];
const FN_689_GLOBALS: &[usize] = &[2usize, 43usize, 264usize, 1144usize, 47usize, 48usize];
const FN_689_CALLEES: &[usize] = &[0usize, 219usize, 398usize, 14usize, 16usize, 21usize, 2usize, 218usize, 33usize, 148usize, 7usize, 290usize, 45usize, 4usize, 401usize];
const FN_690_GLOBALS: &[usize] = &[2usize, 264usize, 43usize, 1144usize, 49usize];
const FN_690_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 16usize, 21usize, 2usize, 23usize, 401usize];
const FN_691_GLOBALS: &[usize] = &[2usize, 140usize, 149usize, 166usize, 183usize, 194usize, 201usize, 202usize, 217usize, 246usize, 228usize, 265usize, 231usize, 242usize, 248usize, 249usize, 255usize, 224usize, 225usize];
const FN_691_CALLEES: &[usize] = &[0usize, 33usize, 148usize, 398usize, 156usize, 294usize, 16usize, 21usize, 234usize, 229usize, 242usize, 243usize, 149usize, 18usize, 290usize, 19usize];
const FN_692_GLOBALS: &[usize] = &[2usize, 43usize];
const FN_692_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize];
const FN_693_GLOBALS: &[usize] = &[2usize, 43usize, 49usize, 50usize];
const FN_693_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize];
const FN_694_GLOBALS: &[usize] = &[2usize, 55usize, 1144usize, 49usize, 50usize];
const FN_694_CALLEES: &[usize] = &[0usize, 21usize, 0usize, 398usize, 16usize, 23usize, 0usize];
const FN_695_GLOBALS: &[usize] = &[2usize, 48usize];
const FN_695_CALLEES: &[usize] = &[0usize, 21usize, 0usize, 398usize, 0usize];
const FN_696_GLOBALS: &[usize] = &[2usize, 172usize];
const FN_696_CALLEES: &[usize] = &[0usize, 33usize, 148usize, 21usize, 40usize, 398usize, 156usize, 294usize, 229usize, 242usize, 243usize, 230usize, 149usize, 7usize];
const FN_697_GLOBALS: &[usize] = &[2usize, 141usize];
const FN_697_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 0usize, 33usize, 284usize, 2usize, 401usize];
const FN_698_GLOBALS: &[usize] = &[2usize, 167usize];
const FN_698_CALLEES: &[usize] = &[0usize, 14usize, 8usize, 398usize, 159usize, 33usize, 215usize, 157usize, 290usize, 16usize, 284usize, 2usize, 401usize];
const FN_699_GLOBALS: &[usize] = &[2usize, 166usize, 140usize, 167usize];
const FN_699_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 158usize, 215usize, 149usize, 34usize, 0usize, 33usize, 157usize, 290usize, 16usize, 299usize, 159usize, 284usize, 2usize, 401usize];
const FN_700_GLOBALS: &[usize] = &[2usize, 47usize];
const FN_700_CALLEES: &[usize] = &[0usize, 163usize, 290usize, 398usize, 294usize, 241usize, 26usize, 222usize, 238usize, 7usize, 235usize, 234usize, 236usize, 16usize, 299usize, 11usize];
const FN_701_GLOBALS: &[usize] = &[2usize];
const FN_701_CALLEES: &[usize] = &[0usize, 148usize, 398usize, 222usize, 161usize, 248usize, 294usize, 149usize, 49usize, 0usize];
const FN_702_GLOBALS: &[usize] = &[2usize, 142usize, 171usize];
const FN_702_CALLEES: &[usize] = &[0usize, 148usize, 398usize, 222usize, 156usize, 290usize, 294usize, 16usize, 21usize, 149usize, 296usize, 161usize, 248usize, 7usize, 49usize, 0usize];
const FN_703_GLOBALS: &[usize] = &[2usize, 351usize, 45usize, 46usize, 140usize, 149usize, 166usize, 183usize, 194usize, 201usize, 202usize];
const FN_703_CALLEES: &[usize] = &[0usize, 5usize, 398usize, 222usize, 16usize, 9usize, 296usize, 299usize, 218usize, 33usize, 157usize, 290usize, 229usize, 45usize, 156usize, 21usize, 234usize, 219usize, 7usize];
const FN_704_GLOBALS: &[usize] = &[2usize, 197usize];
const FN_704_CALLEES: &[usize] = &[0usize, 227usize, 398usize, 296usize, 222usize, 16usize, 299usize, 33usize, 2usize, 9usize, 14usize, 2usize, 32usize, 4usize, 401usize, 46usize, 173usize];
const FN_705_GLOBALS: &[usize] = &[2usize, 1158usize, 1159usize];
const FN_705_CALLEES: &[usize] = &[0usize, 398usize, 3usize, 5usize, 284usize, 0usize];
const FN_706_GLOBALS: &[usize] = &[2usize];
const FN_706_CALLEES: &[usize] = &[0usize, 17usize, 290usize];
const FN_707_GLOBALS: &[usize] = &[2usize, 130usize];
const FN_707_CALLEES: &[usize] = &[0usize, 34usize, 8usize, 398usize, 33usize, 215usize, 157usize, 290usize, 244usize, 251usize];
const FN_708_GLOBALS: &[usize] = &[2usize, 1157usize, 142usize, 139usize, 164usize];
const FN_708_CALLEES: &[usize] = &[0usize, 33usize, 3usize, 398usize, 5usize, 250usize, 0usize, 215usize, 5usize, 159usize, 170usize];
const FN_709_GLOBALS: &[usize] = &[2usize, 212usize, 197usize, 31usize, 43usize, 172usize, 264usize];
const FN_709_CALLEES: &[usize] = &[0usize, 34usize, 14usize, 2usize, 299usize, 4usize, 401usize];
const FN_710_GLOBALS: &[usize] = &[2usize];
const FN_710_CALLEES: &[usize] = &[0usize, 215usize, 398usize, 296usize, 222usize, 246usize, 77usize, 4usize, 284usize];
const FN_711_GLOBALS: &[usize] = &[2usize];
const FN_711_CALLEES: &[usize] = &[0usize, 398usize];
const FN_712_GLOBALS: &[usize] = &[2usize];
const FN_712_CALLEES: &[usize] = &[0usize, 10usize, 1usize, 77usize, 398usize, 5usize, 401usize];
const FN_713_GLOBALS: &[usize] = &[2usize];
const FN_713_CALLEES: &[usize] = &[0usize, 14usize, 17usize, 290usize, 31usize, 398usize, 2usize, 401usize];
const FN_714_GLOBALS: &[usize] = &[2usize, 89usize, 626usize, 71usize, 94usize, 625usize, 91usize, 72usize, 51usize, 90usize];
const FN_714_CALLEES: &[usize] = &[0usize, 5usize, 398usize, 16usize, 299usize, 14usize, 4usize, 10usize, 33usize, 5usize, 1usize, 401usize, 2usize];
const FN_715_GLOBALS: &[usize] = &[2usize, 89usize, 626usize, 71usize, 94usize, 625usize, 91usize, 47usize, 49usize, 51usize, 50usize, 48usize, 90usize, 72usize];
const FN_715_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 293usize, 290usize, 77usize, 398usize, 4usize, 34usize, 214usize, 39usize, 4usize, 401usize];
const FN_716_GLOBALS: &[usize] = &[2usize, 51usize];
const FN_716_CALLEES: &[usize] = &[0usize, 14usize, 214usize, 39usize, 158usize, 2usize, 401usize, 316usize, 398usize, 8usize, 149usize];
const FN_717_GLOBALS: &[usize] = &[2usize, 43usize, 264usize];
const FN_717_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 299usize, 33usize];
const FN_718_GLOBALS: &[usize] = &[2usize, 77usize];
const FN_718_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 299usize, 51usize];
const FN_719_GLOBALS: &[usize] = &[2usize, 341usize, 342usize, 362usize, 363usize, 49usize, 50usize, 360usize, 71usize, 72usize, 361usize, 367usize, 54usize];
const FN_719_CALLEES: &[usize] = &[0usize, 5usize, 398usize, 16usize, 21usize, 1usize, 3usize, 51usize];
const FN_720_GLOBALS: &[usize] = &[2usize, 43usize, 264usize, 37usize, 38usize, 40usize, 41usize, 31usize, 32usize, 54usize, 55usize, 47usize, 48usize, 236usize, 265usize, 267usize, 155usize, 361usize, 367usize, 244usize, 252usize, 258usize, 222usize, 227usize, 77usize];
const FN_720_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 16usize, 21usize, 1usize, 5usize, 1usize, 51usize, 33usize, 284usize, 2usize, 6usize, 4usize, 401usize];
const FN_721_GLOBALS: &[usize] = &[2usize, 224usize, 225usize, 77usize, 54usize, 228usize, 242usize, 248usize, 249usize, 255usize, 95usize];
const FN_721_CALLEES: &[usize] = &[0usize, 5usize, 398usize, 16usize, 299usize, 52usize, 6usize, 3usize];
const FN_722_GLOBALS: &[usize] = &[2usize, 43usize, 264usize, 37usize, 38usize, 40usize, 41usize, 54usize, 55usize, 47usize, 48usize, 31usize, 32usize, 228usize, 56usize, 230usize, 229usize, 265usize, 266usize, 224usize, 225usize, 248usize, 242usize, 243usize, 249usize, 250usize, 255usize, 256usize];
const FN_722_CALLEES: &[usize] = &[0usize, 5usize, 398usize, 16usize, 21usize, 1usize, 1usize, 52usize, 6usize, 24usize, 3usize];
const FN_723_GLOBALS: &[usize] = &[2usize, 43usize, 264usize, 37usize, 38usize, 40usize, 41usize, 31usize, 32usize, 54usize, 55usize, 47usize, 48usize, 1144usize, 224usize, 225usize, 77usize, 228usize, 242usize, 249usize, 255usize, 248usize, 22usize];
const FN_723_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 16usize, 21usize, 1usize, 5usize, 1usize, 42usize, 51usize, 2usize, 23usize, 43usize, 401usize];
const FN_724_GLOBALS: &[usize] = &[2usize, 228usize, 54usize, 56usize, 230usize, 231usize, 232usize];
const FN_724_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 299usize, 52usize, 6usize, 3usize, 5usize, 1usize, 14usize, 32usize, 4usize, 401usize];
const FN_725_GLOBALS: &[usize] = &[2usize, 218usize, 246usize, 247usize, 217usize, 77usize, 219usize, 220usize, 221usize, 222usize, 54usize];
const FN_725_CALLEES: &[usize] = &[0usize, 5usize, 398usize, 16usize, 299usize, 1usize, 32usize, 50usize, 252usize, 14usize, 2usize, 3usize, 51usize, 23usize, 21usize, 22usize, 401usize];
const FN_726_GLOBALS: &[usize] = &[2usize];
const FN_726_CALLEES: &[usize] = &[0usize, 14usize, 5usize, 9usize, 398usize, 2usize, 401usize];
const FN_727_GLOBALS: &[usize] = &[2usize, 217usize, 246usize, 77usize, 219usize, 220usize, 221usize];
const FN_727_CALLEES: &[usize] = &[0usize, 227usize, 398usize, 16usize, 299usize, 9usize, 5usize, 50usize, 1usize, 32usize, 262usize, 53usize, 23usize, 148usize, 149usize, 254usize, 22usize, 21usize];
const FN_728_GLOBALS: &[usize] = &[2usize, 224usize, 225usize, 96usize, 228usize, 242usize, 248usize, 249usize, 255usize, 95usize];
const FN_728_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 299usize, 14usize, 2usize, 32usize, 4usize, 401usize];
const FN_729_GLOBALS: &[usize] = &[2usize, 246usize, 217usize, 219usize, 77usize, 247usize, 218usize];
const FN_729_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 398usize, 8usize, 4usize, 401usize];
const FN_730_GLOBALS: &[usize] = &[2usize];
const FN_730_CALLEES: &[usize] = &[0usize, 14usize, 4usize, 82usize, 398usize, 293usize, 290usize, 2usize, 1usize, 401usize];
const FN_731_GLOBALS: &[usize] = &[2usize, 220usize, 221usize];
const FN_731_CALLEES: &[usize] = &[0usize, 14usize, 5usize, 398usize, 16usize, 299usize, 1usize, 32usize, 50usize, 252usize, 147usize, 82usize, 146usize, 2usize, 4usize, 401usize];
const FN_732_GLOBALS: &[usize] = &[2usize, 202usize, 140usize, 130usize, 265usize];
const FN_732_CALLEES: &[usize] = &[0usize, 252usize, 175usize, 398usize, 14usize, 83usize, 34usize, 0usize, 33usize, 215usize, 156usize, 290usize, 294usize, 16usize, 299usize, 10usize, 227usize, 21usize, 166usize, 9usize, 5usize, 4usize, 82usize, 148usize, 4usize, 2usize, 401usize, 1usize, 257usize, 154usize, 176usize];
const FN_733_GLOBALS: &[usize] = &[2usize, 130usize, 202usize];
const FN_733_CALLEES: &[usize] = &[0usize, 8usize, 398usize, 34usize, 0usize, 33usize, 215usize, 157usize, 290usize, 50usize];
const FN_734_GLOBALS: &[usize] = &[2usize];
const FN_734_CALLEES: &[usize] = &[0usize, 148usize];
const FN_735_GLOBALS: &[usize] = &[2usize];
const FN_735_CALLEES: &[usize] = &[0usize, 255usize, 398usize, 23usize, 263usize, 24usize, 261usize, 25usize];
const FN_736_GLOBALS: &[usize] = &[2usize, 345usize, 1144usize, 303usize, 304usize, 118usize, 57usize, 167usize, 127usize, 170usize, 202usize, 208usize, 209usize, 92usize, 71usize, 73usize, 72usize, 93usize, 119usize];
const FN_736_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 84usize, 2usize, 398usize, 21usize, 41usize, 85usize, 401usize, 8usize, 33usize, 215usize, 34usize, 0usize, 157usize, 290usize, 294usize, 234usize, 236usize, 16usize, 299usize, 4usize, 156usize, 82usize, 146usize];
const FN_737_GLOBALS: &[usize] = &[2usize, 217usize, 77usize, 228usize, 96usize, 341usize, 600usize, 54usize, 55usize, 230usize, 236usize, 227usize, 237usize, 229usize, 218usize];
const FN_737_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 398usize, 214usize, 4usize, 27usize, 401usize];
const FN_738_GLOBALS: &[usize] = &[2usize];
const FN_738_CALLEES: &[usize] = &[0usize, 147usize];
const FN_739_GLOBALS: &[usize] = &[2usize];
const FN_739_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 2usize, 77usize, 4usize, 82usize, 4usize, 401usize, 1usize, 84usize, 16usize, 147usize, 151usize, 180usize, 85usize, 2usize, 0usize, 284usize];
const FN_740_GLOBALS: &[usize] = &[2usize];
const FN_740_CALLEES: &[usize] = &[0usize, 14usize, 4usize, 0usize, 153usize, 154usize, 152usize, 2usize, 401usize, 398usize];
const FN_741_GLOBALS: &[usize] = &[2usize];
const FN_741_CALLEES: &[usize] = &[0usize, 257usize, 14usize, 152usize, 256usize, 4usize, 401usize];
const FN_742_GLOBALS: &[usize] = &[2usize, 43usize, 264usize, 342usize, 37usize, 38usize, 40usize, 41usize, 54usize, 55usize, 47usize, 48usize, 31usize, 32usize];
const FN_742_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize, 1usize, 5usize, 1usize];
const FN_743_GLOBALS: &[usize] = &[2usize, 265usize, 266usize, 228usize, 95usize, 96usize, 229usize];
const FN_743_CALLEES: &[usize] = &[0usize, 227usize, 398usize, 16usize, 21usize, 5usize, 6usize, 220usize, 10usize, 5usize, 217usize, 401usize, 14usize, 2usize, 27usize, 4usize, 32usize, 28usize];
const FN_744_GLOBALS: &[usize] = &[2usize, 265usize];
const FN_744_CALLEES: &[usize] = &[0usize, 152usize, 398usize, 34usize, 177usize, 252usize, 10usize, 290usize, 294usize, 227usize, 16usize, 21usize, 215usize, 156usize, 167usize, 9usize, 5usize, 14usize, 10usize, 5usize, 217usize, 401usize, 2usize];
const FN_745_GLOBALS: &[usize] = &[2usize];
const FN_745_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 0usize, 151usize, 154usize, 2usize, 153usize, 152usize, 82usize, 253usize, 21usize, 147usize, 10usize, 401usize];
const FN_746_GLOBALS: &[usize] = &[2usize];
const FN_746_CALLEES: &[usize] = &[0usize, 84usize, 16usize, 152usize, 77usize, 398usize, 178usize, 85usize, 2usize, 0usize, 9usize, 401usize];
const FN_747_GLOBALS: &[usize] = &[2usize];
const FN_747_CALLEES: &[usize] = &[0usize, 84usize, 16usize, 77usize, 398usize, 85usize, 2usize, 0usize, 9usize, 401usize];
const FN_748_GLOBALS: &[usize] = &[2usize];
const FN_748_CALLEES: &[usize] = &[0usize, 259usize, 11usize, 6usize, 77usize, 398usize, 0usize, 9usize, 0usize, 84usize, 81usize, 2usize, 14usize, 85usize, 2usize, 401usize, 181usize];
const FN_749_GLOBALS: &[usize] = &[2usize];
const FN_749_CALLEES: &[usize] = &[0usize, 259usize, 14usize, 84usize, 2usize, 398usize, 16usize, 0usize, 9usize, 77usize, 85usize, 401usize, 2usize];
const FN_750_GLOBALS: &[usize] = &[2usize];
const FN_750_CALLEES: &[usize] = &[0usize, 260usize, 84usize, 14usize, 85usize, 398usize, 77usize, 16usize, 81usize, 2usize, 0usize, 401usize, 2usize, 154usize, 181usize];
const FN_751_GLOBALS: &[usize] = &[2usize];
const FN_751_CALLEES: &[usize] = &[0usize, 0usize, 153usize, 152usize, 148usize];
const FN_752_GLOBALS: &[usize] = &[2usize];
const FN_752_CALLEES: &[usize] = &[0usize, 0usize, 183usize, 14usize, 176usize, 182usize, 6usize, 398usize, 2usize, 401usize, 4usize, 26usize, 259usize, 84usize, 85usize, 77usize, 2usize];
const FN_753_GLOBALS: &[usize] = &[2usize, 264usize, 43usize];
const FN_753_CALLEES: &[usize] = &[0usize, 398usize, 16usize, 21usize];
const FN_754_GLOBALS: &[usize] = &[2usize, 43usize, 264usize, 31usize, 32usize, 37usize, 38usize, 40usize, 41usize, 47usize, 48usize, 54usize, 55usize, 228usize, 229usize];
const FN_754_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 16usize, 21usize, 1usize, 5usize, 1usize, 32usize, 4usize, 254usize, 401usize];
const FN_755_GLOBALS: &[usize] = &[2usize];
const FN_755_CALLEES: &[usize] = &[0usize, 257usize, 14usize, 398usize, 154usize, 4usize, 401usize, 176usize];
const FN_756_GLOBALS: &[usize] = &[2usize];
const FN_756_CALLEES: &[usize] = &[0usize, 0usize, 153usize, 152usize, 84usize, 14usize, 85usize, 398usize, 77usize, 2usize, 401usize, 147usize, 2usize, 4usize, 12usize];
const FN_757_GLOBALS: &[usize] = &[2usize];
const FN_757_CALLEES: &[usize] = &[0usize, 259usize, 77usize, 398usize, 14usize, 2usize, 84usize, 16usize, 0usize, 2usize, 0usize, 85usize, 147usize, 401usize];
const FN_758_GLOBALS: &[usize] = &[2usize];
const FN_758_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 147usize];
const FN_759_GLOBALS: &[usize] = &[2usize];
const FN_759_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 148usize, 147usize, 12usize];
const FN_760_GLOBALS: &[usize] = &[2usize];
const FN_760_CALLEES: &[usize] = &[0usize];
const FN_761_GLOBALS: &[usize] = &[2usize];
const FN_761_CALLEES: &[usize] = &[0usize, 283usize, 398usize];
const FN_762_GLOBALS: &[usize] = &[2usize];
const FN_762_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 0usize, 34usize, 2usize, 401usize, 77usize, 65usize];
const FN_763_GLOBALS: &[usize] = &[2usize];
const FN_763_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 284usize];
const FN_764_GLOBALS: &[usize] = &[2usize];
const FN_764_CALLEES: &[usize] = &[0usize, 32usize, 398usize];
const FN_765_GLOBALS: &[usize] = &[2usize];
const FN_765_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 265usize, 25usize];
const FN_766_GLOBALS: &[usize] = &[2usize];
const FN_766_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 33usize, 284usize, 25usize];
const FN_767_GLOBALS: &[usize] = &[2usize];
const FN_767_CALLEES: &[usize] = &[0usize, 67usize, 398usize, 14usize, 77usize, 299usize, 312usize, 2usize, 401usize, 32usize, 1usize, 2usize, 298usize, 65usize];
const FN_768_GLOBALS: &[usize] = &[2usize];
const FN_768_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 75usize, 33usize, 2usize, 284usize];
const FN_769_GLOBALS: &[usize] = &[2usize];
const FN_769_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 75usize, 33usize, 4usize, 5usize, 86usize, 290usize];
const FN_770_GLOBALS: &[usize] = &[2usize];
const FN_770_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 75usize, 33usize, 4usize, 5usize, 86usize, 290usize];
const FN_771_GLOBALS: &[usize] = &[2usize];
const FN_771_CALLEES: &[usize] = &[0usize, 266usize, 77usize, 398usize, 312usize, 25usize];
const FN_772_GLOBALS: &[usize] = &[2usize];
const FN_772_CALLEES: &[usize] = &[0usize, 269usize, 77usize, 398usize, 312usize, 25usize, 266usize];
const FN_773_GLOBALS: &[usize] = &[2usize];
const FN_773_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 312usize, 25usize];
const FN_774_GLOBALS: &[usize] = &[2usize, 20usize];
const FN_774_CALLEES: &[usize] = &[0usize, 398usize, 298usize, 185usize, 290usize];
const FN_775_GLOBALS: &[usize] = &[2usize, 20usize];
const FN_775_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 33usize, 284usize, 266usize, 54usize, 269usize, 65usize, 2usize, 298usize, 186usize, 290usize, 185usize, 25usize, 270usize, 401usize];
const FN_776_GLOBALS: &[usize] = &[2usize];
const FN_776_CALLEES: &[usize] = &[0usize, 77usize, 398usize];
const FN_777_GLOBALS: &[usize] = &[2usize];
const FN_777_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 299usize];
const FN_778_GLOBALS: &[usize] = &[2usize];
const FN_778_CALLEES: &[usize] = &[0usize, 398usize, 185usize, 25usize, 77usize, 312usize];
const FN_779_GLOBALS: &[usize] = &[2usize];
const FN_779_CALLEES: &[usize] = &[0usize, 398usize, 185usize, 25usize];
const FN_780_GLOBALS: &[usize] = &[2usize];
const FN_780_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 265usize, 32usize, 312usize, 299usize, 65usize];
const FN_781_GLOBALS: &[usize] = &[2usize];
const FN_781_CALLEES: &[usize] = &[0usize, 398usize, 28usize];
const FN_782_GLOBALS: &[usize] = &[2usize, 20usize];
const FN_782_CALLEES: &[usize] = &[0usize, 55usize, 77usize, 398usize, 299usize, 266usize, 185usize, 290usize, 274usize];
const FN_783_GLOBALS: &[usize] = &[2usize];
const FN_783_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 67usize, 185usize];
const FN_784_GLOBALS: &[usize] = &[2usize];
const FN_784_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 312usize, 299usize];
const FN_785_GLOBALS: &[usize] = &[2usize];
const FN_785_CALLEES: &[usize] = &[0usize, 265usize, 398usize, 299usize];
const FN_786_GLOBALS: &[usize] = &[2usize];
const FN_786_CALLEES: &[usize] = &[0usize, 398usize, 267usize, 14usize, 77usize, 265usize, 299usize, 312usize, 1usize, 2usize, 275usize, 32usize, 401usize];
const FN_787_GLOBALS: &[usize] = &[2usize];
const FN_787_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 266usize, 55usize, 5usize, 188usize, 298usize, 312usize];
const FN_788_GLOBALS: &[usize] = &[2usize];
const FN_788_CALLEES: &[usize] = &[0usize, 6usize, 77usize, 398usize, 266usize, 55usize, 5usize];
const FN_789_GLOBALS: &[usize] = &[2usize];
const FN_789_CALLEES: &[usize] = &[0usize, 6usize, 77usize, 398usize, 266usize, 55usize, 5usize];
const FN_790_GLOBALS: &[usize] = &[2usize];
const FN_790_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 312usize, 32usize, 65usize, 298usize];
const FN_791_GLOBALS: &[usize] = &[2usize];
const FN_791_CALLEES: &[usize] = &[0usize, 398usize, 32usize, 185usize, 266usize];
const FN_792_GLOBALS: &[usize] = &[2usize];
const FN_792_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 2usize, 401usize, 63usize, 67usize];
const FN_793_GLOBALS: &[usize] = &[2usize];
const FN_793_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 277usize, 57usize, 5usize, 266usize, 55usize, 271usize];
const FN_794_GLOBALS: &[usize] = &[2usize, 1168usize];
const FN_794_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 67usize, 27usize, 2usize, 401usize, 63usize];
const FN_795_GLOBALS: &[usize] = &[2usize, 20usize];
const FN_795_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 294usize, 283usize, 162usize, 2usize, 266usize, 28usize, 290usize, 401usize];
const FN_796_GLOBALS: &[usize] = &[2usize, 20usize, 0usize];
const FN_796_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 4usize, 294usize, 77usize, 398usize, 8usize, 162usize, 2usize, 312usize, 299usize, 5usize, 271usize, 266usize, 290usize, 55usize, 28usize, 185usize, 27usize, 1usize, 56usize, 401usize];
const FN_797_GLOBALS: &[usize] = &[2usize, 1usize];
const FN_797_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 266usize, 55usize, 5usize, 271usize, 0usize, 273usize, 8usize, 162usize, 2usize, 272usize, 0usize, 401usize];
const FN_798_GLOBALS: &[usize] = &[2usize, 18usize, 19usize, 20usize];
const FN_798_CALLEES: &[usize] = &[0usize, 67usize, 398usize, 25usize, 185usize];
const FN_799_GLOBALS: &[usize] = &[2usize];
const FN_799_CALLEES: &[usize] = &[0usize, 268usize, 14usize, 67usize, 2usize, 401usize, 187usize, 14usize, 29usize, 283usize, 189usize, 398usize, 77usize, 266usize, 55usize, 5usize, 65usize, 298usize, 185usize, 188usize, 276usize, 1usize];
const FN_800_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_800_CALLEES: &[usize] = &[0usize, 30usize];
const FN_801_GLOBALS: &[usize] = &[2usize, 19usize];
const FN_801_CALLEES: &[usize] = &[0usize, 30usize];
const FN_802_GLOBALS: &[usize] = &[2usize, 20usize];
const FN_802_CALLEES: &[usize] = &[0usize, 30usize];
const FN_803_GLOBALS: &[usize] = &[2usize];
const FN_803_CALLEES: &[usize] = &[0usize, 67usize];
const FN_804_GLOBALS: &[usize] = &[2usize];
const FN_804_CALLEES: &[usize] = &[0usize, 67usize, 77usize, 398usize, 312usize];
const FN_805_GLOBALS: &[usize] = &[2usize];
const FN_805_CALLEES: &[usize] = &[0usize, 67usize, 77usize, 398usize, 312usize];
const FN_806_GLOBALS: &[usize] = &[2usize];
const FN_806_CALLEES: &[usize] = &[0usize, 67usize, 32usize, 398usize, 65usize];
const FN_807_GLOBALS: &[usize] = &[2usize];
const FN_807_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 2usize, 401usize, 63usize];
const FN_808_GLOBALS: &[usize] = &[2usize];
const FN_808_CALLEES: &[usize] = &[0usize, 398usize, 59usize];
const FN_809_GLOBALS: &[usize] = &[2usize];
const FN_809_CALLEES: &[usize] = &[0usize, 398usize, 284usize, 14usize, 4usize, 16usize, 2usize, 6usize, 34usize, 2usize, 22usize, 401usize, 77usize];
const FN_810_GLOBALS: &[usize] = &[2usize];
const FN_810_CALLEES: &[usize] = &[0usize, 398usize, 295usize, 293usize, 2usize, 34usize];
const FN_811_GLOBALS: &[usize] = &[2usize, 22usize, 596usize, 25usize, 23usize, 26usize, 27usize];
const FN_811_CALLEES: &[usize] = &[0usize, 24usize, 21usize, 398usize, 25usize, 23usize, 1usize, 15usize, 13usize];
const FN_812_GLOBALS: &[usize] = &[2usize, 62usize];
const FN_812_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 33usize, 284usize, 2usize, 3usize, 5usize, 279usize, 4usize, 60usize, 114usize, 168usize, 67usize, 7usize, 401usize];
const FN_813_GLOBALS: &[usize] = &[2usize];
const FN_813_CALLEES: &[usize] = &[0usize, 14usize, 33usize, 398usize, 284usize, 4usize, 2usize, 4usize, 5usize, 280usize, 2usize, 401usize];
const FN_814_GLOBALS: &[usize] = &[2usize];
const FN_814_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 34usize, 2usize, 401usize, 193usize, 398usize, 4usize, 65usize];
const FN_815_GLOBALS: &[usize] = &[2usize];
const FN_815_CALLEES: &[usize] = &[0usize, 281usize, 193usize, 14usize, 398usize, 2usize, 4usize, 401usize, 65usize];
const FN_816_GLOBALS: &[usize] = &[2usize, 43usize, 31usize, 32usize];
const FN_816_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 24usize, 21usize, 2usize, 37usize, 32usize, 401usize];
const FN_817_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_817_CALLEES: &[usize] = &[0usize, 14usize, 31usize, 398usize, 282usize, 6usize, 2usize, 401usize];
const FN_818_GLOBALS: &[usize] = &[2usize];
const FN_818_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 4usize, 401usize];
const FN_819_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_819_CALLEES: &[usize] = &[0usize, 14usize, 27usize, 283usize, 6usize, 2usize, 401usize];
const FN_820_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_820_CALLEES: &[usize] = &[0usize, 398usize, 162usize, 77usize, 7usize, 6usize, 9usize, 32usize];
const FN_821_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_821_CALLEES: &[usize] = &[0usize, 282usize, 6usize, 7usize, 398usize, 162usize, 9usize, 26usize, 7usize];
const FN_822_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_822_CALLEES: &[usize] = &[0usize, 283usize, 6usize, 7usize, 398usize, 162usize, 9usize, 284usize, 28usize, 7usize];
const FN_823_GLOBALS: &[usize] = &[2usize];
const FN_823_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 284usize];
const FN_824_GLOBALS: &[usize] = &[2usize];
const FN_824_CALLEES: &[usize] = &[0usize, 67usize, 77usize, 398usize, 285usize, 32usize, 65usize];
const FN_825_GLOBALS: &[usize] = &[2usize];
const FN_825_CALLEES: &[usize] = &[0usize, 67usize, 77usize, 398usize, 285usize, 32usize, 65usize];
const FN_826_GLOBALS: &[usize] = &[2usize];
const FN_826_CALLEES: &[usize] = &[0usize, 67usize, 14usize, 77usize, 398usize, 285usize, 32usize, 65usize, 2usize, 401usize];
const FN_827_GLOBALS: &[usize] = &[2usize];
const FN_827_CALLEES: &[usize] = &[0usize, 67usize, 32usize, 398usize, 298usize];
const FN_828_GLOBALS: &[usize] = &[2usize];
const FN_828_CALLEES: &[usize] = &[0usize, 67usize, 32usize, 398usize, 298usize];
const FN_829_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_829_CALLEES: &[usize] = &[0usize, 9usize, 286usize, 2usize, 398usize, 162usize, 287usize, 194usize, 6usize, 67usize, 299usize, 59usize, 77usize, 312usize, 14usize, 288usize, 2usize, 401usize, 63usize];
const FN_830_GLOBALS: &[usize] = &[2usize];
const FN_830_CALLEES: &[usize] = &[0usize, 14usize, 1usize, 2usize, 9usize, 398usize, 156usize, 162usize, 401usize, 63usize];
const FN_831_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_831_CALLEES: &[usize] = &[0usize, 14usize, 1usize, 2usize, 172usize, 398usize, 162usize, 401usize, 63usize, 6usize, 2usize];
const FN_832_GLOBALS: &[usize] = &[2usize];
const FN_832_CALLEES: &[usize] = &[0usize, 398usize, 194usize, 67usize, 77usize, 312usize, 32usize, 65usize];
const FN_833_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_833_CALLEES: &[usize] = &[0usize, 268usize, 77usize, 398usize, 6usize, 195usize, 67usize, 312usize, 290usize, 194usize, 2usize];
const FN_834_GLOBALS: &[usize] = &[2usize];
const FN_834_CALLEES: &[usize] = &[0usize, 8usize, 398usize, 162usize];
const FN_835_GLOBALS: &[usize] = &[2usize];
const FN_835_CALLEES: &[usize] = &[0usize, 14usize, 174usize, 2usize, 398usize, 401usize, 63usize];
const FN_836_GLOBALS: &[usize] = &[2usize];
const FN_836_CALLEES: &[usize] = &[0usize, 398usize];
const FN_837_GLOBALS: &[usize] = &[2usize];
const FN_837_CALLEES: &[usize] = &[0usize, 67usize, 398usize, 77usize, 33usize, 5usize, 3usize, 6usize, 284usize];
const FN_838_GLOBALS: &[usize] = &[2usize];
const FN_838_CALLEES: &[usize] = &[0usize, 294usize];
const FN_839_GLOBALS: &[usize] = &[2usize];
const FN_839_CALLEES: &[usize] = &[0usize, 298usize, 398usize];
const FN_840_GLOBALS: &[usize] = &[2usize];
const FN_840_CALLEES: &[usize] = &[0usize, 299usize, 398usize];
const FN_841_GLOBALS: &[usize] = &[2usize];
const FN_841_CALLEES: &[usize] = &[0usize, 299usize, 398usize];
const FN_842_GLOBALS: &[usize] = &[2usize];
const FN_842_CALLEES: &[usize] = &[0usize, 317usize, 298usize, 398usize];
const FN_843_GLOBALS: &[usize] = &[2usize];
const FN_843_CALLEES: &[usize] = &[0usize, 317usize, 298usize, 398usize];
const FN_844_GLOBALS: &[usize] = &[2usize];
const FN_844_CALLEES: &[usize] = &[0usize, 317usize, 298usize, 398usize];
const FN_845_GLOBALS: &[usize] = &[2usize];
const FN_845_CALLEES: &[usize] = &[0usize, 317usize, 298usize, 398usize];
const FN_846_GLOBALS: &[usize] = &[2usize];
const FN_846_CALLEES: &[usize] = &[0usize, 398usize];
const FN_847_GLOBALS: &[usize] = &[2usize];
const FN_847_CALLEES: &[usize] = &[0usize, 398usize];
const FN_848_GLOBALS: &[usize] = &[2usize];
const FN_848_CALLEES: &[usize] = &[0usize, 294usize, 398usize, 283usize, 292usize, 162usize, 196usize, 296usize, 297usize, 156usize, 198usize, 197usize, 201usize, 199usize, 200usize, 202usize];
const FN_849_GLOBALS: &[usize] = &[2usize];
const FN_849_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 32usize, 2usize, 401usize, 2usize];
const FN_850_GLOBALS: &[usize] = &[2usize];
const FN_850_CALLEES: &[usize] = &[0usize, 398usize, 31usize, 15usize, 174usize, 292usize, 162usize];
const FN_851_GLOBALS: &[usize] = &[2usize];
const FN_851_CALLEES: &[usize] = &[0usize, 318usize];
const FN_852_GLOBALS: &[usize] = &[2usize];
const FN_852_CALLEES: &[usize] = &[0usize];
const FN_853_GLOBALS: &[usize] = &[2usize];
const FN_853_CALLEES: &[usize] = &[0usize, 398usize, 203usize, 283usize, 199usize, 201usize, 34usize, 200usize, 202usize, 35usize];
const FN_854_GLOBALS: &[usize] = &[2usize];
const FN_854_CALLEES: &[usize] = &[0usize, 33usize, 398usize];
const FN_855_GLOBALS: &[usize] = &[2usize];
const FN_855_CALLEES: &[usize] = &[0usize, 33usize, 398usize];
const FN_856_GLOBALS: &[usize] = &[2usize];
const FN_856_CALLEES: &[usize] = &[0usize, 398usize, 33usize];
const FN_857_GLOBALS: &[usize] = &[2usize];
const FN_857_CALLEES: &[usize] = &[0usize, 298usize];
const FN_858_GLOBALS: &[usize] = &[2usize];
const FN_858_CALLEES: &[usize] = &[0usize, 299usize, 204usize];
const FN_859_GLOBALS: &[usize] = &[2usize];
const FN_859_CALLEES: &[usize] = &[0usize, 205usize, 398usize, 174usize, 292usize, 283usize, 162usize];
const FN_860_GLOBALS: &[usize] = &[2usize, 1136usize, 1137usize, 1138usize];
const FN_860_CALLEES: &[usize] = &[0usize, 398usize, 77usize, 205usize, 174usize, 292usize, 162usize, 290usize, 294usize, 283usize, 165usize, 319usize, 298usize, 201usize, 199usize, 204usize, 200usize, 202usize];
const FN_861_GLOBALS: &[usize] = &[2usize];
const FN_861_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 4usize, 401usize];
const FN_862_GLOBALS: &[usize] = &[2usize];
const FN_862_CALLEES: &[usize] = &[0usize, 14usize, 199usize, 300usize, 4usize, 201usize, 200usize, 202usize, 401usize];
const FN_863_GLOBALS: &[usize] = &[2usize];
const FN_863_CALLEES: &[usize] = &[0usize, 318usize];
const FN_864_GLOBALS: &[usize] = &[2usize];
const FN_864_CALLEES: &[usize] = &[0usize, 14usize, 318usize, 398usize, 2usize, 401usize];
const FN_865_GLOBALS: &[usize] = &[2usize];
const FN_865_CALLEES: &[usize] = &[0usize, 207usize, 290usize, 398usize, 283usize, 63usize, 162usize, 37usize, 206usize];
const FN_866_GLOBALS: &[usize] = &[2usize];
const FN_866_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 2usize, 401usize, 207usize, 290usize, 16usize];
const FN_867_GLOBALS: &[usize] = &[2usize];
const FN_867_CALLEES: &[usize] = &[0usize, 141usize, 142usize, 398usize, 156usize, 292usize, 162usize];
const FN_868_GLOBALS: &[usize] = &[2usize];
const FN_868_CALLEES: &[usize] = &[0usize, 319usize, 398usize, 165usize];
const FN_869_GLOBALS: &[usize] = &[2usize];
const FN_869_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 319usize, 203usize, 283usize, 201usize, 199usize, 18usize, 200usize, 202usize, 19usize];
const FN_870_GLOBALS: &[usize] = &[2usize];
const FN_870_CALLEES: &[usize] = &[0usize, 17usize, 398usize];
const FN_871_GLOBALS: &[usize] = &[2usize];
const FN_871_CALLEES: &[usize] = &[0usize, 17usize, 398usize];
const FN_872_GLOBALS: &[usize] = &[2usize];
const FN_872_CALLEES: &[usize] = &[0usize, 398usize, 17usize];
const FN_873_GLOBALS: &[usize] = &[2usize];
const FN_873_CALLEES: &[usize] = &[0usize];
const FN_874_GLOBALS: &[usize] = &[2usize];
const FN_874_CALLEES: &[usize] = &[0usize];
const FN_875_GLOBALS: &[usize] = &[2usize];
const FN_875_CALLEES: &[usize] = &[0usize, 302usize, 398usize, 165usize, 319usize];
const FN_876_GLOBALS: &[usize] = &[2usize];
const FN_876_CALLEES: &[usize] = &[0usize, 304usize, 398usize, 165usize, 319usize];
const FN_877_GLOBALS: &[usize] = &[2usize];
const FN_877_CALLEES: &[usize] = &[0usize, 319usize, 398usize, 165usize, 135usize, 305usize];
const FN_878_GLOBALS: &[usize] = &[2usize];
const FN_878_CALLEES: &[usize] = &[0usize, 398usize, 298usize, 165usize, 14usize, 2usize, 401usize];
const FN_879_GLOBALS: &[usize] = &[2usize];
const FN_879_CALLEES: &[usize] = &[0usize];
const FN_880_GLOBALS: &[usize] = &[2usize];
const FN_880_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 8usize, 209usize];
const FN_881_GLOBALS: &[usize] = &[2usize];
const FN_881_CALLEES: &[usize] = &[0usize, 8usize, 398usize, 292usize, 8usize, 162usize, 77usize, 209usize, 174usize];
const FN_882_GLOBALS: &[usize] = &[2usize];
const FN_882_CALLEES: &[usize] = &[0usize, 298usize];
const FN_883_GLOBALS: &[usize] = &[2usize];
const FN_883_CALLEES: &[usize] = &[0usize, 298usize];
const FN_884_GLOBALS: &[usize] = &[2usize];
const FN_884_CALLEES: &[usize] = &[0usize, 212usize, 213usize, 298usize];
const FN_885_GLOBALS: &[usize] = &[2usize];
const FN_885_CALLEES: &[usize] = &[0usize, 14usize, 306usize, 2usize, 401usize];
const FN_886_GLOBALS: &[usize] = &[2usize];
const FN_886_CALLEES: &[usize] = &[0usize, 214usize, 398usize, 162usize, 212usize, 213usize, 298usize, 307usize, 322usize, 14usize, 283usize, 2usize, 401usize, 299usize];
const FN_887_GLOBALS: &[usize] = &[2usize, 1116usize];
const FN_887_CALLEES: &[usize] = &[0usize, 290usize];
const FN_888_GLOBALS: &[usize] = &[2usize, 1105usize, 1104usize, 1106usize, 1107usize, 1108usize];
const FN_888_CALLEES: &[usize] = &[0usize, 290usize, 398usize, 77usize, 14usize, 2usize, 8usize, 162usize, 136usize, 401usize, 167usize];
const FN_889_GLOBALS: &[usize] = &[2usize];
const FN_889_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 2usize, 2usize, 401usize];
const FN_890_GLOBALS: &[usize] = &[2usize];
const FN_890_CALLEES: &[usize] = &[0usize, 398usize];
const FN_891_GLOBALS: &[usize] = &[2usize];
const FN_891_CALLEES: &[usize] = &[0usize, 310usize, 398usize];
const FN_892_GLOBALS: &[usize] = &[2usize];
const FN_892_CALLEES: &[usize] = &[0usize, 298usize, 398usize];
const FN_893_GLOBALS: &[usize] = &[2usize];
const FN_893_CALLEES: &[usize] = &[0usize, 298usize, 398usize];
const FN_894_GLOBALS: &[usize] = &[2usize];
const FN_894_CALLEES: &[usize] = &[0usize, 298usize, 398usize];
const FN_895_GLOBALS: &[usize] = &[2usize];
const FN_895_CALLEES: &[usize] = &[0usize, 299usize, 398usize];
const FN_896_GLOBALS: &[usize] = &[2usize];
const FN_896_CALLEES: &[usize] = &[0usize, 216usize, 217usize, 298usize];
const FN_897_GLOBALS: &[usize] = &[2usize];
const FN_897_CALLEES: &[usize] = &[0usize, 208usize, 398usize, 299usize, 156usize, 292usize, 162usize, 283usize];
const FN_898_GLOBALS: &[usize] = &[2usize];
const FN_898_CALLEES: &[usize] = &[0usize];
const FN_899_GLOBALS: &[usize] = &[2usize];
const FN_899_CALLEES: &[usize] = &[0usize, 398usize];
const FN_900_GLOBALS: &[usize] = &[2usize];
const FN_900_CALLEES: &[usize] = &[0usize, 306usize, 398usize, 14usize, 2usize, 401usize];
const FN_901_GLOBALS: &[usize] = &[2usize];
const FN_901_CALLEES: &[usize] = &[0usize, 398usize, 199usize, 283usize];
const FN_902_GLOBALS: &[usize] = &[2usize];
const FN_902_CALLEES: &[usize] = &[0usize, 398usize, 200usize, 283usize];
const FN_903_GLOBALS: &[usize] = &[2usize];
const FN_903_CALLEES: &[usize] = &[0usize, 398usize, 201usize, 283usize];
const FN_904_GLOBALS: &[usize] = &[2usize];
const FN_904_CALLEES: &[usize] = &[0usize, 398usize, 202usize, 283usize];
const FN_905_GLOBALS: &[usize] = &[2usize];
const FN_905_CALLEES: &[usize] = &[0usize, 222usize, 398usize, 223usize, 224usize, 225usize, 283usize, 14usize, 310usize, 312usize, 162usize, 32usize, 31usize, 221usize, 2usize, 401usize, 2usize];
const FN_906_GLOBALS: &[usize] = &[2usize, 1137usize];
const FN_906_CALLEES: &[usize] = &[0usize, 295usize, 398usize, 292usize, 162usize, 215usize, 32usize, 310usize, 7usize];
const FN_907_GLOBALS: &[usize] = &[2usize];
const FN_907_CALLEES: &[usize] = &[0usize, 311usize, 294usize, 398usize, 292usize, 162usize, 312usize, 41usize, 220usize, 283usize, 216usize, 298usize, 217usize, 77usize, 322usize, 293usize, 14usize, 2usize, 401usize, 21usize];
const FN_908_GLOBALS: &[usize] = &[2usize];
const FN_908_CALLEES: &[usize] = &[0usize, 41usize, 398usize, 220usize, 292usize, 162usize, 283usize, 222usize, 223usize, 294usize, 224usize, 225usize];
const FN_909_GLOBALS: &[usize] = &[2usize];
const FN_909_CALLEES: &[usize] = &[0usize, 14usize, 298usize, 398usize, 221usize, 2usize, 219usize, 283usize, 311usize, 401usize, 77usize, 292usize, 162usize, 294usize, 20usize];
const FN_910_GLOBALS: &[usize] = &[2usize];
const FN_910_CALLEES: &[usize] = &[0usize, 398usize, 63usize, 218usize, 292usize, 162usize, 22usize];
const FN_911_GLOBALS: &[usize] = &[2usize];
const FN_911_CALLEES: &[usize] = &[0usize, 299usize, 398usize, 156usize, 292usize, 162usize, 283usize];
const FN_912_GLOBALS: &[usize] = &[2usize];
const FN_912_CALLEES: &[usize] = &[0usize, 398usize];
const FN_913_GLOBALS: &[usize] = &[2usize];
const FN_913_CALLEES: &[usize] = &[0usize, 294usize, 398usize, 292usize, 162usize, 220usize, 9usize, 283usize];
const FN_914_GLOBALS: &[usize] = &[2usize];
const FN_914_CALLEES: &[usize] = &[0usize, 398usize, 292usize, 162usize, 1usize];
const FN_915_GLOBALS: &[usize] = &[2usize];
const FN_915_CALLEES: &[usize] = &[0usize, 298usize];
const FN_916_GLOBALS: &[usize] = &[2usize];
const FN_916_CALLEES: &[usize] = &[0usize, 226usize, 398usize, 14usize, 215usize, 165usize, 319usize, 162usize, 32usize, 2usize, 401usize, 2usize, 283usize, 294usize, 292usize, 227usize, 10usize];
const FN_917_GLOBALS: &[usize] = &[2usize, 1137usize, 1136usize];
const FN_917_CALLEES: &[usize] = &[0usize, 310usize, 301usize, 398usize, 7usize, 313usize, 283usize, 23usize, 36usize, 162usize, 223usize, 224usize, 225usize];
const FN_918_GLOBALS: &[usize] = &[2usize, 1137usize];
const FN_918_CALLEES: &[usize] = &[0usize, 294usize, 398usize, 292usize, 162usize, 220usize, 165usize, 319usize, 174usize, 215usize, 32usize, 310usize, 7usize, 204usize, 36usize, 9usize, 283usize, 313usize, 23usize];
const FN_919_GLOBALS: &[usize] = &[2usize];
const FN_919_CALLEES: &[usize] = &[0usize, 215usize, 310usize, 398usize, 14usize, 294usize, 292usize, 162usize, 165usize, 319usize, 227usize, 283usize, 32usize, 7usize, 36usize, 2usize, 401usize, 2usize];
const FN_920_GLOBALS: &[usize] = &[2usize, 1136usize, 1137usize];
const FN_920_CALLEES: &[usize] = &[0usize, 294usize, 398usize, 292usize, 162usize, 216usize, 298usize, 215usize, 310usize, 32usize, 7usize, 24usize, 77usize, 217usize, 283usize, 322usize, 293usize, 9usize, 308usize, 14usize, 2usize, 401usize, 313usize, 23usize];
const FN_921_GLOBALS: &[usize] = &[2usize];
const FN_921_CALLEES: &[usize] = &[0usize, 229usize, 398usize, 230usize, 222usize, 223usize, 224usize, 225usize];
const FN_922_GLOBALS: &[usize] = &[2usize];
const FN_922_CALLEES: &[usize] = &[0usize, 398usize];
const FN_923_GLOBALS: &[usize] = &[2usize];
const FN_923_CALLEES: &[usize] = &[0usize, 10usize, 398usize];
const FN_924_GLOBALS: &[usize] = &[2usize];
const FN_924_CALLEES: &[usize] = &[0usize, 9usize];
const FN_925_GLOBALS: &[usize] = &[2usize];
const FN_925_CALLEES: &[usize] = &[0usize, 398usize];
const FN_926_GLOBALS: &[usize] = &[2usize];
const FN_926_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 2usize, 401usize];
const FN_927_GLOBALS: &[usize] = &[2usize];
const FN_927_CALLEES: &[usize] = &[0usize, 14usize, 9usize, 2usize, 401usize, 398usize];
const FN_928_GLOBALS: &[usize] = &[2usize, 1143usize, 1142usize];
const FN_928_CALLEES: &[usize] = &[0usize, 14usize, 63usize, 290usize, 398usize, 2usize, 59usize, 401usize];
const FN_929_GLOBALS: &[usize] = &[2usize];
const FN_929_CALLEES: &[usize] = &[0usize, 398usize];
const FN_930_GLOBALS: &[usize] = &[2usize];
const FN_930_CALLEES: &[usize] = &[0usize, 398usize];
const FN_931_GLOBALS: &[usize] = &[2usize];
const FN_931_CALLEES: &[usize] = &[0usize, 398usize];
const FN_932_GLOBALS: &[usize] = &[2usize];
const FN_932_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 298usize];
const FN_933_GLOBALS: &[usize] = &[2usize];
const FN_933_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 298usize];
const FN_934_GLOBALS: &[usize] = &[2usize];
const FN_934_CALLEES: &[usize] = &[0usize, 235usize, 236usize, 220usize];
const FN_935_GLOBALS: &[usize] = &[2usize];
const FN_935_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 283usize, 2usize, 401usize];
const FN_936_GLOBALS: &[usize] = &[2usize];
const FN_936_CALLEES: &[usize] = &[0usize, 215usize, 32usize, 398usize, 165usize, 319usize, 292usize, 162usize, 310usize, 7usize];
const FN_937_GLOBALS: &[usize] = &[2usize, 285usize, 292usize, 300usize, 297usize, 298usize, 299usize, 311usize, 350usize, 359usize];
const FN_937_CALLEES: &[usize] = &[0usize, 178usize, 21usize];
const FN_938_GLOBALS: &[usize] = &[2usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 328usize, 329usize, 331usize, 338usize, 339usize, 352usize, 357usize, 358usize];
const FN_938_CALLEES: &[usize] = &[0usize, 179usize, 21usize, 176usize];
const FN_939_GLOBALS: &[usize] = &[2usize, 1100usize];
const FN_939_CALLEES: &[usize] = &[0usize, 290usize, 398usize, 14usize, 4usize, 401usize];
const FN_940_GLOBALS: &[usize] = &[2usize, 1080usize, 1082usize, 1100usize, 1117usize, 1081usize, 1083usize, 1084usize, 1091usize, 1085usize, 1088usize, 1116usize, 1123usize, 1122usize, 1089usize, 1090usize, 1092usize, 1093usize, 1094usize, 1096usize, 1098usize, 1124usize, 1125usize, 1112usize, 1119usize, 1120usize, 1121usize, 1099usize, 1108usize, 1107usize, 1106usize, 1105usize, 1104usize, 1101usize, 1102usize, 1103usize, 1110usize, 1111usize, 1113usize, 1114usize, 1115usize, 1118usize];
const FN_940_CALLEES: &[usize] = &[0usize, 290usize, 398usize, 283usize, 292usize, 162usize, 239usize, 85usize, 240usize, 60usize];
const FN_941_GLOBALS: &[usize] = &[2usize];
const FN_941_CALLEES: &[usize] = &[0usize, 298usize];
const FN_942_GLOBALS: &[usize] = &[2usize];
const FN_942_CALLEES: &[usize] = &[0usize, 14usize, 298usize, 398usize, 2usize, 401usize];
const FN_943_GLOBALS: &[usize] = &[2usize];
const FN_943_CALLEES: &[usize] = &[0usize, 242usize, 290usize, 398usize, 283usize, 162usize, 43usize, 298usize];
const FN_944_GLOBALS: &[usize] = &[2usize];
const FN_944_CALLEES: &[usize] = &[0usize, 14usize, 315usize, 298usize, 2usize, 398usize, 312usize, 401usize, 44usize];
const FN_945_GLOBALS: &[usize] = &[2usize, 1107usize, 1119usize, 1120usize, 1121usize];
const FN_945_CALLEES: &[usize] = &[0usize, 14usize, 290usize, 2usize, 4usize, 401usize];
const FN_946_GLOBALS: &[usize] = &[2usize];
const FN_946_CALLEES: &[usize] = &[0usize, 323usize];
const FN_947_GLOBALS: &[usize] = &[2usize];
const FN_947_CALLEES: &[usize] = &[0usize, 215usize, 14usize, 32usize, 2usize, 401usize, 398usize, 77usize, 308usize, 317usize, 324usize, 243usize, 283usize];
const FN_948_GLOBALS: &[usize] = &[2usize];
const FN_948_CALLEES: &[usize] = &[0usize, 398usize];
const FN_949_GLOBALS: &[usize] = &[2usize];
const FN_949_CALLEES: &[usize] = &[0usize, 167usize, 398usize, 172usize];
const FN_950_GLOBALS: &[usize] = &[2usize, 1080usize, 1081usize, 1084usize, 1085usize, 1091usize, 1100usize, 1113usize, 1114usize, 1116usize, 1117usize, 1118usize];
const FN_950_CALLEES: &[usize] = &[0usize, 290usize, 77usize, 398usize];
const FN_951_GLOBALS: &[usize] = &[2usize, 1082usize, 1083usize, 1086usize, 1087usize, 1088usize, 1089usize, 1112usize, 1105usize, 1118usize];
const FN_951_CALLEES: &[usize] = &[0usize, 321usize, 290usize, 77usize, 398usize];
const FN_952_GLOBALS: &[usize] = &[2usize, 1117usize, 1108usize];
const FN_952_CALLEES: &[usize] = &[0usize, 290usize];
const FN_953_GLOBALS: &[usize] = &[2usize, 1109usize, 1110usize, 1111usize, 1112usize, 1104usize, 1108usize, 1118usize];
const FN_953_CALLEES: &[usize] = &[0usize, 290usize, 77usize, 398usize];
const FN_954_GLOBALS: &[usize] = &[2usize, 1104usize, 1105usize, 1108usize, 1106usize, 1107usize, 1101usize, 1102usize, 1109usize];
const FN_954_CALLEES: &[usize] = &[0usize, 290usize, 398usize, 77usize, 14usize, 174usize, 162usize, 2usize, 45usize, 401usize, 63usize, 136usize, 319usize, 320usize, 2usize, 324usize, 323usize, 26usize];
const FN_955_GLOBALS: &[usize] = &[2usize, 1110usize, 1111usize, 1113usize, 1114usize, 1116usize, 1117usize, 1115usize, 1119usize, 1120usize, 1121usize, 1122usize, 1123usize, 1124usize, 1125usize, 1112usize, 1118usize];
const FN_955_CALLEES: &[usize] = &[0usize, 290usize, 398usize, 162usize, 77usize, 319usize, 45usize, 175usize, 176usize, 177usize, 174usize];
const FN_956_GLOBALS: &[usize] = &[2usize, 1080usize, 1081usize, 1082usize, 2usize, 1083usize, 1084usize, 1086usize, 1087usize, 1088usize, 1089usize, 1090usize, 1091usize, 1092usize, 1093usize, 1094usize, 1085usize, 1095usize, 1096usize, 1097usize, 1098usize, 1099usize, 1100usize, 1101usize, 1102usize, 1103usize];
const FN_956_CALLEES: &[usize] = &[0usize, 290usize, 398usize, 162usize, 171usize, 282usize, 6usize, 2usize, 283usize, 77usize, 156usize, 174usize, 14usize, 2usize, 401usize, 63usize, 172usize, 319usize, 8usize, 25usize];
const FN_957_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_957_CALLEES: &[usize] = &[0usize, 174usize, 398usize, 162usize, 6usize, 7usize, 9usize];
const FN_958_GLOBALS: &[usize] = &[2usize, 1108usize];
const FN_958_CALLEES: &[usize] = &[0usize, 290usize, 9usize, 398usize, 162usize, 5usize, 8usize];
const FN_959_GLOBALS: &[usize] = &[2usize, 1104usize, 1108usize];
const FN_959_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 162usize, 290usize, 77usize, 4usize, 9usize, 8usize];
const FN_960_GLOBALS: &[usize] = &[2usize, 1108usize, 2usize];
const FN_960_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 174usize, 7usize, 294usize, 45usize, 162usize, 7usize, 6usize, 3usize, 9usize, 4usize, 8usize];
const FN_961_GLOBALS: &[usize] = &[2usize, 2usize, 1108usize];
const FN_961_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 0usize, 162usize, 174usize, 45usize, 7usize, 6usize, 3usize, 9usize, 8usize, 290usize, 5usize];
const FN_962_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_962_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 9usize, 162usize, 77usize, 6usize, 321usize, 45usize, 8usize];
const FN_963_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_963_CALLEES: &[usize] = &[0usize, 7usize, 6usize, 398usize, 9usize, 162usize, 322usize, 45usize, 8usize];
const FN_964_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_964_CALLEES: &[usize] = &[0usize, 398usize, 45usize, 7usize, 6usize, 162usize, 9usize, 8usize];
const FN_965_GLOBALS: &[usize] = &[2usize, 1101usize, 1102usize, 1103usize, 1108usize];
const FN_965_CALLEES: &[usize] = &[0usize, 290usize, 77usize, 398usize, 174usize, 162usize, 5usize, 9usize, 8usize, 2usize, 165usize, 2usize, 7usize, 58usize];
const FN_966_GLOBALS: &[usize] = &[2usize, 1109usize, 1110usize, 1111usize, 2usize, 1112usize, 1108usize];
const FN_966_CALLEES: &[usize] = &[0usize, 3usize, 398usize, 290usize, 7usize, 9usize, 162usize, 77usize, 6usize, 4usize, 323usize, 174usize, 6usize, 8usize, 1usize, 294usize, 45usize];
const FN_967_GLOBALS: &[usize] = &[2usize, 1119usize, 1120usize, 1121usize, 1107usize, 1115usize, 1108usize, 1092usize, 1093usize, 1094usize, 1090usize, 1095usize, 1096usize, 1097usize, 1098usize, 1099usize, 1122usize, 1123usize, 1124usize, 1125usize];
const FN_967_CALLEES: &[usize] = &[0usize, 290usize, 175usize, 398usize, 77usize, 162usize, 0usize, 176usize, 177usize, 14usize, 2usize, 320usize, 401usize, 7usize, 9usize, 5usize, 174usize, 172usize, 8usize];
const FN_968_GLOBALS: &[usize] = &[2usize, 2usize, 1118usize, 1080usize, 1081usize, 1082usize, 1083usize, 1084usize, 1085usize, 1091usize, 1100usize, 1113usize, 1114usize, 1116usize, 1117usize, 1104usize, 1105usize, 1106usize];
const FN_968_CALLEES: &[usize] = &[0usize, 45usize, 398usize, 6usize, 7usize, 162usize, 321usize, 9usize, 290usize, 77usize, 171usize, 7usize, 8usize, 156usize, 174usize, 172usize, 4usize, 2usize, 0usize, 4usize, 5usize];
const FN_969_GLOBALS: &[usize] = &[2usize, 1086usize, 1087usize, 1088usize, 1089usize, 2usize];
const FN_969_CALLEES: &[usize] = &[0usize, 290usize, 77usize, 398usize, 174usize, 162usize, 0usize, 172usize, 7usize, 6usize, 9usize, 45usize, 8usize];
const FN_970_GLOBALS: &[usize] = &[2usize, 1105usize, 1104usize, 1106usize, 1117usize, 1108usize, 1107usize];
const FN_970_CALLEES: &[usize] = &[0usize, 290usize, 398usize, 77usize, 8usize, 162usize, 136usize, 294usize, 14usize, 2usize, 401usize];
const FN_971_GLOBALS: &[usize] = &[2usize];
const FN_971_CALLEES: &[usize] = &[0usize, 398usize, 77usize, 64usize];
const FN_972_GLOBALS: &[usize] = &[2usize, 2usize];
const FN_972_CALLEES: &[usize] = &[0usize, 1usize, 398usize, 4usize, 0usize, 174usize, 162usize, 14usize, 2usize, 401usize, 63usize, 7usize, 6usize, 45usize, 9usize, 8usize];
const FN_973_GLOBALS: &[usize] = &[2usize];
const FN_973_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 325usize];
const FN_974_GLOBALS: &[usize] = &[2usize];
const FN_974_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 325usize];
const FN_975_GLOBALS: &[usize] = &[2usize];
const FN_975_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 77usize, 1usize, 2usize, 195usize, 162usize, 63usize, 289usize, 7usize, 325usize, 401usize];
const FN_976_GLOBALS: &[usize] = &[2usize];
const FN_976_CALLEES: &[usize] = &[0usize, 244usize];
const FN_977_GLOBALS: &[usize] = &[2usize];
const FN_977_CALLEES: &[usize] = &[0usize, 244usize];
const FN_978_GLOBALS: &[usize] = &[2usize];
const FN_978_CALLEES: &[usize] = &[0usize, 328usize, 398usize, 291usize];
const FN_979_GLOBALS: &[usize] = &[2usize];
const FN_979_CALLEES: &[usize] = &[0usize, 329usize, 398usize, 291usize];
const FN_980_GLOBALS: &[usize] = &[2usize];
const FN_980_CALLEES: &[usize] = &[0usize, 209usize, 398usize, 330usize];
const FN_981_GLOBALS: &[usize] = &[2usize];
const FN_981_CALLEES: &[usize] = &[0usize, 209usize, 398usize, 331usize];
const FN_982_GLOBALS: &[usize] = &[2usize];
const FN_982_CALLEES: &[usize] = &[0usize, 209usize, 398usize, 331usize, 330usize];
const FN_983_GLOBALS: &[usize] = &[2usize];
const FN_983_CALLEES: &[usize] = &[0usize];
const FN_984_GLOBALS: &[usize] = &[2usize];
const FN_984_CALLEES: &[usize] = &[0usize];
const FN_985_GLOBALS: &[usize] = &[2usize];
const FN_985_CALLEES: &[usize] = &[0usize];
const FN_986_GLOBALS: &[usize] = &[2usize];
const FN_986_CALLEES: &[usize] = &[0usize];
const FN_987_GLOBALS: &[usize] = &[2usize];
const FN_987_CALLEES: &[usize] = &[0usize, 217usize, 398usize, 292usize, 162usize, 77usize, 8usize, 8usize, 14usize, 211usize, 2usize, 401usize, 293usize, 294usize, 283usize];
const FN_988_GLOBALS: &[usize] = &[2usize];
const FN_988_CALLEES: &[usize] = &[0usize, 299usize, 198usize, 398usize, 219usize];
const FN_989_GLOBALS: &[usize] = &[2usize];
const FN_989_CALLEES: &[usize] = &[0usize, 398usize, 0usize, 215usize, 32usize, 319usize, 292usize, 162usize];
const FN_990_GLOBALS: &[usize] = &[2usize, 1136usize, 1138usize, 1137usize];
const FN_990_CALLEES: &[usize] = &[0usize, 294usize, 398usize, 292usize, 162usize, 235usize, 2usize, 62usize, 283usize, 9usize, 10usize, 216usize, 2usize];
const FN_991_GLOBALS: &[usize] = &[2usize, 1137usize];
const FN_991_CALLEES: &[usize] = &[0usize, 299usize, 398usize, 2usize, 219usize, 292usize, 162usize, 294usize, 310usize, 7usize, 283usize];
const FN_992_GLOBALS: &[usize] = &[2usize];
const FN_992_CALLEES: &[usize] = &[0usize, 398usize, 283usize, 292usize, 162usize];
const FN_993_GLOBALS: &[usize] = &[2usize, 1143usize];
const FN_993_CALLEES: &[usize] = &[0usize, 398usize, 235usize, 3usize, 63usize, 292usize, 162usize, 290usize, 46usize, 9usize, 283usize, 19usize];
const FN_994_GLOBALS: &[usize] = &[2usize];
const FN_994_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 319usize, 283usize, 292usize, 162usize, 174usize, 201usize, 298usize, 199usize];
const FN_995_GLOBALS: &[usize] = &[2usize];
const FN_995_CALLEES: &[usize] = &[0usize, 27usize, 398usize, 165usize, 319usize, 209usize, 292usize, 174usize, 162usize];
const FN_996_GLOBALS: &[usize] = &[2usize];
const FN_996_CALLEES: &[usize] = &[0usize, 196usize, 197usize, 398usize, 201usize];
const FN_997_GLOBALS: &[usize] = &[2usize];
const FN_997_CALLEES: &[usize] = &[0usize, 398usize, 215usize, 32usize, 283usize, 292usize, 162usize, 174usize, 200usize, 202usize, 203usize, 209usize];
const FN_998_GLOBALS: &[usize] = &[2usize];
const FN_998_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 319usize, 283usize, 292usize, 162usize, 174usize, 200usize, 202usize, 203usize];
const FN_999_GLOBALS: &[usize] = &[2usize, 285usize, 327usize, 292usize, 300usize, 297usize, 298usize, 299usize];
const FN_999_CALLEES: &[usize] = &[0usize, 175usize, 398usize, 292usize, 162usize, 239usize, 165usize, 21usize, 319usize, 337usize, 335usize, 217usize, 1usize, 135usize, 283usize, 302usize, 4usize];
const FN_1000_GLOBALS: &[usize] = &[2usize, 334usize, 335usize, 336usize, 337usize, 340usize, 353usize, 354usize, 355usize, 356usize, 359usize];
const FN_1000_CALLEES: &[usize] = &[0usize, 21usize, 398usize, 292usize, 162usize, 165usize, 319usize, 135usize, 283usize];
const FN_1001_GLOBALS: &[usize] = &[2usize];
const FN_1001_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 319usize, 174usize, 292usize, 162usize];
const FN_1002_GLOBALS: &[usize] = &[2usize, 314usize, 346usize, 338usize, 339usize, 352usize, 357usize, 358usize];
const FN_1002_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 310usize, 21usize, 5usize, 319usize, 292usize, 162usize, 205usize, 174usize, 36usize, 135usize, 77usize, 283usize, 209usize, 38usize];
const FN_1003_GLOBALS: &[usize] = &[2usize, 280usize, 281usize, 282usize, 283usize, 284usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize];
const FN_1003_CALLEES: &[usize] = &[0usize, 176usize, 398usize, 292usize, 162usize, 240usize, 165usize, 21usize, 335usize, 5usize, 217usize, 1usize, 305usize, 319usize, 302usize, 135usize, 304usize, 1usize];
const FN_1004_GLOBALS: &[usize] = &[2usize, 293usize, 294usize, 328usize, 329usize, 295usize, 296usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize];
const FN_1004_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 21usize, 319usize, 302usize, 335usize, 135usize, 217usize, 1usize, 292usize, 162usize, 303usize, 336usize, 310usize, 38usize, 305usize, 5usize, 4usize];
const FN_1005_GLOBALS: &[usize] = &[2usize, 332usize];
const FN_1005_CALLEES: &[usize] = &[0usize, 60usize, 398usize, 292usize, 162usize, 21usize, 165usize, 217usize, 1usize, 319usize, 135usize, 283usize, 174usize, 77usize];
const FN_1006_GLOBALS: &[usize] = &[2usize, 1137usize];
const FN_1006_CALLEES: &[usize] = &[0usize, 398usize, 292usize, 162usize, 0usize, 165usize, 135usize, 319usize, 174usize, 305usize, 335usize, 210usize];
const FN_1007_GLOBALS: &[usize] = &[2usize];
const FN_1007_CALLEES: &[usize] = &[0usize, 398usize, 45usize];
const FN_1008_GLOBALS: &[usize] = &[2usize, 1100usize];
const FN_1008_CALLEES: &[usize] = &[0usize, 29usize, 290usize, 77usize, 398usize, 0usize, 283usize, 292usize, 162usize];
const FN_1009_GLOBALS: &[usize] = &[2usize, 1138usize, 1136usize, 1099usize, 1120usize, 346usize, 1140usize, 1142usize];
const FN_1009_CALLEES: &[usize] = &[0usize, 294usize, 398usize, 292usize, 162usize, 237usize, 77usize, 0usize, 283usize, 290usize, 21usize, 29usize, 209usize, 238usize, 61usize, 19usize, 165usize, 310usize, 36usize, 298usize, 174usize];
const FN_1010_GLOBALS: &[usize] = &[2usize, 1102usize, 1137usize, 1136usize, 1141usize, 1140usize];
const FN_1010_CALLEES: &[usize] = &[0usize, 290usize, 294usize, 398usize, 292usize, 162usize, 237usize, 77usize, 0usize, 310usize, 36usize, 29usize, 298usize, 283usize, 209usize, 238usize, 61usize, 165usize, 235usize, 294usize, 319usize, 174usize, 9usize, 10usize];
const FN_1011_GLOBALS: &[usize] = &[2usize];
const FN_1011_CALLEES: &[usize] = &[0usize, 9usize, 398usize, 292usize, 162usize, 10usize, 61usize];
const FN_1012_GLOBALS: &[usize] = &[2usize];
const FN_1012_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 29usize, 298usize, 283usize, 292usize, 162usize, 2usize, 401usize, 2usize, 294usize, 236usize, 8usize, 10usize, 0usize, 1usize, 167usize, 245usize, 156usize];
const FN_1013_GLOBALS: &[usize] = &[2usize, 1139usize];
const FN_1013_CALLEES: &[usize] = &[0usize, 398usize, 283usize, 292usize, 162usize, 61usize, 14usize, 77usize, 298usize, 237usize, 2usize, 401usize, 2usize, 234usize, 45usize, 32usize, 298usize, 209usize, 174usize, 165usize, 319usize];
const FN_1014_GLOBALS: &[usize] = &[2usize, 1104usize, 1137usize, 1136usize];
const FN_1014_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 290usize, 77usize, 294usize, 292usize, 162usize, 237usize, 0usize, 24usize, 48usize, 2usize, 2usize, 248usize, 401usize, 2usize, 283usize];
const FN_1015_GLOBALS: &[usize] = &[2usize];
const FN_1015_CALLEES: &[usize] = &[0usize, 398usize, 77usize];
const FN_1016_GLOBALS: &[usize] = &[2usize];
const FN_1016_CALLEES: &[usize] = &[0usize, 398usize];
const FN_1017_GLOBALS: &[usize] = &[2usize];
const FN_1017_CALLEES: &[usize] = &[0usize, 32usize, 398usize, 77usize, 283usize];
const FN_1018_GLOBALS: &[usize] = &[2usize, 1104usize];
const FN_1018_CALLEES: &[usize] = &[0usize, 14usize, 9usize, 10usize, 398usize, 2usize, 401usize, 292usize, 162usize, 77usize, 290usize, 236usize, 1usize];
const FN_1019_GLOBALS: &[usize] = &[2usize];
const FN_1019_CALLEES: &[usize] = &[0usize, 62usize, 398usize, 283usize, 162usize];
const FN_1020_GLOBALS: &[usize] = &[2usize, 1104usize];
const FN_1020_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 401usize, 398usize, 165usize, 283usize, 247usize, 77usize, 290usize, 236usize, 16usize, 0usize, 0usize, 45usize, 319usize, 13usize, 232usize, 32usize, 298usize, 292usize, 162usize];
const FN_1021_GLOBALS: &[usize] = &[2usize, 1109usize, 1110usize];
const FN_1021_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 290usize, 77usize, 29usize, 319usize, 292usize, 162usize, 3usize, 45usize, 298usize, 283usize, 58usize, 233usize, 174usize, 59usize, 10usize, 35usize];
const FN_1022_GLOBALS: &[usize] = &[2usize, 1137usize, 1141usize];
const FN_1022_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 294usize, 292usize, 162usize, 237usize, 77usize, 0usize, 310usize, 36usize, 29usize, 319usize, 135usize, 283usize, 10usize, 61usize, 3usize, 45usize, 32usize, 58usize];
const FN_1023_GLOBALS: &[usize] = &[2usize];
const FN_1023_CALLEES: &[usize] = &[0usize, 398usize, 298usize, 165usize, 319usize, 166usize];
const FN_1024_GLOBALS: &[usize] = &[2usize, 1137usize, 1141usize];
const FN_1024_CALLEES: &[usize] = &[0usize, 398usize, 292usize, 162usize, 77usize, 29usize, 202usize, 283usize, 174usize, 14usize, 298usize, 249usize, 294usize, 237usize, 0usize, 319usize, 61usize, 3usize, 45usize, 32usize, 298usize, 58usize, 2usize, 2usize, 401usize, 3usize];
const FN_1025_GLOBALS: &[usize] = &[2usize, 1156usize];
const FN_1025_CALLEES: &[usize] = &[0usize, 14usize, 4usize, 398usize, 2usize, 401usize, 298usize, 283usize, 292usize, 162usize, 3usize, 45usize, 298usize, 58usize, 63usize, 165usize, 319usize, 174usize, 233usize, 59usize];
const FN_1026_GLOBALS: &[usize] = &[2usize, 1086usize, 1137usize, 1087usize, 1088usize];
const FN_1026_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 290usize, 77usize, 0usize, 310usize, 205usize, 292usize, 162usize, 36usize, 29usize, 298usize, 283usize, 209usize, 135usize, 14usize, 319usize, 2usize, 401usize, 2usize, 196usize, 197usize, 199usize, 38usize];
const FN_1027_GLOBALS: &[usize] = &[2usize, 1089usize, 1090usize];
const FN_1027_CALLEES: &[usize] = &[0usize, 290usize, 398usize, 246usize, 283usize, 292usize, 162usize, 298usize, 29usize, 298usize, 209usize, 215usize, 32usize, 202usize, 77usize];
const FN_1028_GLOBALS: &[usize] = &[2usize, 1091usize, 1137usize, 1092usize, 1093usize, 1094usize, 1095usize, 1097usize];
const FN_1028_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 290usize, 77usize, 0usize, 310usize, 36usize, 135usize, 294usize, 319usize, 29usize, 298usize, 292usize, 162usize, 209usize, 283usize, 199usize, 40usize];
const FN_1029_GLOBALS: &[usize] = &[2usize, 1096usize, 1098usize, 1099usize, 1137usize, 1136usize, 1124usize, 1125usize, 1122usize, 1123usize];
const FN_1029_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 290usize, 77usize, 29usize, 27usize, 298usize, 292usize, 162usize, 11usize, 0usize, 310usize, 205usize, 36usize, 319usize, 283usize, 135usize, 28usize, 47usize, 12usize, 335usize, 338usize];
const FN_1030_GLOBALS: &[usize] = &[2usize, 311usize, 350usize];
const FN_1030_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 239usize, 292usize, 162usize, 77usize, 21usize, 7usize, 319usize, 135usize, 29usize, 3usize];
const FN_1031_GLOBALS: &[usize] = &[2usize, 301usize, 302usize, 347usize, 348usize, 312usize, 331usize];
const FN_1031_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 240usize, 292usize, 162usize, 77usize, 21usize, 29usize, 319usize, 3usize, 45usize, 58usize, 233usize, 7usize, 135usize, 209usize, 217usize, 1usize, 6usize];
const FN_1032_GLOBALS: &[usize] = &[2usize, 1119usize, 1120usize];
const FN_1032_CALLEES: &[usize] = &[0usize, 290usize, 41usize, 42usize, 44usize];
const FN_1033_GLOBALS: &[usize] = &[2usize, 313usize, 332usize, 333usize];
const FN_1033_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 60usize, 292usize, 162usize, 77usize, 21usize, 29usize, 2usize, 7usize, 209usize, 319usize, 135usize];
const FN_1034_GLOBALS: &[usize] = &[2usize, 1080usize, 1082usize, 1081usize, 1083usize, 1084usize, 1085usize, 1117usize, 1113usize, 1114usize, 1116usize, 1115usize, 1118usize, 1100usize, 1101usize, 1102usize, 1103usize, 1107usize, 1108usize, 1109usize, 1110usize, 1111usize, 1112usize, 1104usize, 1105usize, 1106usize, 1119usize, 1120usize, 1121usize];
const FN_1034_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 290usize, 135usize, 170usize, 335usize, 292usize, 162usize, 284usize, 166usize, 46usize, 77usize, 3usize, 30usize, 31usize, 32usize, 33usize, 34usize, 36usize, 37usize, 39usize, 43usize];
const FN_1035_GLOBALS: &[usize] = &[2usize, 1115usize];
const FN_1035_CALLEES: &[usize] = &[0usize, 398usize, 165usize, 290usize, 77usize, 319usize, 283usize, 292usize, 162usize, 45usize, 298usize, 209usize, 29usize];
const FN_1036_GLOBALS: &[usize] = &[2usize];
const FN_1036_CALLEES: &[usize] = &[0usize, 241usize, 398usize, 3usize, 234usize, 45usize, 283usize, 292usize, 162usize, 209usize, 174usize];
const FN_1037_GLOBALS: &[usize] = &[2usize, 1139usize];
const FN_1037_CALLEES: &[usize] = &[0usize, 215usize, 14usize, 32usize, 398usize, 2usize, 401usize, 165usize, 8usize, 292usize, 162usize, 77usize, 14usize, 290usize, 319usize, 283usize, 3usize, 298usize, 237usize, 61usize, 308usize, 234usize, 45usize, 298usize, 209usize, 174usize];
const FN_1038_GLOBALS: &[usize] = &[2usize];
const FN_1038_CALLEES: &[usize] = &[0usize, 215usize, 316usize, 398usize, 32usize, 14usize, 250usize, 318usize];
const FN_1039_GLOBALS: &[usize] = &[2usize];
const FN_1039_CALLEES: &[usize] = &[0usize, 75usize, 398usize, 86usize, 294usize];
const FN_1040_GLOBALS: &[usize] = &[2usize];
const FN_1040_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 4usize, 5usize];
const FN_1041_GLOBALS: &[usize] = &[2usize];
const FN_1041_CALLEES: &[usize] = &[0usize, 10usize, 7usize, 398usize, 340usize, 1usize, 401usize];
const FN_1042_GLOBALS: &[usize] = &[2usize];
const FN_1042_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 34usize, 2usize, 401usize];
const FN_1043_GLOBALS: &[usize] = &[2usize];
const FN_1043_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 284usize];
const FN_1044_GLOBALS: &[usize] = &[2usize];
const FN_1044_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 284usize];
const FN_1045_GLOBALS: &[usize] = &[2usize];
const FN_1045_CALLEES: &[usize] = &[0usize, 343usize, 344usize];
const FN_1046_GLOBALS: &[usize] = &[2usize];
const FN_1046_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 5usize, 3usize];
const FN_1047_GLOBALS: &[usize] = &[2usize];
const FN_1047_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 5usize, 3usize];
const FN_1048_GLOBALS: &[usize] = &[2usize];
const FN_1048_CALLEES: &[usize] = &[0usize, 33usize, 346usize, 398usize, 284usize, 4usize];
const FN_1049_GLOBALS: &[usize] = &[2usize];
const FN_1049_CALLEES: &[usize] = &[0usize, 348usize, 347usize];
const FN_1050_GLOBALS: &[usize] = &[2usize];
const FN_1050_CALLEES: &[usize] = &[0usize, 33usize, 398usize, 5usize, 3usize, 7usize, 4usize];
const FN_1051_GLOBALS: &[usize] = &[2usize];
const FN_1051_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 350usize];
const FN_1052_GLOBALS: &[usize] = &[2usize];
const FN_1052_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 33usize, 284usize, 145usize, 350usize, 0usize, 11usize];
const FN_1053_GLOBALS: &[usize] = &[2usize];
const FN_1053_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 33usize, 284usize, 66usize, 65usize, 1usize, 34usize];
const FN_1054_GLOBALS: &[usize] = &[2usize];
const FN_1054_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 33usize, 284usize, 65usize, 400usize];
const FN_1055_GLOBALS: &[usize] = &[2usize];
const FN_1055_CALLEES: &[usize] = &[0usize, 7usize, 398usize, 33usize, 284usize, 0usize, 65usize, 155usize, 344usize];
const FN_1056_GLOBALS: &[usize] = &[2usize];
const FN_1056_CALLEES: &[usize] = &[0usize, 7usize, 348usize, 33usize, 398usize, 284usize];
const FN_1057_GLOBALS: &[usize] = &[2usize];
const FN_1057_CALLEES: &[usize] = &[0usize, 14usize, 288usize, 289usize, 2usize, 34usize, 2usize, 290usize, 398usize, 401usize, 65usize];
const FN_1058_GLOBALS: &[usize] = &[2usize];
const FN_1058_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 8usize, 398usize, 401usize];
const FN_1059_GLOBALS: &[usize] = &[2usize];
const FN_1059_CALLEES: &[usize] = &[0usize, 75usize, 398usize];
const FN_1060_GLOBALS: &[usize] = &[2usize];
const FN_1060_CALLEES: &[usize] = &[0usize, 31usize, 398usize];
const FN_1061_GLOBALS: &[usize] = &[2usize];
const FN_1061_CALLEES: &[usize] = &[0usize, 398usize, 302usize, 71usize, 290usize];
const FN_1062_GLOBALS: &[usize] = &[2usize];
const FN_1062_CALLEES: &[usize] = &[0usize, 71usize, 290usize];
const FN_1063_GLOBALS: &[usize] = &[2usize];
const FN_1063_CALLEES: &[usize] = &[0usize, 71usize, 290usize, 29usize];
const FN_1064_GLOBALS: &[usize] = &[2usize];
const FN_1064_CALLEES: &[usize] = &[0usize, 16usize, 71usize, 294usize, 29usize, 290usize, 353usize, 354usize, 398usize, 302usize, 352usize, 0usize, 401usize];
const FN_1065_GLOBALS: &[usize] = &[2usize];
const FN_1065_CALLEES: &[usize] = &[0usize, 67usize, 212usize, 84usize, 398usize, 351usize, 209usize, 355usize, 252usize];
const FN_1066_GLOBALS: &[usize] = &[2usize];
const FN_1066_CALLEES: &[usize] = &[0usize, 67usize, 212usize, 132usize, 398usize, 351usize, 209usize, 252usize];
const FN_1067_GLOBALS: &[usize] = &[2usize];
const FN_1067_CALLEES: &[usize] = &[0usize, 309usize, 398usize, 63usize, 2usize, 40usize, 42usize, 228usize, 231usize, 314usize, 339usize];
const FN_1068_GLOBALS: &[usize] = &[2usize];
const FN_1068_CALLEES: &[usize] = &[0usize, 398usize, 47usize];
const FN_1069_GLOBALS: &[usize] = &[2usize];
const FN_1069_CALLEES: &[usize] = &[0usize, 67usize, 14usize, 398usize, 299usize, 2usize, 401usize, 65usize];
const FN_1070_GLOBALS: &[usize] = &[2usize];
const FN_1070_CALLEES: &[usize] = &[0usize, 398usize, 67usize, 14usize, 1usize, 32usize, 2usize, 2usize, 298usize, 401usize, 65usize];
const FN_1071_GLOBALS: &[usize] = &[2usize];
const FN_1071_CALLEES: &[usize] = &[0usize, 67usize, 32usize, 398usize, 298usize];
const FN_1072_GLOBALS: &[usize] = &[2usize];
const FN_1072_CALLEES: &[usize] = &[0usize, 398usize, 359usize, 360usize, 298usize];
const FN_1073_GLOBALS: &[usize] = &[2usize];
const FN_1073_CALLEES: &[usize] = &[0usize, 359usize, 398usize, 253usize];
const FN_1074_GLOBALS: &[usize] = &[2usize];
const FN_1074_CALLEES: &[usize] = &[0usize, 359usize, 398usize, 253usize, 360usize, 298usize];
const FN_1075_GLOBALS: &[usize] = &[2usize];
const FN_1075_CALLEES: &[usize] = &[0usize, 359usize, 398usize, 162usize, 298usize, 253usize];
const FN_1076_GLOBALS: &[usize] = &[2usize];
const FN_1076_CALLEES: &[usize] = &[0usize, 294usize];
const FN_1077_GLOBALS: &[usize] = &[2usize];
const FN_1077_CALLEES: &[usize] = &[0usize];
const FN_1078_GLOBALS: &[usize] = &[2usize];
const FN_1078_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 363usize, 294usize, 293usize];
const FN_1079_GLOBALS: &[usize] = &[2usize];
const FN_1079_CALLEES: &[usize] = &[0usize, 16usize, 30usize, 0usize, 401usize];
const FN_1080_GLOBALS: &[usize] = &[2usize];
const FN_1080_CALLEES: &[usize] = &[0usize, 298usize, 398usize];
const FN_1081_GLOBALS: &[usize] = &[2usize];
const FN_1081_CALLEES: &[usize] = &[0usize, 14usize, 298usize, 8usize, 398usize, 2usize, 401usize];
const FN_1082_GLOBALS: &[usize] = &[2usize];
const FN_1082_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 77usize, 254usize, 361usize, 315usize, 283usize, 162usize, 357usize, 356usize, 63usize, 255usize, 2usize, 401usize, 2usize, 256usize, 49usize, 1usize];
const FN_1083_GLOBALS: &[usize] = &[2usize];
const FN_1083_CALLEES: &[usize] = &[0usize, 77usize, 398usize, 48usize, 162usize];
const FN_1084_GLOBALS: &[usize] = &[2usize];
const FN_1084_CALLEES: &[usize] = &[0usize, 8usize, 398usize, 325usize];
const FN_1085_GLOBALS: &[usize] = &[2usize];
const FN_1085_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 77usize, 363usize, 256usize, 162usize, 317usize, 72usize, 16usize, 8usize, 289usize, 0usize, 401usize, 10usize, 2usize, 2usize];
const FN_1086_GLOBALS: &[usize] = &[2usize];
const FN_1086_CALLEES: &[usize] = &[0usize, 10usize, 1usize, 75usize, 398usize, 401usize];
const FN_1087_GLOBALS: &[usize] = &[2usize];
const FN_1087_CALLEES: &[usize] = &[0usize, 75usize, 398usize, 290usize, 14usize, 304usize, 77usize, 8usize, 162usize, 2usize, 401usize, 63usize, 20usize, 34usize];
const FN_1088_GLOBALS: &[usize] = &[2usize];
const FN_1088_CALLEES: &[usize] = &[0usize, 86usize, 401usize, 398usize, 75usize, 315usize, 0usize];
const FN_1089_GLOBALS: &[usize] = &[2usize];
const FN_1089_CALLEES: &[usize] = &[0usize, 218usize, 398usize, 283usize, 39usize, 14usize, 298usize, 2usize, 401usize];
const FN_1090_GLOBALS: &[usize] = &[2usize];
const FN_1090_CALLEES: &[usize] = &[0usize, 398usize, 10usize, 363usize, 290usize, 1usize, 401usize];
const FN_1091_GLOBALS: &[usize] = &[2usize];
const FN_1091_CALLEES: &[usize] = &[0usize, 257usize, 398usize, 258usize, 364usize, 14usize, 16usize, 77usize, 363usize, 290usize, 0usize, 2usize, 401usize, 72usize, 259usize, 8usize, 362usize, 47usize, 49usize, 2usize];
const FN_1092_GLOBALS: &[usize] = &[2usize];
const FN_1092_CALLEES: &[usize] = &[0usize, 260usize];
const FN_1093_GLOBALS: &[usize] = &[2usize];
const FN_1093_CALLEES: &[usize] = &[0usize, 260usize];
const FN_1094_GLOBALS: &[usize] = &[2usize];
const FN_1094_CALLEES: &[usize] = &[0usize];
const FN_1095_GLOBALS: &[usize] = &[2usize, 1081usize, 1083usize, 1084usize, 1089usize, 1090usize, 1091usize, 1092usize, 1093usize, 1094usize, 1085usize, 1096usize, 1098usize, 1124usize, 1125usize, 1112usize, 1118usize, 1122usize, 1119usize, 1120usize, 1121usize];
const FN_1095_CALLEES: &[usize] = &[0usize, 290usize, 36usize, 37usize, 35usize, 367usize, 370usize, 369usize];
const FN_1096_GLOBALS: &[usize] = &[2usize];
const FN_1096_CALLEES: &[usize] = &[0usize, 367usize, 368usize];
const FN_1097_GLOBALS: &[usize] = &[2usize];
const FN_1097_CALLEES: &[usize] = &[0usize, 367usize, 368usize, 290usize];
const FN_1098_GLOBALS: &[usize] = &[2usize];
const FN_1098_CALLEES: &[usize] = &[0usize, 367usize, 368usize, 370usize];
const FN_1099_GLOBALS: &[usize] = &[2usize];
const FN_1099_CALLEES: &[usize] = &[0usize, 299usize];
const FN_1100_GLOBALS: &[usize] = &[2usize];
const FN_1100_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 401usize];
const FN_1101_GLOBALS: &[usize] = &[2usize];
const FN_1101_CALLEES: &[usize] = &[0usize, 14usize, 261usize, 2usize, 401usize];
const FN_1102_GLOBALS: &[usize] = &[2usize];
const FN_1102_CALLEES: &[usize] = &[0usize, 14usize, 299usize, 2usize, 401usize];
const FN_1103_GLOBALS: &[usize] = &[2usize];
const FN_1103_CALLEES: &[usize] = &[0usize, 398usize, 14usize, 77usize, 372usize, 50usize, 47usize, 8usize, 162usize, 49usize, 262usize, 2usize, 401usize, 2usize];
const FN_1104_GLOBALS: &[usize] = &[2usize];
const FN_1104_CALLEES: &[usize] = &[0usize, 318usize, 398usize];
const FN_1105_GLOBALS: &[usize] = &[2usize];
const FN_1105_CALLEES: &[usize] = &[0usize, 298usize, 398usize];
const FN_1106_GLOBALS: &[usize] = &[2usize];
const FN_1106_CALLEES: &[usize] = &[0usize, 299usize, 398usize];
const FN_1107_GLOBALS: &[usize] = &[2usize];
const FN_1107_CALLEES: &[usize] = &[0usize, 324usize, 398usize];
const FN_1108_GLOBALS: &[usize] = &[2usize];
const FN_1108_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 2usize, 401usize];
const FN_1109_GLOBALS: &[usize] = &[2usize];
const FN_1109_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 401usize, 264usize, 398usize, 265usize];
const FN_1110_GLOBALS: &[usize] = &[2usize];
const FN_1110_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 401usize, 263usize, 398usize];
const FN_1111_GLOBALS: &[usize] = &[2usize];
const FN_1111_CALLEES: &[usize] = &[0usize, 267usize, 50usize];
const FN_1112_GLOBALS: &[usize] = &[2usize, 61usize, 361usize, 367usize];
const FN_1112_CALLEES: &[usize] = &[0usize, 398usize, 188usize];
const FN_1113_GLOBALS: &[usize] = &[2usize];
const FN_1113_CALLEES: &[usize] = &[0usize, 398usize];
const FN_1114_GLOBALS: &[usize] = &[2usize];
const FN_1114_CALLEES: &[usize] = &[0usize, 398usize];
const FN_1115_GLOBALS: &[usize] = &[2usize, 1169usize, 1170usize];
const FN_1115_CALLEES: &[usize] = &[0usize, 299usize, 398usize, 156usize, 162usize, 283usize, 138usize, 2usize, 4usize, 114usize, 168usize];
const FN_1116_GLOBALS: &[usize] = &[2usize];
const FN_1116_CALLEES: &[usize] = &[0usize, 398usize, 51usize, 375usize, 162usize];
const FN_1117_GLOBALS: &[usize] = &[2usize];
const FN_1117_CALLEES: &[usize] = &[0usize, 376usize, 398usize, 162usize, 52usize, 283usize, 0usize];
const FN_1118_GLOBALS: &[usize] = &[2usize];
const FN_1118_CALLEES: &[usize] = &[0usize, 374usize, 398usize, 14usize, 77usize, 73usize, 0usize, 2usize, 401usize];
const FN_1119_GLOBALS: &[usize] = &[2usize];
const FN_1119_CALLEES: &[usize] = &[0usize, 398usize];
const FN_1120_GLOBALS: &[usize] = &[2usize];
const FN_1120_CALLEES: &[usize] = &[0usize, 398usize, 62usize, 8usize, 162usize, 14usize, 77usize, 74usize, 67usize, 312usize, 114usize, 168usize, 2usize, 401usize, 63usize];
const FN_1121_GLOBALS: &[usize] = &[2usize];
const FN_1121_CALLEES: &[usize] = &[0usize, 298usize];
const FN_1122_GLOBALS: &[usize] = &[2usize];
const FN_1122_CALLEES: &[usize] = &[0usize, 298usize];
const FN_1123_GLOBALS: &[usize] = &[2usize];
const FN_1123_CALLEES: &[usize] = &[0usize, 14usize, 77usize, 398usize, 283usize, 2usize, 401usize];
const FN_1124_GLOBALS: &[usize] = &[2usize];
const FN_1124_CALLEES: &[usize] = &[0usize, 51usize];
const FN_1125_GLOBALS: &[usize] = &[2usize];
const FN_1125_CALLEES: &[usize] = &[0usize, 14usize, 272usize, 2usize, 401usize];
const FN_1126_GLOBALS: &[usize] = &[2usize];
const FN_1126_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 272usize, 398usize, 401usize, 283usize, 55usize];
const FN_1127_GLOBALS: &[usize] = &[2usize];
const FN_1127_CALLEES: &[usize] = &[0usize, 14usize, 2usize, 272usize, 398usize, 401usize, 283usize, 55usize];
const FN_1128_GLOBALS: &[usize] = &[2usize];
const FN_1128_CALLEES: &[usize] = &[0usize, 264usize, 263usize, 398usize];
const FN_1129_GLOBALS: &[usize] = &[2usize];
const FN_1129_CALLEES: &[usize] = &[0usize, 266usize, 398usize, 264usize, 263usize];
const FN_1130_GLOBALS: &[usize] = &[2usize, 1101usize, 1102usize, 1111usize, 1112usize, 1108usize, 1104usize, 1100usize, 1107usize, 1119usize, 1120usize, 1121usize, 1088usize, 1089usize, 1090usize];
const FN_1130_CALLEES: &[usize] = &[0usize, 273usize, 290usize, 14usize, 2usize, 271usize, 398usize, 401usize, 77usize, 283usize, 272usize, 53usize, 52usize, 269usize, 266usize, 270usize, 274usize, 54usize];
const FN_1131_GLOBALS: &[usize] = &[2usize];
const FN_1131_CALLEES: &[usize] = &[0usize, 398usize, 55usize, 272usize, 53usize, 273usize, 14usize, 2usize, 401usize];
const FN_1132_GLOBALS: &[usize] = &[2usize];
const FN_1132_CALLEES: &[usize] = &[0usize, 298usize, 319usize, 398usize];
const FN_1133_GLOBALS: &[usize] = &[2usize];
const FN_1133_CALLEES: &[usize] = &[0usize, 298usize, 322usize, 398usize];
const FN_1134_GLOBALS: &[usize] = &[2usize];
const FN_1134_CALLEES: &[usize] = &[0usize, 14usize, 377usize, 398usize, 162usize, 267usize, 2usize, 401usize, 56usize, 174usize, 57usize, 263usize];
const FN_1135_GLOBALS: &[usize] = &[2usize];
const FN_1135_CALLEES: &[usize] = &[0usize, 398usize];
const FN_1136_GLOBALS: &[usize] = &[2usize];
const FN_1136_CALLEES: &[usize] = &[0usize, 398usize, 192usize, 162usize, 44usize];
const FN_1137_GLOBALS: &[usize] = &[2usize, 170usize, 167usize];
const FN_1137_CALLEES: &[usize] = &[0usize, 398usize, 162usize, 138usize, 4usize, 375usize, 14usize, 2usize, 401usize, 63usize, 276usize, 194usize, 43usize, 283usize, 144usize, 371usize, 327usize, 326usize, 198usize, 42usize];
const FN_1138_GLOBALS: &[usize] = &[2usize, 167usize];
const FN_1138_CALLEES: &[usize] = &[0usize, 398usize];
const FN_1139_GLOBALS: &[usize] = &[2usize];
const FN_1139_CALLEES: &[usize] = &[0usize, 51usize, 398usize, 77usize, 8usize, 162usize, 374usize, 14usize, 283usize, 63usize, 187usize, 53usize, 378usize, 275usize, 4usize, 2usize, 401usize];
const FN_1140_GLOBALS: &[usize] = &[2usize];
const FN_1140_CALLEES: &[usize] = &[0usize, 398usize];
const FN_1141_GLOBALS: &[usize] = &[2usize];
const FN_1141_CALLEES: &[usize] = &[0usize, 204usize];
const FN_1142_GLOBALS: &[usize] = &[2usize];
const FN_1142_CALLEES: &[usize] = &[0usize, 205usize];
const FN_1143_GLOBALS: &[usize] = &[2usize];
const FN_1143_CALLEES: &[usize] = &[0usize, 206usize];
const FN_1144_GLOBALS: &[usize] = &[2usize];
const FN_1144_CALLEES: &[usize] = &[0usize, 190usize];
const FN_1145_GLOBALS: &[usize] = &[2usize];
const FN_1145_CALLEES: &[usize] = &[0usize, 191usize];
const FN_1146_GLOBALS: &[usize] = &[2usize];
const FN_1146_CALLEES: &[usize] = &[0usize, 192usize];
const FN_1147_GLOBALS: &[usize] = &[2usize, 19usize];
const FN_1147_CALLEES: &[usize] = &[0usize, 278usize, 30usize];
const FN_1148_GLOBALS: &[usize] = &[2usize];
const FN_1148_CALLEES: &[usize] = &[0usize, 398usize, 191usize, 184usize];
const FN_1149_GLOBALS: &[usize] = &[2usize];
const FN_1149_CALLEES: &[usize] = &[0usize, 209usize];
const FN_1150_GLOBALS: &[usize] = &[2usize];
const FN_1150_CALLEES: &[usize] = &[0usize, 199usize];
const FN_1151_GLOBALS: &[usize] = &[2usize];
const FN_1151_CALLEES: &[usize] = &[0usize, 332usize];
const FN_1152_GLOBALS: &[usize] = &[2usize];
const FN_1152_CALLEES: &[usize] = &[0usize, 333usize];
const FN_1153_GLOBALS: &[usize] = &[2usize];
const FN_1153_CALLEES: &[usize] = &[0usize, 334usize];
const FN_1154_GLOBALS: &[usize] = &[2usize];
const FN_1154_CALLEES: &[usize] = &[0usize, 356usize, 398usize, 330usize];
const FN_1155_GLOBALS: &[usize] = &[2usize];
const FN_1155_CALLEES: &[usize] = &[0usize, 357usize, 398usize, 331usize];
const FN_1156_GLOBALS: &[usize] = &[2usize];
const FN_1156_CALLEES: &[usize] = &[0usize, 365usize];
const FN_1157_GLOBALS: &[usize] = &[2usize];
const FN_1157_CALLEES: &[usize] = &[0usize, 366usize];
const FN_1158_GLOBALS: &[usize] = &[2usize];
const FN_1158_CALLEES: &[usize] = &[0usize, 51usize];
const FN_1159_GLOBALS: &[usize] = &[2usize];
const FN_1159_CALLEES: &[usize] = &[0usize, 268usize];
const FN_1160_GLOBALS: &[usize] = &[2usize];
const FN_1160_CALLEES: &[usize] = &[0usize, 14usize, 398usize, 2usize, 365usize, 401usize, 277usize];
const FN_1161_GLOBALS: &[usize] = &[2usize];
const FN_1161_CALLEES: &[usize] = &[0usize, 22usize];
const FN_1162_GLOBALS: &[usize] = &[2usize];
const FN_1162_CALLEES: &[usize] = &[0usize, 159usize, 139usize];
const FN_1163_GLOBALS: &[usize] = &[2usize];
const FN_1163_CALLEES: &[usize] = &[0usize, 14usize, 34usize, 2usize, 401usize];
const FN_1164_GLOBALS: &[usize] = &[2usize];
const FN_1164_CALLEES: &[usize] = &[0usize, 393usize, 398usize, 222usize, 65usize, 356usize, 67usize, 160usize, 199usize, 1usize, 22usize, 210usize, 14usize, 21usize, 394usize, 2usize, 401usize, 373usize, 77usize];
const FN_1165_GLOBALS: &[usize] = &[2usize];
const FN_1165_CALLEES: &[usize] = &[0usize, 393usize, 398usize, 222usize, 65usize, 357usize, 67usize, 160usize, 199usize, 1usize, 22usize];
const FN_1166_GLOBALS: &[usize] = &[2usize];
const FN_1166_CALLEES: &[usize] = &[0usize, 161usize, 396usize, 160usize, 398usize];
const FN_1167_CALLEES: &[usize] = &[398usize];
const FN_1169_CALLEES: &[usize] = &[398usize];
const FN_1189_CALLEES: &[usize] = &[398usize];
const FN_1198_CALLEES: &[usize] = &[398usize];
const FN_1199_CALLEES: &[usize] = &[398usize];
const FN_1200_CALLEES: &[usize] = &[398usize];
const FN_1201_CALLEES: &[usize] = &[398usize];
const FN_1203_CALLEES: &[usize] = &[398usize];
const FN_1205_CALLEES: &[usize] = &[398usize];
const FN_1206_CALLEES: &[usize] = &[398usize];
const FN_1208_CALLEES: &[usize] = &[398usize];
const FN_1209_CALLEES: &[usize] = &[398usize];
const FN_1210_CALLEES: &[usize] = &[299usize];
const FN_1218_CALLEES: &[usize] = &[398usize];
const FN_1219_CALLEES: &[usize] = &[398usize];
const FN_1220_CALLEES: &[usize] = &[398usize];
const FN_1221_CALLEES: &[usize] = &[298usize];
const FN_1222_CALLEES: &[usize] = &[398usize];
const FN_1229_CALLEES: &[usize] = &[398usize];
const FN_1232_CALLEES: &[usize] = &[309usize];
const FN_1234_CALLEES: &[usize] = &[398usize];
const FN_1237_CALLEES: &[usize] = &[398usize];
const FN_1238_CALLEES: &[usize] = &[299usize];
const FN_1241_CALLEES: &[usize] = &[290usize];
const FN_1244_GLOBALS: &[usize] = &[2usize];
const FN_1244_CALLEES: &[usize] = &[398usize, 14usize, 283usize, 2usize, 401usize];
const FN_1245_CALLEES: &[usize] = &[398usize];
const FN_1246_CALLEES: &[usize] = &[398usize];
const FN_1250_CALLEES: &[usize] = &[398usize];
const FN_1252_CALLEES: &[usize] = &[298usize];
const FN_1253_CALLEES: &[usize] = &[317usize, 298usize];
const FN_1254_CALLEES: &[usize] = &[320usize, 322usize];
const FN_1255_CALLEES: &[usize] = &[321usize];
const FN_1256_CALLEES: &[usize] = &[298usize, 299usize, 318usize];
const FN_1257_CALLEES: &[usize] = &[319usize];
const FN_1258_CALLEES: &[usize] = &[298usize, 322usize];
const FN_1261_CALLEES: &[usize] = &[398usize];
const FN_1262_CALLEES: &[usize] = &[398usize];
const FN_1263_CALLEES: &[usize] = &[0usize, 398usize, 397usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_49::ChunkFns::f_6831a5f0fabd, step: None, globals: FN_993_GLOBALS, callees: FN_993_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_56::ChunkFns::f_3fb85cd979de, step: Some(ctb_wasm_sub_85900_45392_56::ChunkFns::f_3fb85cd979de_step), globals: FN_1004_GLOBALS, callees: FN_1004_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_57::ChunkFns::f_e98f96ddfada, step: Some(ctb_wasm_sub_85900_45392_57::ChunkFns::f_e98f96ddfada_step), globals: FN_1005_GLOBALS, callees: FN_1005_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_70::ChunkFns::f_849b9c958f29, step: None, globals: FN_1025_GLOBALS, callees: FN_1025_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_7c6639f930a9, step: None, globals: FN_1137_GLOBALS, callees: FN_1137_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_63d2ed3ccee7, step: None, globals: FN_662_GLOBALS, callees: FN_662_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_31::ChunkFns::f_7a4a7c00845b, step: None, globals: FN_913_GLOBALS, callees: FN_913_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_46::ChunkFns::f_df33659ee27c, step: None, globals: FN_989_GLOBALS, callees: FN_989_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_47::ChunkFns::f_206670fe2599, step: Some(ctb_wasm_sub_85900_45392_47::ChunkFns::f_206670fe2599_step), globals: FN_990_GLOBALS, callees: FN_990_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_52::ChunkFns::f_5d29f87ec2d1, step: None, globals: FN_1000_GLOBALS, callees: FN_1000_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_53::ChunkFns::f_acc0ea312761, step: None, globals: FN_1001_GLOBALS, callees: FN_1001_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_55::ChunkFns::f_35c03fc93ba5, step: Some(ctb_wasm_sub_85900_45392_55::ChunkFns::f_35c03fc93ba5_step), globals: FN_1003_GLOBALS, callees: FN_1003_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_58::ChunkFns::f_52d070b0ca79, step: Some(ctb_wasm_sub_85900_45392_58::ChunkFns::f_52d070b0ca79_step), globals: FN_1008_GLOBALS, callees: FN_1008_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_f5531289b30d, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_97201e007dae, step: None, globals: FN_445_GLOBALS, callees: FN_445_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_1143bb20d57b, step: None, globals: FN_936_GLOBALS, callees: FN_936_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_46::ChunkFns::f_0637635a6d0f, step: None, globals: FN_987_GLOBALS, callees: FN_987_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_48::ChunkFns::f_00dceacce3d2, step: None, globals: FN_991_GLOBALS, callees: FN_991_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_51::ChunkFns::f_c22a2f4a2956, step: Some(ctb_wasm_sub_85900_45392_51::ChunkFns::f_c22a2f4a2956_step), globals: FN_999_GLOBALS, callees: FN_999_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_54::ChunkFns::f_0b5feaaa9243, step: Some(ctb_wasm_sub_85900_45392_54::ChunkFns::f_0b5feaaa9243_step), globals: FN_1002_GLOBALS, callees: FN_1002_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_cda5ba7ffba4, step: None, globals: FN_444_GLOBALS, callees: FN_444_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_a80c88a3f6fd, step: Some(ctb_wasm_sub_85900_45392_4::ChunkFns::f_a80c88a3f6fd_step), globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_92f07e9e1133, step: Some(ctb_wasm_sub_85900_45392_7::ChunkFns::f_92f07e9e1133_step), globals: FN_457_GLOBALS, callees: FN_457_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_48448ca42f48, step: None, globals: FN_691_GLOBALS, callees: FN_691_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_41a4faf2a316, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_41a4faf2a316_step), globals: FN_696_GLOBALS, callees: FN_696_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_48356c50e979, step: None, globals: FN_699_GLOBALS, callees: FN_699_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_5cd7d0c4e390, step: None, globals: FN_727_GLOBALS, callees: FN_727_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_ffd12ec1d41f, step: None, globals: FN_729_GLOBALS, callees: FN_729_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_24::ChunkFns::f_9ed95612d9df, step: None, globals: FN_860_GLOBALS, callees: FN_860_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_26::ChunkFns::f_b2edb622da64, step: None, globals: FN_881_GLOBALS, callees: FN_881_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_2d58f34f37a5, step: None, globals: FN_897_GLOBALS, callees: FN_897_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_33::ChunkFns::f_8732fcb3e354, step: None, globals: FN_917_GLOBALS, callees: FN_917_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_50::ChunkFns::f_bf8973b08001, step: None, globals: FN_995_GLOBALS, callees: FN_995_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_57::ChunkFns::f_a818280ddd82, step: None, globals: FN_1006_GLOBALS, callees: FN_1006_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_64::ChunkFns::f_8082d9524994, step: None, globals: FN_1018_GLOBALS, callees: FN_1018_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_81::ChunkFns::f_ccf0be0777f2, step: None, globals: FN_1036_GLOBALS, callees: FN_1036_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_9cc9d006f34b, step: None, globals: FN_1116_GLOBALS, callees: FN_1116_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_dbd6b4ac6e72, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_d30eaaf7a13e, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_198ae3dbe581, step: None, globals: FN_418_GLOBALS, callees: FN_418_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_aa02c3df3ec3, step: None, globals: FN_238_GLOBALS, callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_ff34f3ccf9aa, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_9aa8d7697867, step: None, globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_7e15bf660ce5, step: None, globals: FN_528_GLOBALS, callees: FN_528_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_e05a86bbf03f, step: None, globals: FN_664_GLOBALS, callees: FN_664_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_28799b53cbe8, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_28799b53cbe8_step), globals: FN_666_GLOBALS, callees: FN_666_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_e62ce41e226b, step: None, globals: FN_697_GLOBALS, callees: FN_697_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_957e701fecf7, step: None, globals: FN_698_GLOBALS, callees: FN_698_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3e7667067826, step: None, globals: FN_715_GLOBALS, callees: FN_715_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_befd86f8944b, step: None, globals: FN_743_GLOBALS, callees: FN_743_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_33b5628ae443, step: None, globals: FN_744_GLOBALS, callees: FN_744_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_39784dba71e5, step: None, globals: FN_746_GLOBALS, callees: FN_746_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_d5383ce4afb3, step: None, globals: FN_755_GLOBALS, callees: FN_755_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_02c9b335bbc5, step: None, globals: FN_795_GLOBALS, callees: FN_795_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_2fd35af06c75, step: None, globals: FN_796_GLOBALS, callees: FN_796_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_22::ChunkFns::f_681077469afe, step: None, globals: FN_848_GLOBALS, callees: FN_848_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_f28554c1cc1e, step: None, globals: FN_865_GLOBALS, callees: FN_865_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_7445be26c575, step: Some(ctb_wasm_sub_85900_45392_25::ChunkFns::f_7445be26c575_step), globals: FN_869_GLOBALS, callees: FN_869_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_63b364dc07c1, step: None, globals: FN_870_GLOBALS, callees: FN_870_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_df32ee1cbd67, step: None, globals: FN_871_GLOBALS, callees: FN_871_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_29::ChunkFns::f_26848877dd68, step: Some(ctb_wasm_sub_85900_45392_29::ChunkFns::f_26848877dd68_step), globals: FN_907_GLOBALS, callees: FN_907_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_30::ChunkFns::f_edfe1923423f, step: None, globals: FN_908_GLOBALS, callees: FN_908_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_31::ChunkFns::f_5c53f5f1442d, step: None, globals: FN_909_GLOBALS, callees: FN_909_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_31::ChunkFns::f_8cc3498e2fd1, step: None, globals: FN_911_GLOBALS, callees: FN_911_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_34::ChunkFns::f_bc74a1af2385, step: None, globals: FN_919_GLOBALS, callees: FN_919_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_37::ChunkFns::f_cf37d94045ae, step: Some(ctb_wasm_sub_85900_45392_37::ChunkFns::f_cf37d94045ae_step), globals: FN_954_GLOBALS, callees: FN_954_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_38::ChunkFns::f_0b8907d82a91, step: Some(ctb_wasm_sub_85900_45392_38::ChunkFns::f_0b8907d82a91_step), globals: FN_955_GLOBALS, callees: FN_955_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_49::ChunkFns::f_f4e615b1ff0a, step: None, globals: FN_994_GLOBALS, callees: FN_994_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_50::ChunkFns::f_7adfe76e7185, step: None, globals: FN_997_GLOBALS, callees: FN_997_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_58::ChunkFns::f_6dc5f368381f, step: None, globals: FN_1007_GLOBALS, callees: FN_1007_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_59::ChunkFns::f_4e294e79092b, step: None, globals: FN_1009_GLOBALS, callees: FN_1009_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_60::ChunkFns::f_5e33bf08e03a, step: None, globals: FN_1010_GLOBALS, callees: FN_1010_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_62::ChunkFns::f_4fc3f21882f5, step: Some(ctb_wasm_sub_85900_45392_62::ChunkFns::f_4fc3f21882f5_step), globals: FN_1012_GLOBALS, callees: FN_1012_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_65::ChunkFns::f_69783d545b68, step: None, globals: FN_1020_GLOBALS, callees: FN_1020_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_66::ChunkFns::f_efc519b81670, step: Some(ctb_wasm_sub_85900_45392_66::ChunkFns::f_efc519b81670_step), globals: FN_1021_GLOBALS, callees: FN_1021_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_67::ChunkFns::f_d11ad1827939, step: None, globals: FN_1022_GLOBALS, callees: FN_1022_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_69::ChunkFns::f_60ef106e8f40, step: Some(ctb_wasm_sub_85900_45392_69::ChunkFns::f_60ef106e8f40_step), globals: FN_1024_GLOBALS, callees: FN_1024_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_71::ChunkFns::f_ac41107afebb, step: Some(ctb_wasm_sub_85900_45392_71::ChunkFns::f_ac41107afebb_step), globals: FN_1026_GLOBALS, callees: FN_1026_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_72::ChunkFns::f_2ecbc21b68eb, step: None, globals: FN_1027_GLOBALS, callees: FN_1027_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_73::ChunkFns::f_7f5c404e7292, step: Some(ctb_wasm_sub_85900_45392_73::ChunkFns::f_7f5c404e7292_step), globals: FN_1028_GLOBALS, callees: FN_1028_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_74::ChunkFns::f_5194ab7fff15, step: None, globals: FN_1029_GLOBALS, callees: FN_1029_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_75::ChunkFns::f_21e4b8741ef1, step: Some(ctb_wasm_sub_85900_45392_75::ChunkFns::f_21e4b8741ef1_step), globals: FN_1030_GLOBALS, callees: FN_1030_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_76::ChunkFns::f_99a6234e8d5f, step: Some(ctb_wasm_sub_85900_45392_76::ChunkFns::f_99a6234e8d5f_step), globals: FN_1031_GLOBALS, callees: FN_1031_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_77::ChunkFns::f_71cf13a1fd2c, step: Some(ctb_wasm_sub_85900_45392_77::ChunkFns::f_71cf13a1fd2c_step), globals: FN_1032_GLOBALS, callees: FN_1032_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_78::ChunkFns::f_ccf31eac8fa2, step: Some(ctb_wasm_sub_85900_45392_78::ChunkFns::f_ccf31eac8fa2_step), globals: FN_1033_GLOBALS, callees: FN_1033_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_79::ChunkFns::f_f8b0115fbb25, step: Some(ctb_wasm_sub_85900_45392_79::ChunkFns::f_f8b0115fbb25_step), globals: FN_1034_GLOBALS, callees: FN_1034_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_80::ChunkFns::f_85d77ba7b144, step: None, globals: FN_1035_GLOBALS, callees: FN_1035_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_34ac45c86c6b, step: None, globals: FN_1067_GLOBALS, callees: FN_1067_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_d1e704d5c941, step: None, globals: FN_1076_GLOBALS, callees: FN_1076_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_73878ebe746f, step: None, globals: FN_1083_GLOBALS, callees: FN_1083_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_66c4c445f72e, step: None, globals: FN_1101_GLOBALS, callees: FN_1101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_e9ee49d70218, step: Some(ctb_wasm_sub_85900_45392_85::ChunkFns::f_e9ee49d70218_step), globals: FN_1111_GLOBALS, callees: FN_1111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_342f97c16463, step: None, globals: FN_1115_GLOBALS, callees: FN_1115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_86::ChunkFns::f_6bf1e64269a6, step: None, globals: FN_1134_GLOBALS, callees: FN_1134_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_61::ChunkFns::f_a34997b236b3, step: None, globals: FN_1011_GLOBALS, callees: FN_1011_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1695cb9053ec, step: None, globals: FN_701_GLOBALS, callees: FN_701_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_c7eee432aeaa, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_c7eee432aeaa_step), globals: FN_702_GLOBALS, callees: FN_702_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_43::ChunkFns::f_8a970505a270, step: None, globals: FN_969_GLOBALS, callees: FN_969_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_64::ChunkFns::f_290b986873f8, step: None, globals: FN_1019_GLOBALS, callees: FN_1019_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_d0b966819e37, step: None, globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_66c84207e297, step: Some(ctb_wasm_sub_85900_45392_5::ChunkFns::f_66c84207e297_step), globals: FN_431_GLOBALS, callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_40::ChunkFns::f_2ea24f860a0c, step: None, globals: FN_960_GLOBALS, callees: FN_960_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_40::ChunkFns::f_b9256a2d7541, step: None, globals: FN_965_GLOBALS, callees: FN_965_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_41::ChunkFns::f_611e04667425, step: None, globals: FN_966_GLOBALS, callees: FN_966_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_42::ChunkFns::f_1f52c9ba2360, step: Some(ctb_wasm_sub_85900_45392_42::ChunkFns::f_1f52c9ba2360_step), globals: FN_967_GLOBALS, callees: FN_967_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_b9889d411f37, step: None, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_9a96fc3e1463, step: None, globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_e5480bb266c3, step: None, globals: FN_417_GLOBALS, callees: FN_417_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_40::ChunkFns::f_ac0991df2598, step: None, globals: FN_962_GLOBALS, callees: FN_962_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_40::ChunkFns::f_2fe2fe7da994, step: None, globals: FN_963_GLOBALS, callees: FN_963_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_c7348f8c66ad, step: None, globals: FN_1081_GLOBALS, callees: FN_1081_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_15757f3a8c86, step: None, globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_55c56528daf3, step: Some(ctb_wasm_sub_85900_45392_3::ChunkFns::f_55c56528daf3_step), globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_1345aab0541b, step: Some(ctb_wasm_sub_85900_45392_4::ChunkFns::f_1345aab0541b_step), globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_55df812e982e, step: Some(ctb_wasm_sub_85900_45392_5::ChunkFns::f_55df812e982e_step), globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_3f35cc07d77d, step: None, globals: FN_442_GLOBALS, callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_2815d6cd4071, step: None, globals: FN_525_GLOBALS, callees: FN_525_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_51215d395059, step: None, globals: FN_652_GLOBALS, callees: FN_652_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_5b6292361445, step: None, globals: FN_659_GLOBALS, callees: FN_659_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_93f2f9ee3f07, step: None, globals: FN_665_GLOBALS, callees: FN_665_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_23dc46f4c49c, step: None, globals: FN_667_GLOBALS, callees: FN_667_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_57ea5f11930e, step: None, globals: FN_669_GLOBALS, callees: FN_669_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_12ef0516ef57, step: None, globals: FN_670_GLOBALS, callees: FN_670_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e_step), globals: FN_675_GLOBALS, callees: FN_675_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e_step), globals: FN_680_GLOBALS, callees: FN_680_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3dbfe9c82391, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_3dbfe9c82391_step), globals: FN_683_GLOBALS, callees: FN_683_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_fddc8cf60d63, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_fddc8cf60d63_step), globals: FN_684_GLOBALS, callees: FN_684_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_46abdabb4b7f, step: None, globals: FN_687_GLOBALS, callees: FN_687_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_840697663657, step: None, globals: FN_688_GLOBALS, callees: FN_688_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_f47761c861f5, step: None, globals: FN_689_GLOBALS, callees: FN_689_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_953e167f6fd9, step: None, globals: FN_690_GLOBALS, callees: FN_690_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3e091db512a5, step: None, globals: FN_700_GLOBALS, callees: FN_700_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_2f2ed3532e4b, step: None, globals: FN_732_GLOBALS, callees: FN_732_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_4930d1b6b671, step: None, globals: FN_735_GLOBALS, callees: FN_735_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_0e9906df573d, step: None, globals: FN_745_GLOBALS, callees: FN_745_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_767728a05e18, step: None, globals: FN_748_GLOBALS, callees: FN_748_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_c066d5d92269, step: None, globals: FN_752_GLOBALS, callees: FN_752_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_8a62801780fc, step: None, globals: FN_757_GLOBALS, callees: FN_757_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_da076aa1ac11, step: None, globals: FN_769_GLOBALS, callees: FN_769_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_c3e3bb93a95c, step: None, globals: FN_770_GLOBALS, callees: FN_770_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_ee85ae3113af, step: None, globals: FN_797_GLOBALS, callees: FN_797_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_140fe917dbec, step: None, globals: FN_799_GLOBALS, callees: FN_799_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_22::ChunkFns::f_0292a513627c, step: None, globals: FN_849_GLOBALS, callees: FN_849_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_23::ChunkFns::f_dc6fd1a160f1, step: Some(ctb_wasm_sub_85900_45392_23::ChunkFns::f_dc6fd1a160f1_step), globals: FN_850_GLOBALS, callees: FN_850_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_23::ChunkFns::f_28ef1307833a, step: Some(ctb_wasm_sub_85900_45392_23::ChunkFns::f_28ef1307833a_step), globals: FN_853_GLOBALS, callees: FN_853_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_23::ChunkFns::f_81ab4d469d6b, step: None, globals: FN_854_GLOBALS, callees: FN_854_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_23::ChunkFns::f_517b59e36612, step: None, globals: FN_855_GLOBALS, callees: FN_855_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_23::ChunkFns::f_c8a146418c38, step: None, globals: FN_859_GLOBALS, callees: FN_859_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_41a421d049ac, step: None, globals: FN_864_GLOBALS, callees: FN_864_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_e9e410df0d19, step: None, globals: FN_872_GLOBALS, callees: FN_872_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_26::ChunkFns::f_54ecba3581b2, step: None, globals: FN_886_GLOBALS, callees: FN_886_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_28::ChunkFns::f_438eefdb3e24, step: None, globals: FN_905_GLOBALS, callees: FN_905_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_28::ChunkFns::f_d15b7f8aea22, step: Some(ctb_wasm_sub_85900_45392_28::ChunkFns::f_d15b7f8aea22_step), globals: FN_906_GLOBALS, callees: FN_906_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_31::ChunkFns::f_5a76922776c8, step: None, globals: FN_910_GLOBALS, callees: FN_910_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_1a153f1ab838, step: None, globals: FN_942_GLOBALS, callees: FN_942_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_a3702cdb7a7c, step: None, globals: FN_943_GLOBALS, callees: FN_943_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_39::ChunkFns::f_dfc0fd51a957, step: Some(ctb_wasm_sub_85900_45392_39::ChunkFns::f_dfc0fd51a957_step), globals: FN_956_GLOBALS, callees: FN_956_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_48::ChunkFns::f_37becbba7a26, step: Some(ctb_wasm_sub_85900_45392_48::ChunkFns::f_37becbba7a26_step), globals: FN_992_GLOBALS, callees: FN_992_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_50::ChunkFns::f_ce1cccce50a1, step: None, globals: FN_998_GLOBALS, callees: FN_998_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_63::ChunkFns::f_0340efd1cdf1, step: None, globals: FN_1015_GLOBALS, callees: FN_1015_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_b91ae1f2c1c4, step: None, globals: FN_1089_GLOBALS, callees: FN_1089_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_e8e7b76c15eb, step: None, globals: FN_1110_GLOBALS, callees: FN_1110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_eb166c8471c1, step: None, globals: FN_1118_GLOBALS, callees: FN_1118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_e6319ed4a117, step: None, globals: FN_1126_GLOBALS, callees: FN_1126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_998d763b696e, step: None, globals: FN_1127_GLOBALS, callees: FN_1127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_c9b7e48ac7e4, step: None, globals: FN_1129_GLOBALS, callees: FN_1129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_661cdc4a0690, step: None, globals: FN_1130_GLOBALS, callees: FN_1130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_86::ChunkFns::f_8b8f3143177a, step: None, globals: FN_1132_GLOBALS, callees: FN_1132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_86::ChunkFns::f_fbb195b57774, step: None, globals: FN_1133_GLOBALS, callees: FN_1133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_30a0dd6055d5, step: Some(ctb_wasm_sub_85900_45392_87::ChunkFns::f_30a0dd6055d5_step), globals: FN_1158_GLOBALS, callees: FN_1158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_30a0dd6055d5, step: Some(ctb_wasm_sub_85900_45392_87::ChunkFns::f_30a0dd6055d5_step), globals: FN_1161_GLOBALS, callees: FN_1161_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_64978de62510, step: None, globals: FN_1117_GLOBALS, callees: FN_1117_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_63::ChunkFns::f_ad39b21c769f, step: None, globals: FN_1013_GLOBALS, callees: FN_1013_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_b630888d216e, step: None, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_f5acae7fb81a, step: None, globals: FN_433_GLOBALS, callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_dae82a84cd8b, step: None, globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_650e30216ba3, step: None, globals: FN_673_GLOBALS, callees: FN_673_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_8a481d2cb690, step: Some(ctb_wasm_sub_85900_45392_19::ChunkFns::f_8a481d2cb690_step), globals: FN_782_GLOBALS, callees: FN_782_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_ff8691d7645b, step: None, globals: FN_273_GLOBALS, callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_91b2e208a76c, step: None, globals: FN_274_GLOBALS, callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_accb4d9299a4, step: None, globals: FN_275_GLOBALS, callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_19389ccd2c29, step: Some(ctb_wasm_sub_85900_45392_3::ChunkFns::f_19389ccd2c29_step), globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_346958ab120b, step: None, globals: FN_277_GLOBALS, callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_a4818715fac1, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_767f42f076e9, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_4620b53be83a, step: Some(ctb_wasm_sub_85900_45392_4::ChunkFns::f_4620b53be83a_step), globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_dcf1dd190472, step: None, globals: FN_425_GLOBALS, callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_f8ef0f944772, step: None, globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_a57c858aa555, step: None, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_19389ccd2c29, step: Some(ctb_wasm_sub_85900_45392_3::ChunkFns::f_19389ccd2c29_step), globals: FN_428_GLOBALS, callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_2f7cea9e2c81, step: None, globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_10c7fa7dbf91, step: None, globals: FN_432_GLOBALS, callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_2ce10a334fcb, step: None, globals: FN_434_GLOBALS, callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_41663754a900, step: None, globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_ca267127283e, step: Some(ctb_wasm_sub_85900_45392_6::ChunkFns::f_ca267127283e_step), globals: FN_440_GLOBALS, callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_6580dbdc6c06, step: Some(ctb_wasm_sub_85900_45392_6::ChunkFns::f_6580dbdc6c06_step), globals: FN_441_GLOBALS, callees: FN_441_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_6e9d8c123dd5, step: None, globals: FN_246_GLOBALS, callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_23ef91c74b44, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_d6fa0fc789c6, step: None, globals: FN_443_GLOBALS, callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_4766a9df9be4, step: None, globals: FN_930_GLOBALS, callees: FN_930_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_40::ChunkFns::f_7ad63cc23fd9, step: Some(ctb_wasm_sub_85900_45392_40::ChunkFns::f_7ad63cc23fd9_step), globals: FN_961_GLOBALS, callees: FN_961_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_a11d4dd6049f, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_2187ad2bf39a, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_15e48738479b, step: None, globals: FN_414_GLOBALS, callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_2187ad2bf39a, step: None, globals: FN_415_GLOBALS, callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_e1d68cbb7984, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_85a2d7a02ec7, step: None, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_1e5063d4d120, step: None, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_5b2411302f03, step: None, globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_771f8f81698e, step: None, globals: FN_412_GLOBALS, callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_b865e6558aa9, step: None, globals: FN_430_GLOBALS, callees: FN_430_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_c5bdf5b3a157, step: None, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_76c2d54a7215, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_76c2d54a7215_step), globals: FN_820_GLOBALS, callees: FN_820_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_43::ChunkFns::f_870937a1dbd6, step: Some(ctb_wasm_sub_85900_45392_43::ChunkFns::f_870937a1dbd6_step), globals: FN_968_GLOBALS, callees: FN_968_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_09ad2beefbfe, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_cc5e4a6b9d94, step: Some(ctb_wasm_sub_85900_45392_4::ChunkFns::f_cc5e4a6b9d94_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_42d343de846f, step: None, globals: FN_455_GLOBALS, callees: FN_455_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_0679a393eccc, step: Some(ctb_wasm_sub_85900_45392_7::ChunkFns::f_0679a393eccc_step), globals: FN_456_GLOBALS, callees: FN_456_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_9f6c0d22cc6b, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_f33ead4112a3, step: None, globals: FN_260_GLOBALS, callees: FN_260_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_b59b881d606c, step: None, globals: FN_254_GLOBALS, callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_f6a254fb5b87, step: None, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_ce8be884cb8b, step: Some(ctb_wasm_sub_85900_45392_3::ChunkFns::f_ce8be884cb8b_step), globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_b802cb7d815e, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_1a557f7b8864, step: None, globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_27814ed50d49, step: Some(ctb_wasm_sub_85900_45392_5::ChunkFns::f_27814ed50d49_step), globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_086a7b6ec1f2, step: None, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_96d7951d695d, step: None, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_f7f5c4fcf68c, step: Some(ctb_wasm_sub_85900_45392_5::ChunkFns::f_f7f5c4fcf68c_step), globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_59648b812bde, step: None, globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_a350e6fbefcb, step: None, globals: FN_436_GLOBALS, callees: FN_436_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_ae86243a8a4f, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_b92be07f7359, step: None, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_0deb4ea8f1a4, step: None, globals: FN_148_GLOBALS, callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_f52a71722c46, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_0aeea153f721, step: None, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_e0be71714855, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_40501469f890, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_8d832825d3fc, step: None, globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_82602be3347c, step: None, globals: FN_787_GLOBALS, callees: FN_787_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_86c1ecb8b287, step: None, globals: FN_821_GLOBALS, callees: FN_821_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_e05412ae9e55, step: None, globals: FN_822_GLOBALS, callees: FN_822_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_d8ed242d9968, step: None, globals: FN_789_GLOBALS, callees: FN_789_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_25787743c724, step: None, globals: FN_234_GLOBALS, callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_2b7c9862567c, step: None, globals: FN_793_GLOBALS, callees: FN_793_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_faae279d0072, step: None, globals: FN_888_GLOBALS, callees: FN_888_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_39::ChunkFns::f_807e1b7397c2, step: None, globals: FN_957_GLOBALS, callees: FN_957_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_39::ChunkFns::f_9e7296f77bf8, step: Some(ctb_wasm_sub_85900_45392_39::ChunkFns::f_9e7296f77bf8_step), globals: FN_958_GLOBALS, callees: FN_958_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_39::ChunkFns::f_27d2dd8c672c, step: None, globals: FN_959_GLOBALS, callees: FN_959_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_40::ChunkFns::f_f08b3e77ed76, step: None, globals: FN_964_GLOBALS, callees: FN_964_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_44::ChunkFns::f_b6910881abb1, step: None, globals: FN_971_GLOBALS, callees: FN_971_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_09d2c7bed553, step: None, globals: FN_1079_GLOBALS, callees: FN_1079_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_7c9a8106a1d9, step: None, globals: FN_788_GLOBALS, callees: FN_788_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_13_GLOBALS, callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_14_GLOBALS, callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_a623ce54693e, step: None, globals: FN_15_GLOBALS, callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_16_GLOBALS, callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_d24a29c8e7ee_step), globals: FN_17_GLOBALS, callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_18_GLOBALS, callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_879d5483db3a, step: None, globals: FN_19_GLOBALS, callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_658d8272fa95, step: None, globals: FN_20_GLOBALS, callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_01c2d7f9d7b2, step: None, globals: FN_22_GLOBALS, callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_50441a3ea1f3, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_50441a3ea1f3_step), globals: FN_23_GLOBALS, callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214_step), globals: FN_24_GLOBALS, callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e32213dd5acb, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_49748d596f79, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_7362f3f988fe, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_29_GLOBALS, callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_5cd122db01d4, step: None, globals: FN_30_GLOBALS, callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_95a5585336de, step: None, globals: FN_31_GLOBALS, callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_6348be1f524a, step: None, globals: FN_32_GLOBALS, callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_5b0f332dec4e, step: None, globals: FN_34_GLOBALS, callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ee5e2a2deec5, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_6392c815ba74, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_6392c815ba74, step: None, globals: FN_37_GLOBALS, callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_078a0d3da50f, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_078a0d3da50f_step), globals: FN_38_GLOBALS, callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_078a0d3da50f, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_078a0d3da50f_step), globals: FN_39_GLOBALS, callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_27f11c69da99, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_a00680d316fe, step: None, globals: FN_45_GLOBALS, callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c00825fc708e, step: None, globals: FN_46_GLOBALS, callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b7baf1d803e9, step: None, globals: FN_47_GLOBALS, callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_48_GLOBALS, callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_49_GLOBALS, callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_50_GLOBALS, callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_51_GLOBALS, callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_52_GLOBALS, callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_53_GLOBALS, callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_54_GLOBALS, callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_55_GLOBALS, callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_56_GLOBALS, callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_64c60db71a4c, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_64c60db71a4c_step), globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c07b2f82863c, step: None, globals: FN_79_GLOBALS, callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f93825ff42f2, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ae768b44b40e, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_d12b908a9b2d, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c20fc0db162b, step: None, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_31051b107969, step: None, globals: FN_111_GLOBALS, callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_56cc3706d30e, step: None, globals: FN_112_GLOBALS, callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_98f2fdbd3b5c, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_ab736df394fd, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_692505b541f0, step: None, globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_7aa690e3a344, step: None, globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_8c20ceb4da65, step: None, globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_b7e2c2800c96, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_d563213a40dc, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_6fda9f90b21b, step: None, globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_7fea24a5c57f, step: None, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_5f690b3001dc, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_7845d8b59a0a, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_1eaba947efe8, step: None, globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_5e607b5b1585, step: None, globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_f473f25eadbc, step: Some(ctb_wasm_sub_85900_45392_1::ChunkFns::f_f473f25eadbc_step), globals: FN_169_GLOBALS, callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c8e4616dfc06, step: None, globals: FN_170_GLOBALS, callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_789a9f36787d, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214_step), globals: FN_179_GLOBALS, callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_a115b9bec3bf, step: None, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_58536ab42c8a, step: None, globals: FN_192_GLOBALS, callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_9750aff44f2b, step: None, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_9404148706de, step: None, globals: FN_237_GLOBALS, callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_5f17f04af3d6, step: None, globals: FN_251_GLOBALS, callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_bfb2b3ae8cdd, step: None, globals: FN_259_GLOBALS, callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_7a0bb1700b63, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_d24a29c8e7ee_step), globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9_step), globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9_step), globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9_step), globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b45fc4e4813f, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ec22f1389054, step: None, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_033b7dcab0ae, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_033b7dcab0ae_step), globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_31c22d459270, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3635f16485dc, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4d5ae129c8f0, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ca9846909cec, step: None, globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_5cd122db01d4, step: None, globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_95a5585336de, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_6348be1f524a, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4fcb11c87883, step: None, globals: FN_340_GLOBALS, callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fdacc8c8597b, step: None, globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_075d812c527c, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_67af27440d48, step: None, globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_a5da11d16e5a, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_a5da11d16e5a_step), globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fd31424232ab, step: None, globals: FN_375_GLOBALS, callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f23483e9a19a, step: None, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c77d269a0534, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_12fe37f9b754, step: None, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_63317674d302, step: None, globals: FN_381_GLOBALS, callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8f1a9dd9742c, step: None, globals: FN_382_GLOBALS, callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e3d42f374098, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3bd03aaca2b7, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_3bd03aaca2b7_step), globals: FN_386_GLOBALS, callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_863c3b5cc01b, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_863c3b5cc01b_step), globals: FN_387_GLOBALS, callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8f0bc7227c55, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_8f0bc7227c55_step), globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4bbcad764bb7, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_4bbcad764bb7_step), globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_5370dcb69599, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_5370dcb69599_step), globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_1b49964b581e, step: None, globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3541d3f7f521, step: None, globals: FN_392_GLOBALS, callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b45a4dffbb10, step: None, globals: FN_393_GLOBALS, callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_17b3deb46881, step: None, globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_358dc34d99d0, step: None, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f88786f70ec7, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_f88786f70ec7_step), globals: FN_396_GLOBALS, callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_49033e40bb0b, step: None, globals: FN_397_GLOBALS, callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_49033e40bb0b, step: None, globals: FN_398_GLOBALS, callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_49033e40bb0b, step: None, globals: FN_399_GLOBALS, callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b55aee4172f6, step: None, globals: FN_401_GLOBALS, callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_402_GLOBALS, callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_403_GLOBALS, callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_c3c08f94b3e4, step: None, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_d41f87d26df3, step: None, globals: FN_498_GLOBALS, callees: FN_498_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_19e62a5f687f, step: None, globals: FN_499_GLOBALS, callees: FN_499_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_515_GLOBALS, callees: FN_515_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_1c7f346a9e06, step: Some(ctb_wasm_sub_85900_45392_9::ChunkFns::f_1c7f346a9e06_step), globals: FN_526_GLOBALS, callees: FN_526_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_c5e8b51b8e6a, step: None, globals: FN_529_GLOBALS, callees: FN_529_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_10::ChunkFns::f_752013239ad8, step: None, globals: FN_535_GLOBALS, callees: FN_535_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_11::ChunkFns::f_d7296216990d, step: None, globals: FN_536_GLOBALS, callees: FN_536_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_ea1a2a43c4f2, step: None, globals: FN_549_GLOBALS, callees: FN_549_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_e59fb5bfe9f4, step: None, globals: FN_556_GLOBALS, callees: FN_556_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_ea3beba456d7, step: None, globals: FN_594_GLOBALS, callees: FN_594_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_723e0b27f8f5, step: None, globals: FN_598_GLOBALS, callees: FN_598_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_eed5d39f6ecb, step: None, globals: FN_602_GLOBALS, callees: FN_602_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ad234cae205c, step: None, globals: FN_603_GLOBALS, callees: FN_603_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_604_GLOBALS, callees: FN_604_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cd04fd23b282, step: None, globals: FN_605_GLOBALS, callees: FN_605_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_606_GLOBALS, callees: FN_606_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_607_GLOBALS, callees: FN_607_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_be44db7a9a93, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_be44db7a9a93_step), globals: FN_614_GLOBALS, callees: FN_614_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_196f89d3dd73, step: None, globals: FN_615_GLOBALS, callees: FN_615_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cd04fd23b282, step: None, globals: FN_616_GLOBALS, callees: FN_616_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_e8d055c0121e, step: None, globals: FN_656_GLOBALS, callees: FN_656_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_57207a815822, step: None, globals: FN_658_GLOBALS, callees: FN_658_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ccb275b3bb84, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_ccb275b3bb84_step), globals: FN_660_GLOBALS, callees: FN_660_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1554ad3ca89f, step: None, globals: FN_661_GLOBALS, callees: FN_661_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_85100e565779, step: None, globals: FN_663_GLOBALS, callees: FN_663_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_80c729177f83, step: None, globals: FN_668_GLOBALS, callees: FN_668_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_20b4cdc19f6f, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_20b4cdc19f6f_step), globals: FN_671_GLOBALS, callees: FN_671_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_c83ded29681a, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_c83ded29681a_step), globals: FN_674_GLOBALS, callees: FN_674_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a2017a5c5fb7, step: None, globals: FN_677_GLOBALS, callees: FN_677_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_20f3c4af4e31, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_20f3c4af4e31_step), globals: FN_679_GLOBALS, callees: FN_679_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3895981f60b1, step: None, globals: FN_681_GLOBALS, callees: FN_681_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1d3724108190, step: None, globals: FN_685_GLOBALS, callees: FN_685_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a4e2c2060e54, step: None, globals: FN_686_GLOBALS, callees: FN_686_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_db47d4307cfd, step: None, globals: FN_703_GLOBALS, callees: FN_703_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_986609c202b7, step: None, globals: FN_704_GLOBALS, callees: FN_704_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_b60e117eea78, step: None, globals: FN_707_GLOBALS, callees: FN_707_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_2573a552290a, step: None, globals: FN_708_GLOBALS, callees: FN_708_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_fed7705fc428, step: None, globals: FN_709_GLOBALS, callees: FN_709_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_43b52f547b0a, step: None, globals: FN_710_GLOBALS, callees: FN_710_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_c7ce7478b0d6, step: None, globals: FN_711_GLOBALS, callees: FN_711_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_7dc8332cc6f8, step: None, globals: FN_716_GLOBALS, callees: FN_716_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_593499bb363d, step: None, globals: FN_731_GLOBALS, callees: FN_731_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_2426c6d5a5e4, step: None, globals: FN_733_GLOBALS, callees: FN_733_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_ab460377807f, step: Some(ctb_wasm_sub_85900_45292_3::ChunkFns::f_ab460377807f_step), globals: FN_734_GLOBALS, callees: FN_734_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_e74f7f3d9d52, step: None, globals: FN_736_GLOBALS, callees: FN_736_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_94ff7ac27c08, step: None, globals: FN_738_GLOBALS, callees: FN_738_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_0dbfad11de06, step: None, globals: FN_740_GLOBALS, callees: FN_740_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_aeba3fd55110, step: None, globals: FN_741_GLOBALS, callees: FN_741_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_33b16f4c237f, step: None, globals: FN_751_GLOBALS, callees: FN_751_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_390cf961b6ef, step: None, globals: FN_761_GLOBALS, callees: FN_761_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_3b6f52475ba7, step: None, globals: FN_768_GLOBALS, callees: FN_768_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_d4770f9763f2, step: None, globals: FN_774_GLOBALS, callees: FN_774_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_aa58829ed814, step: None, globals: FN_775_GLOBALS, callees: FN_775_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_d2ffd45fe2db, step: None, globals: FN_786_GLOBALS, callees: FN_786_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_b3a255b26fb4, step: None, globals: FN_794_GLOBALS, callees: FN_794_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_cc717afd4b8a, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_cc717afd4b8a_step), globals: FN_800_GLOBALS, callees: FN_800_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_cc717afd4b8a, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_cc717afd4b8a_step), globals: FN_801_GLOBALS, callees: FN_801_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_cc717afd4b8a, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_cc717afd4b8a_step), globals: FN_802_GLOBALS, callees: FN_802_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_a14ec1065a9c, step: None, globals: FN_813_GLOBALS, callees: FN_813_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_c95f94da616b, step: None, globals: FN_827_GLOBALS, callees: FN_827_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_8136eb092599, step: None, globals: FN_828_GLOBALS, callees: FN_828_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_ea5c40b926c9, step: None, globals: FN_839_GLOBALS, callees: FN_839_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_ea5c40b926c9, step: None, globals: FN_840_GLOBALS, callees: FN_840_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_0b206c4bbc28, step: None, globals: FN_841_GLOBALS, callees: FN_841_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_4a1cd9bc848a, step: None, globals: FN_842_GLOBALS, callees: FN_842_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_50ae8b7d9dbf, step: None, globals: FN_843_GLOBALS, callees: FN_843_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_4a1cd9bc848a, step: None, globals: FN_844_GLOBALS, callees: FN_844_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_4a1cd9bc848a, step: None, globals: FN_845_GLOBALS, callees: FN_845_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_851_GLOBALS, callees: FN_851_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_23::ChunkFns::f_afb1e4918b1b, step: None, globals: FN_856_GLOBALS, callees: FN_856_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_23::ChunkFns::f_b5fb4891098e, step: None, globals: FN_858_GLOBALS, callees: FN_858_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_94ae7db814db, step: None, globals: FN_862_GLOBALS, callees: FN_862_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_764dd12a70f7, step: None, globals: FN_863_GLOBALS, callees: FN_863_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_88f3cf050fdc, step: None, globals: FN_867_GLOBALS, callees: FN_867_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_5113115d5d93, step: None, globals: FN_868_GLOBALS, callees: FN_868_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_50b04022db4b, step: Some(ctb_wasm_sub_85900_45392_25::ChunkFns::f_50b04022db4b_step), globals: FN_877_GLOBALS, callees: FN_877_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_78af10ebd328, step: None, globals: FN_880_GLOBALS, callees: FN_880_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_26::ChunkFns::f_c68bac8209ef, step: None, globals: FN_882_GLOBALS, callees: FN_882_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_26::ChunkFns::f_85099fdcb3fd, step: None, globals: FN_883_GLOBALS, callees: FN_883_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_26::ChunkFns::f_f6fa0d1d8e33, step: None, globals: FN_884_GLOBALS, callees: FN_884_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_6467bc6b92ec, step: None, globals: FN_891_GLOBALS, callees: FN_891_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_5b479e752dea, step: None, globals: FN_892_GLOBALS, callees: FN_892_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_0b206c4bbc28, step: None, globals: FN_893_GLOBALS, callees: FN_893_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_f69228a9c82f, step: None, globals: FN_894_GLOBALS, callees: FN_894_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_1f1875e11981, step: None, globals: FN_895_GLOBALS, callees: FN_895_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_ca83a6a8f0c4, step: None, globals: FN_896_GLOBALS, callees: FN_896_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_f21332279a0e, step: None, globals: FN_900_GLOBALS, callees: FN_900_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_4342de00ae88, step: None, globals: FN_901_GLOBALS, callees: FN_901_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_4342de00ae88, step: None, globals: FN_902_GLOBALS, callees: FN_902_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_4342de00ae88, step: None, globals: FN_903_GLOBALS, callees: FN_903_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_4342de00ae88, step: None, globals: FN_904_GLOBALS, callees: FN_904_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_32::ChunkFns::f_6989cea5a7ec, step: None, globals: FN_914_GLOBALS, callees: FN_914_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_915_GLOBALS, callees: FN_915_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_32::ChunkFns::f_22e37ce3413b, step: Some(ctb_wasm_sub_85900_45392_32::ChunkFns::f_22e37ce3413b_step), globals: FN_916_GLOBALS, callees: FN_916_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_34::ChunkFns::f_b154d7c4a9ca, step: None, globals: FN_918_GLOBALS, callees: FN_918_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_35::ChunkFns::f_3ca7327219f2, step: None, globals: FN_920_GLOBALS, callees: FN_920_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_9efb4d0d57dd, step: None, globals: FN_921_GLOBALS, callees: FN_921_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_282e539c8f77, step: None, globals: FN_927_GLOBALS, callees: FN_927_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_80a9c7c4ed40, step: None, globals: FN_928_GLOBALS, callees: FN_928_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_14e37e9510ba, step: None, globals: FN_929_GLOBALS, callees: FN_929_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_0a12e1c4c0e0, step: None, globals: FN_932_GLOBALS, callees: FN_932_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_d393266365c7, step: None, globals: FN_933_GLOBALS, callees: FN_933_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_51b07c01adb9, step: Some(ctb_wasm_sub_85900_45392_36::ChunkFns::f_51b07c01adb9_step), globals: FN_934_GLOBALS, callees: FN_934_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_d5272f1fdc3b, step: None, globals: FN_935_GLOBALS, callees: FN_935_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_5ed3eb9dd044, step: Some(ctb_wasm_sub_85900_45392_36::ChunkFns::f_5ed3eb9dd044_step), globals: FN_937_GLOBALS, callees: FN_937_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_328425890501, step: Some(ctb_wasm_sub_85900_45392_36::ChunkFns::f_328425890501_step), globals: FN_938_GLOBALS, callees: FN_938_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_1c24293e65ea, step: None, globals: FN_940_GLOBALS, callees: FN_940_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_764dd12a70f7, step: None, globals: FN_941_GLOBALS, callees: FN_941_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_946_GLOBALS, callees: FN_946_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_45::ChunkFns::f_a920688d6b16, step: None, globals: FN_975_GLOBALS, callees: FN_975_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_46::ChunkFns::f_93d3ad103ba2, step: None, globals: FN_988_GLOBALS, callees: FN_988_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_50::ChunkFns::f_9196be793228, step: Some(ctb_wasm_sub_85900_45392_50::ChunkFns::f_9196be793228_step), globals: FN_996_GLOBALS, callees: FN_996_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_63::ChunkFns::f_bda0817a63ea, step: None, globals: FN_1014_GLOBALS, callees: FN_1014_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_63::ChunkFns::f_d5bd4b91ad1a, step: None, globals: FN_1017_GLOBALS, callees: FN_1017_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_68::ChunkFns::f_72a570aa5df9, step: None, globals: FN_1023_GLOBALS, callees: FN_1023_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_82::ChunkFns::f_fed403eb3261, step: None, globals: FN_1037_GLOBALS, callees: FN_1037_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_576613c46548, step: None, globals: FN_1039_GLOBALS, callees: FN_1039_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_9c52a9f1aef1, step: None, globals: FN_1058_GLOBALS, callees: FN_1058_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_8136eb092599, step: None, globals: FN_1071_GLOBALS, callees: FN_1071_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_e71b1af6ebec, step: None, globals: FN_1073_GLOBALS, callees: FN_1073_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_82c2ce03455a, step: None, globals: FN_1075_GLOBALS, callees: FN_1075_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_0b206c4bbc28, step: None, globals: FN_1080_GLOBALS, callees: FN_1080_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_62efcfb54618, step: None, globals: FN_1082_GLOBALS, callees: FN_1082_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_b2d7d23da449, step: None, globals: FN_1085_GLOBALS, callees: FN_1085_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_b5815cf2666a, step: None, globals: FN_1088_GLOBALS, callees: FN_1088_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_a995a0a5f70d, step: None, globals: FN_1091_GLOBALS, callees: FN_1091_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_1099_GLOBALS, callees: FN_1099_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_ca9da462ea4c, step: None, globals: FN_1102_GLOBALS, callees: FN_1102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_34da304ce774, step: None, globals: FN_1104_GLOBALS, callees: FN_1104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_ea5c40b926c9, step: None, globals: FN_1105_GLOBALS, callees: FN_1105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_ea5c40b926c9, step: None, globals: FN_1106_GLOBALS, callees: FN_1106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_34da304ce774, step: None, globals: FN_1107_GLOBALS, callees: FN_1107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_4719339eb675, step: None, globals: FN_1109_GLOBALS, callees: FN_1109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_17d252a39edb, step: None, globals: FN_1120_GLOBALS, callees: FN_1120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_09a0486642f7, step: None, globals: FN_1121_GLOBALS, callees: FN_1121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_a021dfccccfc, step: None, globals: FN_1122_GLOBALS, callees: FN_1122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_cc22aaf1ed61, step: None, globals: FN_1123_GLOBALS, callees: FN_1123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_792fcef6cd3c, step: Some(ctb_wasm_sub_85900_45392_85::ChunkFns::f_792fcef6cd3c_step), globals: FN_1124_GLOBALS, callees: FN_1124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_aad9d83dd600, step: None, globals: FN_1125_GLOBALS, callees: FN_1125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_264c98baeb35, step: None, globals: FN_1128_GLOBALS, callees: FN_1128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_86::ChunkFns::f_b7e9e99fca07, step: None, globals: FN_1131_GLOBALS, callees: FN_1131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_86::ChunkFns::f_9d26337d521c, step: None, globals: FN_1136_GLOBALS, callees: FN_1136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_de3daf226795, step: None, globals: FN_1139_GLOBALS, callees: FN_1139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214_step), globals: FN_1144_GLOBALS, callees: FN_1144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214_step), globals: FN_1145_GLOBALS, callees: FN_1145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214_step), globals: FN_1146_GLOBALS, callees: FN_1146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_e89f26e7d1a6, step: Some(ctb_wasm_sub_85900_45392_87::ChunkFns::f_e89f26e7d1a6_step), globals: FN_1147_GLOBALS, callees: FN_1147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214_step), globals: FN_1159_GLOBALS, callees: FN_1159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_1169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_1206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_1210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_1218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_1221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_1232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_1237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_1238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_6d5265fcbf68, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_4e2a26cba449, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_8fd1234f4cfd, step: None, globals: &[], callees: FN_1241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_494cd64e3194, step: None, globals: FN_1244_GLOBALS, callees: FN_1244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_1252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_ec3f63d741ec, step: None, globals: &[], callees: FN_1253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_ec3f63d741ec, step: None, globals: &[], callees: FN_1254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_5e97f7cdfa32, step: None, globals: &[], callees: FN_1255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_3d02f923934e, step: None, globals: &[], callees: FN_1256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_1257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_ec3f63d741ec, step: None, globals: &[], callees: FN_1258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_d2b7d48467ec, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_adf501fd7ced, step: None, globals: FN_43_GLOBALS, callees: FN_43_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9ebdc246b26f, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_1189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_1199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_1201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_1203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_1208_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_15e58dbbd071, step: None, globals: FN_447_GLOBALS, callees: FN_447_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_6bb1c839f06e, step: None, globals: FN_450_GLOBALS, callees: FN_450_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_4799812393f5, step: None, globals: FN_454_GLOBALS, callees: FN_454_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_d91b93809008, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_bacd2b374678, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_c1412d562b09, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_cb3630b89906, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_63::ChunkFns::f_7c73120f3fa2, step: None, globals: FN_1016_GLOBALS, callees: FN_1016_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_a522e4fd1c88, step: None, globals: FN_449_GLOBALS, callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_e8f49aa90360, step: None, globals: FN_453_GLOBALS, callees: FN_453_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_5ee12175f994, step: Some(ctb_wasm_sub_85900_45392_2::ChunkFns::f_5ee12175f994_step), globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_df91b7bee529, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_4e2a04462a9a, step: None, globals: FN_215_GLOBALS, callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_4dd0f5e005e3, step: None, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_f5c4c3f27410, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_ed6d95b4b6fe, step: None, globals: FN_235_GLOBALS, callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_fd75de8cc408, step: None, globals: FN_451_GLOBALS, callees: FN_451_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_12::ChunkFns::f_166c8756181c, step: None, globals: FN_545_GLOBALS, callees: FN_545_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3016506ff29e, step: None, globals: FN_655_GLOBALS, callees: FN_655_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_c4e6272962c5, step: None, globals: FN_725_GLOBALS, callees: FN_725_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_977e668d285c, step: None, globals: FN_241_GLOBALS, callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a2659f415753, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_a2659f415753_step), globals: FN_639_GLOBALS, callees: FN_639_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_de4647157709, step: None, globals: FN_448_GLOBALS, callees: FN_448_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_468583323187, step: None, globals: FN_452_GLOBALS, callees: FN_452_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_6::ChunkFns::f_e90666034e45, step: None, globals: FN_446_GLOBALS, callees: FN_446_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_15::ChunkFns::f_3ab37cd17fd1, step: None, globals: FN_583_GLOBALS, callees: FN_583_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_16::ChunkFns::f_5289c84fbdf3, step: Some(ctb_wasm_sub_85900_45392_16::ChunkFns::f_5289c84fbdf3_step), globals: FN_584_GLOBALS, callees: FN_584_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_16::ChunkFns::f_5da205c4f81e, step: None, globals: FN_585_GLOBALS, callees: FN_585_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_13713bcf9e91, step: None, globals: FN_110_GLOBALS, callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_373adc99d851, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_eb3dd7d6e56f, step: None, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_5177bcca4061, step: None, globals: FN_195_GLOBALS, callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_baddd49e678f, step: None, globals: FN_198_GLOBALS, callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_39df4217c7cc, step: None, globals: FN_199_GLOBALS, callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_d0b82160013a, step: None, globals: FN_200_GLOBALS, callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_d39069e581a8, step: None, globals: FN_202_GLOBALS, callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_b2efa7accdd6, step: None, globals: FN_203_GLOBALS, callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_6afa3c6b1496, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_436eef769dd0, step: None, globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_782114581b50, step: None, globals: FN_247_GLOBALS, callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_2f7f84c6458b, step: None, globals: FN_249_GLOBALS, callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_cf0f252c893e, step: None, globals: FN_257_GLOBALS, callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_c6d41a6c0eaa, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_3eab49e320d3, step: None, globals: FN_557_GLOBALS, callees: FN_557_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c80f0c9f4aff, step: None, globals: FN_599_GLOBALS, callees: FN_599_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cfebf1ec7ebd, step: None, globals: FN_600_GLOBALS, callees: FN_600_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_5ac996ab1fa8, step: None, globals: FN_654_GLOBALS, callees: FN_654_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_007bd6310db5, step: None, globals: FN_926_GLOBALS, callees: FN_926_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_b4ef9b949f78, step: None, globals: FN_1086_GLOBALS, callees: FN_1086_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_680159fa23b5, step: None, globals: FN_650_GLOBALS, callees: FN_650_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_dcd785fc03af, step: None, globals: FN_784_GLOBALS, callees: FN_784_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_4aefb03ad076, step: None, globals: FN_759_GLOBALS, callees: FN_759_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_7c458e758b61, step: None, globals: FN_242_GLOBALS, callees: FN_242_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_01569baf7cf5, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_d15c64bac7a0, step: Some(ctb_wasm_sub_85900_45392_1::ChunkFns::f_d15c64bac7a0_step), globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_22287f9dc296, step: Some(ctb_wasm_sub_85900_45392_1::ChunkFns::f_22287f9dc296_step), globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_c4ecf63d8229, step: Some(ctb_wasm_sub_85900_45392_1::ChunkFns::f_c4ecf63d8229_step), globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_d18c018c75a0, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_88774dffcb26, step: None, globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_896a23b7b196, step: None, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_d23c2f7c13e4, step: None, globals: FN_232_GLOBALS, callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_63e3d2c7d3fc, step: None, globals: FN_233_GLOBALS, callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_f858e1e03ca4, step: None, globals: FN_244_GLOBALS, callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_800ae7fa4321, step: None, globals: FN_245_GLOBALS, callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_14::ChunkFns::f_7ee5826a00f5, step: None, globals: FN_581_GLOBALS, callees: FN_581_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_18::ChunkFns::f_a0bd49bfc8dc, step: None, globals: FN_587_GLOBALS, callees: FN_587_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_8be4e1075a4c, step: None, globals: FN_758_GLOBALS, callees: FN_758_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_7a1f3fa8aa94, step: None, globals: FN_692_GLOBALS, callees: FN_692_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_8aed92d5c6f6, step: None, globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_5d63007f5b58, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_6e06760f5c25, step: None, globals: FN_236_GLOBALS, callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_21d7e0f0da05, step: None, globals: FN_248_GLOBALS, callees: FN_248_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_826038d09e1e, step: Some(ctb_wasm_sub_85900_45392_3::ChunkFns::f_826038d09e1e_step), globals: FN_239_GLOBALS, callees: FN_239_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_607c4d73c526, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_0e27547ba06d, step: None, globals: FN_256_GLOBALS, callees: FN_256_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_d31d41116fd7, step: Some(ctb_wasm_sub_85900_45392_1::ChunkFns::f_d31d41116fd7_step), globals: FN_157_GLOBALS, callees: FN_157_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_3ae393b91921, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_d3502f155349, step: None, globals: FN_409_GLOBALS, callees: FN_409_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a3499f2ce77e, step: None, globals: FN_693_GLOBALS, callees: FN_693_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_531cb428cdfd, step: None, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9b294a19f372, step: None, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_adc042fd7a9b, step: None, globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_0bf0e4d4516a, step: None, globals: FN_184_GLOBALS, callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_2d790bbefaa7, step: Some(ctb_wasm_sub_85900_45392_1::ChunkFns::f_2d790bbefaa7_step), globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_1d4a1b81233f, step: None, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_61902bf00801, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_48571660fd40, step: None, globals: FN_201_GLOBALS, callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_53fb5c9fd723, step: None, globals: FN_204_GLOBALS, callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_46a51e46bdbe, step: None, globals: FN_255_GLOBALS, callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_a891ecdae357, step: None, globals: FN_408_GLOBALS, callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_ce31c15cbeaa, step: None, globals: FN_566_GLOBALS, callees: FN_566_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_14::ChunkFns::f_3a5da176cd35, step: None, globals: FN_577_GLOBALS, callees: FN_577_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_14::ChunkFns::f_8b07d679a620, step: None, globals: FN_578_GLOBALS, callees: FN_578_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_14::ChunkFns::f_309fde0481ae, step: None, globals: FN_579_GLOBALS, callees: FN_579_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_14::ChunkFns::f_888952c7d709, step: None, globals: FN_580_GLOBALS, callees: FN_580_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_15::ChunkFns::f_9f58b3cadd5c, step: None, globals: FN_582_GLOBALS, callees: FN_582_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_17::ChunkFns::f_8006335e36cb, step: None, globals: FN_586_GLOBALS, callees: FN_586_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_f667f6617623, step: None, globals: FN_588_GLOBALS, callees: FN_588_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1a00fb871cc2, step: None, globals: FN_694_GLOBALS, callees: FN_694_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_95806ac8c541, step: None, globals: FN_695_GLOBALS, callees: FN_695_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_8774169239dc, step: None, globals: FN_720_GLOBALS, callees: FN_720_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_531b77a780a4, step: None, globals: FN_722_GLOBALS, callees: FN_722_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_398668cfc875, step: None, globals: FN_723_GLOBALS, callees: FN_723_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_8a0556910ed5, step: None, globals: FN_742_GLOBALS, callees: FN_742_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_fb9486417dee, step: None, globals: FN_764_GLOBALS, callees: FN_764_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_43a1a9f97a84, step: None, globals: FN_817_GLOBALS, callees: FN_817_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_bd88bfdab206, step: None, globals: FN_818_GLOBALS, callees: FN_818_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_ec6a66a8d428, step: None, globals: FN_819_GLOBALS, callees: FN_819_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_fb9486417dee, step: None, globals: FN_1060_GLOBALS, callees: FN_1060_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_f491de4e7956, step: None, globals: FN_1078_GLOBALS, callees: FN_1078_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_1205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_1209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_1229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_a23c72741bf5, step: None, globals: &[], callees: FN_1261_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8339532bc289, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_ce78b5ebbb4d, step: None, globals: FN_753_GLOBALS, callees: FN_753_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7670c2866977, step: None, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_102946209b82, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_102946209b82_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ec3bb393941c, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e25e2ffb3b90, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b392634b54c2, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_945503bfc797, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_62cc71966af2, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_0c8f0acb46f8, step: None, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_eaeb0cccca38, step: None, globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_93c210ee1293, step: None, globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_622ab6698aab, step: None, globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_377b3c13c82c, step: None, globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_3ad746820c83, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_828f164e3907, step: None, globals: FN_231_GLOBALS, callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_0e97d0e2cbf9, step: None, globals: FN_243_GLOBALS, callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_a298a4cb27e0, step: None, globals: FN_250_GLOBALS, callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_e72e0f0be48b, step: None, globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_19d8c6f3a944, step: None, globals: FN_258_GLOBALS, callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_16604d62e920, step: None, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_619aebf7594c, step: None, globals: FN_478_GLOBALS, callees: FN_478_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_06e18e3ee2ac, step: None, globals: FN_479_GLOBALS, callees: FN_479_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_d772b7617cf4, step: None, globals: FN_546_GLOBALS, callees: FN_546_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_7d23ff785406, step: None, globals: FN_547_GLOBALS, callees: FN_547_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_2f601ea428cb, step: None, globals: FN_548_GLOBALS, callees: FN_548_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_88dc7fad90d3, step: None, globals: FN_554_GLOBALS, callees: FN_554_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_7ac9c0227759, step: None, globals: FN_555_GLOBALS, callees: FN_555_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_823ac0f63fae, step: None, globals: FN_558_GLOBALS, callees: FN_558_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_9f1f750f634a, step: None, globals: FN_559_GLOBALS, callees: FN_559_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_166bd8fdb418, step: None, globals: FN_560_GLOBALS, callees: FN_560_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_9d2071a34b13, step: None, globals: FN_562_GLOBALS, callees: FN_562_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_05afa71f9ecc, step: None, globals: FN_563_GLOBALS, callees: FN_563_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_bdb9e144d4ae, step: None, globals: FN_564_GLOBALS, callees: FN_564_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_4474cd0f6025, step: None, globals: FN_565_GLOBALS, callees: FN_565_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_a0facf4ab279, step: None, globals: FN_567_GLOBALS, callees: FN_567_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_5f3f824af017, step: None, globals: FN_568_GLOBALS, callees: FN_568_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_69ac1fa81fc2, step: None, globals: FN_570_GLOBALS, callees: FN_570_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_8704edd364ef, step: None, globals: FN_571_GLOBALS, callees: FN_571_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_637b406d1369, step: None, globals: FN_572_GLOBALS, callees: FN_572_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_d4494bd59fc8, step: None, globals: FN_573_GLOBALS, callees: FN_573_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_c5a874d9a922, step: None, globals: FN_574_GLOBALS, callees: FN_574_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_14::ChunkFns::f_dace99d024ee, step: None, globals: FN_575_GLOBALS, callees: FN_575_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_14::ChunkFns::f_cbab2e5ee7c6, step: None, globals: FN_576_GLOBALS, callees: FN_576_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_358b5979eb4a, step: None, globals: FN_591_GLOBALS, callees: FN_591_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_1f0f006c6524, step: None, globals: FN_592_GLOBALS, callees: FN_592_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_e82bfb618548, step: None, globals: FN_593_GLOBALS, callees: FN_593_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_017d6f3795cb, step: None, globals: FN_629_GLOBALS, callees: FN_629_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e1d508699f63, step: None, globals: FN_635_GLOBALS, callees: FN_635_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7cbfb6bdd2ba, step: None, globals: FN_649_GLOBALS, callees: FN_649_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_81d8dde14847, step: None, globals: FN_653_GLOBALS, callees: FN_653_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_fad5457b19a7, step: None, globals: FN_672_GLOBALS, callees: FN_672_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ce87a6d85163, step: None, globals: FN_714_GLOBALS, callees: FN_714_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_19257c96bc35, step: None, globals: FN_717_GLOBALS, callees: FN_717_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_349f57714ffe, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_349f57714ffe_step), globals: FN_718_GLOBALS, callees: FN_718_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_469e3b111217, step: None, globals: FN_721_GLOBALS, callees: FN_721_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_dfcaeaaaae7f, step: None, globals: FN_773_GLOBALS, callees: FN_773_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_702306420d8a, step: None, globals: FN_776_GLOBALS, callees: FN_776_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_5c27165b61c3, step: None, globals: FN_783_GLOBALS, callees: FN_783_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_090f9bec30c2, step: Some(ctb_wasm_sub_85900_45392_20::ChunkFns::f_090f9bec30c2_step), globals: FN_792_GLOBALS, callees: FN_792_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_9292fb0b8694, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_9292fb0b8694_step), globals: FN_806_GLOBALS, callees: FN_806_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_f488d50661c2, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_f488d50661c2_step), globals: FN_807_GLOBALS, callees: FN_807_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_fd989a18b022, step: None, globals: FN_811_GLOBALS, callees: FN_811_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_236f813143c9, step: None, globals: FN_923_GLOBALS, callees: FN_923_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_f46a4f22d9dd, step: Some(ctb_wasm_sub_85900_45392_36::ChunkFns::f_f46a4f22d9dd_step), globals: FN_924_GLOBALS, callees: FN_924_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_295ec61ebea4, step: None, globals: FN_925_GLOBALS, callees: FN_925_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_43::ChunkFns::f_5c8fd6961869, step: None, globals: FN_970_GLOBALS, callees: FN_970_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_9940e4f38525, step: None, globals: FN_1051_GLOBALS, callees: FN_1051_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_73d8996360d6, step: None, globals: FN_1052_GLOBALS, callees: FN_1052_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_5fac0e632c17, step: Some(ctb_wasm_sub_85900_45392_83::ChunkFns::f_5fac0e632c17_step), globals: FN_1053_GLOBALS, callees: FN_1053_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_e934ce383ede, step: None, globals: FN_1054_GLOBALS, callees: FN_1054_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_e31ca8653037, step: None, globals: FN_1055_GLOBALS, callees: FN_1055_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_f3ea5906f703, step: None, globals: FN_1056_GLOBALS, callees: FN_1056_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_f93b7924e1af, step: None, globals: FN_1059_GLOBALS, callees: FN_1059_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_9cbe02c089ce, step: None, globals: FN_1084_GLOBALS, callees: FN_1084_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_1bf1a876b4b4, step: None, globals: FN_1114_GLOBALS, callees: FN_1114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_9e3f956c3564, step: None, globals: FN_1119_GLOBALS, callees: FN_1119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_1234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_1245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45092_4::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_1246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45092_4::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_1262_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_fec5bc7a2a95, step: None, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_50f50d9023b5, step: None, globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_2db6ec27cd87, step: None, globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_043cd62ed8d0, step: None, globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45392_3::ChunkFns::f_1f76406db125, step: None, globals: FN_240_GLOBALS, callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_fea776ca3b0d, step: None, globals: FN_626_GLOBALS, callees: FN_626_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_d3e02b5e41f1, step: None, globals: FN_719_GLOBALS, callees: FN_719_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_804c612c7f7e, step: None, globals: FN_805_GLOBALS, callees: FN_805_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_1220_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_65342b9df68a, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_167e5e154f26, step: None, globals: FN_4_GLOBALS, callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b3cea375d804, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f033f11b6e28, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_63812f0c342e, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_a092cf89e7f0, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_a389100af5da, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9e345d67406c, step: None, globals: FN_12_GLOBALS, callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_33_GLOBALS, callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c28a8614cf4c, step: None, globals: FN_40_GLOBALS, callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_df7ae99ccb4e, step: None, globals: FN_41_GLOBALS, callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_57a59ae1d73c, step: None, globals: FN_42_GLOBALS, callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_79e5a796c0a1, step: None, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d5a37d12018f, step: None, globals: FN_60_GLOBALS, callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544_step), globals: FN_61_GLOBALS, callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3928a3ae449e, step: None, globals: FN_62_GLOBALS, callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9389bb02341d, step: None, globals: FN_63_GLOBALS, callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_167e5e154f26, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f221c7f1fbd1, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3eeee9cae650, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_37e9724b6bc6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_af6e6b4be306, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_755fd49ff3f8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_acffd3f931d9, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_04c09b9e4e8d, step: None, globals: FN_73_GLOBALS, callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e0dbb4c25749, step: None, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ac402e1e40e9, step: None, globals: FN_76_GLOBALS, callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a64c68dea688, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_76ccd768e6a4, step: None, globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_11b79edcaba8, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b7d80c9b5096, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e3398a772713, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_ab938c6cca7c, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_5af83c7a2d1d, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_29d387fcd18c, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a522fb0a4946, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_66d5f181a7fb, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_1ddb1cd6581e, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_38cc5ece5d1a, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_7af7d2b1ff70, step: None, globals: FN_113_GLOBALS, callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_0537b6f7e927, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_62fb72ee891c, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_ff14bbb54121, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_fa7a221780a9, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_6a65d753af9f, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_d18356610c1e, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_f69225504120, step: None, globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_37c1100a282f, step: None, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_ce748aeeb3ca, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_58b8cdf7c097, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_33ae00f50df1, step: None, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_c7e36477bae1, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_6d95d9aace2f, step: None, globals: FN_144_GLOBALS, callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_2d27bbbe5880, step: None, globals: FN_145_GLOBALS, callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_9810337b827e, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_7a3f3f87ef7d, step: None, globals: FN_156_GLOBALS, callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_c02269717abd, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_75f82526eb60, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_8ae0746ab99b, step: None, globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_ef1d286cf98e, step: None, globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e0a265156abe, step: None, globals: FN_171_GLOBALS, callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_000ba57be2e5, step: None, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9a693e83c76f, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5392ce95bbc2, step: None, globals: FN_176_GLOBALS, callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dc0278cf9327, step: None, globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b628ba0d8a8a, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_b628ba0d8a8a_step), globals: FN_181_GLOBALS, callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f26a1a69752e, step: None, globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_9eab637dc9a6, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_34aef8d37718, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_456e030abad8, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_a8410a18d9c7, step: None, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_16153a35ea9f, step: None, globals: FN_205_GLOBALS, callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_18600e12355f, step: None, globals: FN_206_GLOBALS, callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_994781be21d8, step: None, globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_ae177782ac1a, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fa8f8ae09d49, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_fa8f8ae09d49_step), globals: FN_225_GLOBALS, callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fa8f8ae09d49, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_fa8f8ae09d49_step), globals: FN_226_GLOBALS, callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_327a9dc53a25, step: None, globals: FN_227_GLOBALS, callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_c46babfe0ee0, step: None, globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_2::ChunkFns::f_994781be21d8, step: None, globals: FN_229_GLOBALS, callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_be9e0967a324, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_766a0be9d456, step: Some(ctb_wasm_sub_85900_45392_4::ChunkFns::f_766a0be9d456_step), globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_eff30b2a55a1, step: None, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_820f6e70b249, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_4::ChunkFns::f_bcaabe82f719, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d5a37d12018f, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_38165b4e9977, step: None, globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab_step), globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_167e5e154f26, step: None, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b3cea375d804, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_765986c3ab42, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_1b7182ea67f6, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_dfa72274294b, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8719118dd87a, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f033f11b6e28, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_63812f0c342e, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fa8f8ae09d49, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_fa8f8ae09d49_step), globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_46cd4afef186, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_46cd4afef186_step), globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2f0187f188b1, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_1d52d09412ed, step: None, globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_6a7120350e86, step: None, globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bfebf3c39110, step: None, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_7a999835efd8, step: None, globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0f40370ab253, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2d37d0151a4b, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_2d37d0151a4b_step), globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_64f6ae16f379, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_64f6ae16f379_step), globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8db473972ef2, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_8db473972ef2_step), globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab_step), globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9f51cd0c4bd5, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f6747987ab99, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9eba63cf7ced, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_9eba63cf7ced_step), globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057_step), globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e_step), globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b56c6eb9e6b2, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_b56c6eb9e6b2_step), globals: FN_371_GLOBALS, callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057_step), globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e_step), globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c679114596bc, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9ed4d037da3c, step: None, globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ed3f91e23729, step: None, globals: FN_400_GLOBALS, callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_5::ChunkFns::f_d8718b9fc500, step: None, globals: FN_410_GLOBALS, callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_0de5a761a9bb, step: Some(ctb_wasm_sub_85900_45392_7::ChunkFns::f_0de5a761a9bb_step), globals: FN_459_GLOBALS, callees: FN_459_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_b2f15e3d56af, step: None, globals: FN_460_GLOBALS, callees: FN_460_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_746eed14d69d, step: None, globals: FN_461_GLOBALS, callees: FN_461_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_5a14d6c2a972, step: Some(ctb_wasm_sub_85900_45392_7::ChunkFns::f_5a14d6c2a972_step), globals: FN_462_GLOBALS, callees: FN_462_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_746eed14d69d, step: None, globals: FN_463_GLOBALS, callees: FN_463_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_464_GLOBALS, callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_465_GLOBALS, callees: FN_465_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_598ff0b32e75, step: None, globals: FN_466_GLOBALS, callees: FN_466_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_6a7120350e86, step: None, globals: FN_467_GLOBALS, callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9ff16aba9fb7, step: None, globals: FN_468_GLOBALS, callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_05ca1b50312b, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_05ca1b50312b_step), globals: FN_469_GLOBALS, callees: FN_469_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bfcb5566f397, step: None, globals: FN_470_GLOBALS, callees: FN_470_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_110dbc0ca747, step: None, globals: FN_471_GLOBALS, callees: FN_471_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_192b42f39b91, step: None, globals: FN_472_GLOBALS, callees: FN_472_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_3951301054cf, step: None, globals: FN_473_GLOBALS, callees: FN_473_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_57cef4532dcc, step: None, globals: FN_474_GLOBALS, callees: FN_474_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_1edc2f5fef64, step: None, globals: FN_475_GLOBALS, callees: FN_475_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9d83e1a2f3b9, step: None, globals: FN_476_GLOBALS, callees: FN_476_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f55db4d3b2ec, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_f55db4d3b2ec_step), globals: FN_477_GLOBALS, callees: FN_477_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8ab902086435, step: None, globals: FN_480_GLOBALS, callees: FN_480_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ed57a825b057, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_ed57a825b057_step), globals: FN_481_GLOBALS, callees: FN_481_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bed4f4528c3a, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_bed4f4528c3a_step), globals: FN_482_GLOBALS, callees: FN_482_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_923b22a31195, step: None, globals: FN_483_GLOBALS, callees: FN_483_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_484_GLOBALS, callees: FN_484_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c6d7c5850211, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_c6d7c5850211_step), globals: FN_485_GLOBALS, callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a9f78c6a20d1, step: None, globals: FN_486_GLOBALS, callees: FN_486_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_487_GLOBALS, callees: FN_487_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_134bec651ac3, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_134bec651ac3_step), globals: FN_488_GLOBALS, callees: FN_488_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_587b8ce74919, step: None, globals: FN_489_GLOBALS, callees: FN_489_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dc0278cf9327, step: None, globals: FN_490_GLOBALS, callees: FN_490_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dc0278cf9327, step: None, globals: FN_491_GLOBALS, callees: FN_491_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_492_GLOBALS, callees: FN_492_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_2045b80cdba1, step: None, globals: FN_493_GLOBALS, callees: FN_493_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1_step), globals: FN_494_GLOBALS, callees: FN_494_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1_step), globals: FN_495_GLOBALS, callees: FN_495_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_87ade5bad1e2, step: None, globals: FN_496_GLOBALS, callees: FN_496_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_af293c91fa43, step: None, globals: FN_497_GLOBALS, callees: FN_497_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_195036a38f8c, step: None, globals: FN_500_GLOBALS, callees: FN_500_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_5b32bc09b677, step: None, globals: FN_501_GLOBALS, callees: FN_501_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_cf53f56be0fe, step: Some(ctb_wasm_sub_85900_45392_7::ChunkFns::f_cf53f56be0fe_step), globals: FN_502_GLOBALS, callees: FN_502_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_58e6d71ffdcb, step: Some(ctb_wasm_sub_85900_45392_7::ChunkFns::f_58e6d71ffdcb_step), globals: FN_503_GLOBALS, callees: FN_503_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_7eb62f02c45c, step: Some(ctb_wasm_sub_85900_45392_7::ChunkFns::f_7eb62f02c45c_step), globals: FN_504_GLOBALS, callees: FN_504_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_acb37fb272c4, step: Some(ctb_wasm_sub_85900_45392_7::ChunkFns::f_acb37fb272c4_step), globals: FN_505_GLOBALS, callees: FN_505_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_72c06f8ac53d, step: Some(ctb_wasm_sub_85900_45392_7::ChunkFns::f_72c06f8ac53d_step), globals: FN_506_GLOBALS, callees: FN_506_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_2ee516b91422, step: Some(ctb_wasm_sub_85900_45392_7::ChunkFns::f_2ee516b91422_step), globals: FN_507_GLOBALS, callees: FN_507_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_7ce857af4194, step: Some(ctb_wasm_sub_85900_45392_8::ChunkFns::f_7ce857af4194_step), globals: FN_508_GLOBALS, callees: FN_508_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_ad468208d3da, step: None, globals: FN_509_GLOBALS, callees: FN_509_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_1b4eff79a883, step: None, globals: FN_510_GLOBALS, callees: FN_510_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_f7d3f5e8ea4b, step: None, globals: FN_511_GLOBALS, callees: FN_511_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_ddd5f9cc13dc, step: None, globals: FN_512_GLOBALS, callees: FN_512_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_18f5087cc3c1, step: None, globals: FN_513_GLOBALS, callees: FN_513_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_1361777e1059, step: None, globals: FN_514_GLOBALS, callees: FN_514_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_aecb51d2c0d8, step: Some(ctb_wasm_sub_85900_45392_8::ChunkFns::f_aecb51d2c0d8_step), globals: FN_516_GLOBALS, callees: FN_516_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_4a3207089717, step: None, globals: FN_517_GLOBALS, callees: FN_517_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_672d9a1dbd66, step: None, globals: FN_518_GLOBALS, callees: FN_518_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_d964a982b3d8, step: Some(ctb_wasm_sub_85900_45392_8::ChunkFns::f_d964a982b3d8_step), globals: FN_519_GLOBALS, callees: FN_519_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_6e6d001f243c, step: Some(ctb_wasm_sub_85900_45392_8::ChunkFns::f_6e6d001f243c_step), globals: FN_520_GLOBALS, callees: FN_520_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_784f32d7be64, step: Some(ctb_wasm_sub_85900_45392_8::ChunkFns::f_784f32d7be64_step), globals: FN_521_GLOBALS, callees: FN_521_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_8::ChunkFns::f_88461384462a, step: None, globals: FN_522_GLOBALS, callees: FN_522_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_879227719098, step: None, globals: FN_523_GLOBALS, callees: FN_523_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_93e14aec1a97, step: Some(ctb_wasm_sub_85900_45392_9::ChunkFns::f_93e14aec1a97_step), globals: FN_524_GLOBALS, callees: FN_524_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_10c19bb6b626, step: Some(ctb_wasm_sub_85900_45392_9::ChunkFns::f_10c19bb6b626_step), globals: FN_527_GLOBALS, callees: FN_527_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_5da72f64c5a8, step: None, globals: FN_530_GLOBALS, callees: FN_530_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_c80f54d29da8, step: None, globals: FN_531_GLOBALS, callees: FN_531_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_89bc5e4b70cf, step: None, globals: FN_532_GLOBALS, callees: FN_532_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_9::ChunkFns::f_0cac06957521, step: Some(ctb_wasm_sub_85900_45392_9::ChunkFns::f_0cac06957521_step), globals: FN_533_GLOBALS, callees: FN_533_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_10::ChunkFns::f_98e62e37eafe, step: None, globals: FN_534_GLOBALS, callees: FN_534_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_12::ChunkFns::f_4c82f402f994, step: None, globals: FN_537_GLOBALS, callees: FN_537_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_12::ChunkFns::f_4108d77ffdf3, step: Some(ctb_wasm_sub_85900_45392_12::ChunkFns::f_4108d77ffdf3_step), globals: FN_538_GLOBALS, callees: FN_538_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_12::ChunkFns::f_624ee516afd0, step: Some(ctb_wasm_sub_85900_45392_12::ChunkFns::f_624ee516afd0_step), globals: FN_539_GLOBALS, callees: FN_539_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_12::ChunkFns::f_70b61b662ba6, step: None, globals: FN_540_GLOBALS, callees: FN_540_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_12::ChunkFns::f_c3fbb6657112, step: None, globals: FN_541_GLOBALS, callees: FN_541_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_12::ChunkFns::f_9a1c34fa9f1d, step: None, globals: FN_542_GLOBALS, callees: FN_542_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_12::ChunkFns::f_7a17444a59a4, step: None, globals: FN_543_GLOBALS, callees: FN_543_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_12::ChunkFns::f_5d8ca75b31f5, step: None, globals: FN_544_GLOBALS, callees: FN_544_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_d636ef45aac2, step: Some(ctb_wasm_sub_85900_45392_13::ChunkFns::f_d636ef45aac2_step), globals: FN_550_GLOBALS, callees: FN_550_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_afcc69ee79c9, step: Some(ctb_wasm_sub_85900_45392_13::ChunkFns::f_afcc69ee79c9_step), globals: FN_551_GLOBALS, callees: FN_551_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_49db2b6be9b0, step: None, globals: FN_552_GLOBALS, callees: FN_552_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_47645488cf6d, step: None, globals: FN_561_GLOBALS, callees: FN_561_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_0608106e4e61, step: None, globals: FN_569_GLOBALS, callees: FN_569_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_7bf5f9a150b4, step: None, globals: FN_589_GLOBALS, callees: FN_589_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_58af11d7e0af, step: None, globals: FN_590_GLOBALS, callees: FN_590_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8fd9aa5e91eb, step: None, globals: FN_595_GLOBALS, callees: FN_595_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_51b8db2f2f52, step: None, globals: FN_596_GLOBALS, callees: FN_596_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_3706e44a46e0, step: None, globals: FN_597_GLOBALS, callees: FN_597_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b3696505904c, step: None, globals: FN_601_GLOBALS, callees: FN_601_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e23bb380a6b7, step: None, globals: FN_608_GLOBALS, callees: FN_608_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7a91a463d4c6, step: None, globals: FN_609_GLOBALS, callees: FN_609_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c1d1f3f34f9d, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_c1d1f3f34f9d_step), globals: FN_610_GLOBALS, callees: FN_610_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_96fd90c2bc60, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_96fd90c2bc60_step), globals: FN_617_GLOBALS, callees: FN_617_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e1088f2ddcca, step: None, globals: FN_618_GLOBALS, callees: FN_618_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_6678894ce4fa, step: None, globals: FN_619_GLOBALS, callees: FN_619_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_73eb0b7207e9, step: None, globals: FN_620_GLOBALS, callees: FN_620_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_80b25052220f, step: None, globals: FN_621_GLOBALS, callees: FN_621_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_862adaffa1c9, step: None, globals: FN_622_GLOBALS, callees: FN_622_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b1265c32abce, step: None, globals: FN_623_GLOBALS, callees: FN_623_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_43dd4f85d9e8, step: None, globals: FN_624_GLOBALS, callees: FN_624_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_43dd4f85d9e8, step: None, globals: FN_625_GLOBALS, callees: FN_625_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_653f8e493d5c, step: None, globals: FN_627_GLOBALS, callees: FN_627_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_84700a2e8e7e, step: None, globals: FN_628_GLOBALS, callees: FN_628_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_0e34c06ad983, step: None, globals: FN_630_GLOBALS, callees: FN_630_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_4858055100c5, step: None, globals: FN_631_GLOBALS, callees: FN_631_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_399385d8d0fa, step: None, globals: FN_632_GLOBALS, callees: FN_632_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be_step), globals: FN_633_GLOBALS, callees: FN_633_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68_step), globals: FN_634_GLOBALS, callees: FN_634_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_0dc3c92ff30b, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_0dc3c92ff30b_step), globals: FN_636_GLOBALS, callees: FN_636_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_6e9059c74f72, step: None, globals: FN_637_GLOBALS, callees: FN_637_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cb53c4e13ed7, step: None, globals: FN_638_GLOBALS, callees: FN_638_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be_step), globals: FN_640_GLOBALS, callees: FN_640_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_31c2cbc63095, step: None, globals: FN_641_GLOBALS, callees: FN_641_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68_step), globals: FN_642_GLOBALS, callees: FN_642_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f35996dc8d69, step: None, globals: FN_643_GLOBALS, callees: FN_643_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_d9c9f8270b7d, step: None, globals: FN_644_GLOBALS, callees: FN_644_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7ccdac51fdbd, step: None, globals: FN_645_GLOBALS, callees: FN_645_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_11babef33697, step: None, globals: FN_646_GLOBALS, callees: FN_646_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8922d2ed74d2, step: None, globals: FN_647_GLOBALS, callees: FN_647_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adaf81fef6c, step: None, globals: FN_648_GLOBALS, callees: FN_648_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_b8c3f8cf5aeb, step: None, globals: FN_657_GLOBALS, callees: FN_657_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_afc1854f69c7, step: None, globals: FN_676_GLOBALS, callees: FN_676_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ddf1989c87d3, step: None, globals: FN_678_GLOBALS, callees: FN_678_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_09ed45fe95a6, step: None, globals: FN_682_GLOBALS, callees: FN_682_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_b72fac9e6c53, step: None, globals: FN_705_GLOBALS, callees: FN_705_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_7b7ae0943e02, step: None, globals: FN_706_GLOBALS, callees: FN_706_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_bf21c54646c8, step: None, globals: FN_712_GLOBALS, callees: FN_712_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a0eca323df9a, step: None, globals: FN_713_GLOBALS, callees: FN_713_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_67ddf05de27f, step: None, globals: FN_724_GLOBALS, callees: FN_724_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_573be3cb8ece, step: None, globals: FN_726_GLOBALS, callees: FN_726_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_24eee3bd3033, step: None, globals: FN_728_GLOBALS, callees: FN_728_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_2ba8964dd740, step: None, globals: FN_730_GLOBALS, callees: FN_730_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_5cad587b1494, step: None, globals: FN_737_GLOBALS, callees: FN_737_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_7adad165e250, step: None, globals: FN_739_GLOBALS, callees: FN_739_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_13ecf901dd51, step: None, globals: FN_749_GLOBALS, callees: FN_749_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_e3a9a504bbe9, step: None, globals: FN_750_GLOBALS, callees: FN_750_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_b51f009593b6, step: None, globals: FN_754_GLOBALS, callees: FN_754_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_db945305a864, step: None, globals: FN_756_GLOBALS, callees: FN_756_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_81af5b9e2b8d, step: None, globals: FN_760_GLOBALS, callees: FN_760_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_bba7dbdee118, step: None, globals: FN_763_GLOBALS, callees: FN_763_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_a2c4533fb3ac, step: Some(ctb_wasm_sub_85900_45392_19::ChunkFns::f_a2c4533fb3ac_step), globals: FN_765_GLOBALS, callees: FN_765_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_0bf382073397, step: Some(ctb_wasm_sub_85900_45392_19::ChunkFns::f_0bf382073397_step), globals: FN_766_GLOBALS, callees: FN_766_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_9a594501487b, step: None, globals: FN_767_GLOBALS, callees: FN_767_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_8aaabd192ebd, step: Some(ctb_wasm_sub_85900_45392_19::ChunkFns::f_8aaabd192ebd_step), globals: FN_771_GLOBALS, callees: FN_771_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_434d91376e36, step: Some(ctb_wasm_sub_85900_45392_19::ChunkFns::f_434d91376e36_step), globals: FN_772_GLOBALS, callees: FN_772_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_1242b8b3a93b, step: None, globals: FN_778_GLOBALS, callees: FN_778_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_5280b134381d, step: None, globals: FN_779_GLOBALS, callees: FN_779_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_dead7a6520d9, step: Some(ctb_wasm_sub_85900_45392_19::ChunkFns::f_dead7a6520d9_step), globals: FN_780_GLOBALS, callees: FN_780_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_dca540378a67, step: None, globals: FN_781_GLOBALS, callees: FN_781_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_541ae68ec04a, step: None, globals: FN_785_GLOBALS, callees: FN_785_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_1b149013c929, step: None, globals: FN_790_GLOBALS, callees: FN_790_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_20::ChunkFns::f_560b02dbe6ba, step: None, globals: FN_791_GLOBALS, callees: FN_791_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_83f5108ac2d1, step: None, globals: FN_798_GLOBALS, callees: FN_798_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_09dc6c03a984, step: None, globals: FN_809_GLOBALS, callees: FN_809_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_ea25f893113a, step: None, globals: FN_810_GLOBALS, callees: FN_810_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_7ff0542d0c71, step: None, globals: FN_812_GLOBALS, callees: FN_812_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_42be772b1084, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_42be772b1084_step), globals: FN_814_GLOBALS, callees: FN_814_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_6164643367b4, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_6164643367b4_step), globals: FN_815_GLOBALS, callees: FN_815_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_8312988126a6, step: None, globals: FN_816_GLOBALS, callees: FN_816_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_bba7dbdee118, step: None, globals: FN_823_GLOBALS, callees: FN_823_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_f369aa3474dc, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_f369aa3474dc_step), globals: FN_824_GLOBALS, callees: FN_824_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_69ad589d18fe, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_69ad589d18fe_step), globals: FN_825_GLOBALS, callees: FN_825_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_7f6170c98bf9, step: None, globals: FN_826_GLOBALS, callees: FN_826_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_9b9b118bd5de, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_9b9b118bd5de_step), globals: FN_831_GLOBALS, callees: FN_831_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_ce4585a64f30, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_ce4585a64f30_step), globals: FN_832_GLOBALS, callees: FN_832_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_f3cdfe29059f, step: None, globals: FN_833_GLOBALS, callees: FN_833_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_442a51990270, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_442a51990270_step), globals: FN_834_GLOBALS, callees: FN_834_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_1dd075e70ae8, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_1dd075e70ae8_step), globals: FN_835_GLOBALS, callees: FN_835_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_a6d4000cab51, step: None, globals: FN_837_GLOBALS, callees: FN_837_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_71ad2537af94, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_71ad2537af94_step), globals: FN_838_GLOBALS, callees: FN_838_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_a0d31afe4a5f, step: None, globals: FN_846_GLOBALS, callees: FN_846_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_05d9daf3288d, step: None, globals: FN_847_GLOBALS, callees: FN_847_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_23::ChunkFns::f_ee8f5a988ec7, step: None, globals: FN_852_GLOBALS, callees: FN_852_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_23::ChunkFns::f_79f02eb287e2, step: None, globals: FN_857_GLOBALS, callees: FN_857_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_29c082eb1782, step: None, globals: FN_861_GLOBALS, callees: FN_861_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_5f89603fe310, step: None, globals: FN_866_GLOBALS, callees: FN_866_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_e4971aa9c4c6, step: None, globals: FN_873_GLOBALS, callees: FN_873_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_9df1aaa14273, step: None, globals: FN_874_GLOBALS, callees: FN_874_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_73774d420475, step: None, globals: FN_875_GLOBALS, callees: FN_875_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_c40cb50efd39, step: None, globals: FN_876_GLOBALS, callees: FN_876_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_bc492eebb0b9, step: Some(ctb_wasm_sub_85900_45392_25::ChunkFns::f_bc492eebb0b9_step), globals: FN_878_GLOBALS, callees: FN_878_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_26::ChunkFns::f_ef21ee9eaca1, step: None, globals: FN_885_GLOBALS, callees: FN_885_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_26::ChunkFns::f_267f45207e88, step: None, globals: FN_887_GLOBALS, callees: FN_887_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_015058d03e01, step: None, globals: FN_889_GLOBALS, callees: FN_889_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_d7015d672fc9, step: None, globals: FN_890_GLOBALS, callees: FN_890_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_c2833a45fc3e, step: None, globals: FN_898_GLOBALS, callees: FN_898_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_27::ChunkFns::f_24bcab3061fd, step: None, globals: FN_899_GLOBALS, callees: FN_899_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_31::ChunkFns::f_4d0d283479f8, step: None, globals: FN_912_GLOBALS, callees: FN_912_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_87e325ed1493, step: None, globals: FN_931_GLOBALS, callees: FN_931_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_33eb80908c76, step: None, globals: FN_939_GLOBALS, callees: FN_939_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_8780f1d3e406, step: None, globals: FN_944_GLOBALS, callees: FN_944_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_665a58b20863, step: None, globals: FN_945_GLOBALS, callees: FN_945_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_37::ChunkFns::f_dc764c2031f6, step: None, globals: FN_947_GLOBALS, callees: FN_947_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_37::ChunkFns::f_faab9d4519b1, step: None, globals: FN_948_GLOBALS, callees: FN_948_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_37::ChunkFns::f_330bdc89434c, step: Some(ctb_wasm_sub_85900_45392_37::ChunkFns::f_330bdc89434c_step), globals: FN_949_GLOBALS, callees: FN_949_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_37::ChunkFns::f_388761014b29, step: None, globals: FN_950_GLOBALS, callees: FN_950_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_37::ChunkFns::f_1ae642c610ec, step: None, globals: FN_951_GLOBALS, callees: FN_951_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_37::ChunkFns::f_45bbc5e7674e, step: None, globals: FN_952_GLOBALS, callees: FN_952_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_37::ChunkFns::f_494a14a8a409, step: None, globals: FN_953_GLOBALS, callees: FN_953_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_44::ChunkFns::f_0ecbafda93cb, step: Some(ctb_wasm_sub_85900_45392_44::ChunkFns::f_0ecbafda93cb_step), globals: FN_972_GLOBALS, callees: FN_972_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_44::ChunkFns::f_8672c365cb2f, step: Some(ctb_wasm_sub_85900_45392_44::ChunkFns::f_8672c365cb2f_step), globals: FN_973_GLOBALS, callees: FN_973_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_44::ChunkFns::f_213763ca5f9e, step: Some(ctb_wasm_sub_85900_45392_44::ChunkFns::f_213763ca5f9e_step), globals: FN_974_GLOBALS, callees: FN_974_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_d636ef45aac2, step: Some(ctb_wasm_sub_85900_45392_13::ChunkFns::f_d636ef45aac2_step), globals: FN_976_GLOBALS, callees: FN_976_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_afcc69ee79c9, step: Some(ctb_wasm_sub_85900_45392_13::ChunkFns::f_afcc69ee79c9_step), globals: FN_977_GLOBALS, callees: FN_977_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_45::ChunkFns::f_7ebdd42b701e, step: None, globals: FN_978_GLOBALS, callees: FN_978_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_45::ChunkFns::f_7ebdd42b701e, step: None, globals: FN_979_GLOBALS, callees: FN_979_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_45::ChunkFns::f_e48ba9f27f34, step: Some(ctb_wasm_sub_85900_45392_45::ChunkFns::f_e48ba9f27f34_step), globals: FN_980_GLOBALS, callees: FN_980_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_45::ChunkFns::f_e48ba9f27f34, step: Some(ctb_wasm_sub_85900_45392_45::ChunkFns::f_e48ba9f27f34_step), globals: FN_981_GLOBALS, callees: FN_981_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_45::ChunkFns::f_fae3b412bf9f, step: Some(ctb_wasm_sub_85900_45392_45::ChunkFns::f_fae3b412bf9f_step), globals: FN_982_GLOBALS, callees: FN_982_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_45::ChunkFns::f_184abe304cd3, step: None, globals: FN_983_GLOBALS, callees: FN_983_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_45::ChunkFns::f_7335ef53254d, step: None, globals: FN_984_GLOBALS, callees: FN_984_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_45::ChunkFns::f_6d5ee5b46734, step: None, globals: FN_985_GLOBALS, callees: FN_985_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_45::ChunkFns::f_a2044a59c3d9, step: None, globals: FN_986_GLOBALS, callees: FN_986_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_c94e77c83a35, step: None, globals: FN_1038_GLOBALS, callees: FN_1038_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_fe90cd7c4844, step: None, globals: FN_1040_GLOBALS, callees: FN_1040_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_8c0ab2fa380f, step: None, globals: FN_1041_GLOBALS, callees: FN_1041_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_231e399e0645, step: None, globals: FN_1042_GLOBALS, callees: FN_1042_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_688f739ae864, step: None, globals: FN_1043_GLOBALS, callees: FN_1043_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_60d9a115674d, step: None, globals: FN_1044_GLOBALS, callees: FN_1044_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_62fb72ee891c, step: None, globals: FN_1045_GLOBALS, callees: FN_1045_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_302f226a7563, step: None, globals: FN_1046_GLOBALS, callees: FN_1046_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_f2e68dc2c2db, step: None, globals: FN_1047_GLOBALS, callees: FN_1047_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_57099d7ba4a4, step: None, globals: FN_1048_GLOBALS, callees: FN_1048_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392::ChunkFns::f_62fb72ee891c, step: None, globals: FN_1049_GLOBALS, callees: FN_1049_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_785b26754768, step: None, globals: FN_1050_GLOBALS, callees: FN_1050_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_557be44e2353, step: Some(ctb_wasm_sub_85900_45392_83::ChunkFns::f_557be44e2353_step), globals: FN_1057_GLOBALS, callees: FN_1057_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_33591832b8a0, step: None, globals: FN_1061_GLOBALS, callees: FN_1061_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_50a4eb61674b, step: None, globals: FN_1062_GLOBALS, callees: FN_1062_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_83::ChunkFns::f_95defa293779, step: Some(ctb_wasm_sub_85900_45392_83::ChunkFns::f_95defa293779_step), globals: FN_1063_GLOBALS, callees: FN_1063_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_7dd5ee06f096, step: None, globals: FN_1064_GLOBALS, callees: FN_1064_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_f9af44471b45, step: None, globals: FN_1065_GLOBALS, callees: FN_1065_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_b21012ccb5b8, step: None, globals: FN_1066_GLOBALS, callees: FN_1066_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_9905565708fe, step: Some(ctb_wasm_sub_85900_45392_84::ChunkFns::f_9905565708fe_step), globals: FN_1068_GLOBALS, callees: FN_1068_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_9664697a5073, step: Some(ctb_wasm_sub_85900_45392_84::ChunkFns::f_9664697a5073_step), globals: FN_1069_GLOBALS, callees: FN_1069_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_3a46379bdf13, step: None, globals: FN_1070_GLOBALS, callees: FN_1070_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_dddaaa6926d3, step: None, globals: FN_1072_GLOBALS, callees: FN_1072_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_c62f9918fac3, step: None, globals: FN_1074_GLOBALS, callees: FN_1074_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_ce4a5a225c62, step: None, globals: FN_1077_GLOBALS, callees: FN_1077_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_88e9949e9dfd, step: None, globals: FN_1090_GLOBALS, callees: FN_1090_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_d636ef45aac2, step: Some(ctb_wasm_sub_85900_45392_13::ChunkFns::f_d636ef45aac2_step), globals: FN_1092_GLOBALS, callees: FN_1092_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_afcc69ee79c9, step: Some(ctb_wasm_sub_85900_45392_13::ChunkFns::f_afcc69ee79c9_step), globals: FN_1093_GLOBALS, callees: FN_1093_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_cd3233066018, step: None, globals: FN_1094_GLOBALS, callees: FN_1094_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_aacd752b28c5, step: None, globals: FN_1095_GLOBALS, callees: FN_1095_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_bd8867bbb565, step: None, globals: FN_1096_GLOBALS, callees: FN_1096_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_18e19426c0f4, step: None, globals: FN_1097_GLOBALS, callees: FN_1097_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_b7d59cc25315, step: Some(ctb_wasm_sub_85900_45392_85::ChunkFns::f_b7d59cc25315_step), globals: FN_1098_GLOBALS, callees: FN_1098_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_568948c2ac61, step: None, globals: FN_1100_GLOBALS, callees: FN_1100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_9c7632a926ab, step: None, globals: FN_1103_GLOBALS, callees: FN_1103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_b3bf65c2ced7, step: None, globals: FN_1108_GLOBALS, callees: FN_1108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_c8351e23116b, step: Some(ctb_wasm_sub_85900_45392_85::ChunkFns::f_c8351e23116b_step), globals: FN_1112_GLOBALS, callees: FN_1112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_85::ChunkFns::f_fe250986df9a, step: None, globals: FN_1113_GLOBALS, callees: FN_1113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_86::ChunkFns::f_d4ff9a568980, step: None, globals: FN_1135_GLOBALS, callees: FN_1135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_0cff6458eaeb, step: None, globals: FN_1140_GLOBALS, callees: FN_1140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_1141_GLOBALS, callees: FN_1141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_1142_GLOBALS, callees: FN_1142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_1143_GLOBALS, callees: FN_1143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_5d50c944e54e, step: None, globals: FN_1148_GLOBALS, callees: FN_1148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_1149_GLOBALS, callees: FN_1149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_1150_GLOBALS, callees: FN_1150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_1151_GLOBALS, callees: FN_1151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_1152_GLOBALS, callees: FN_1152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_1153_GLOBALS, callees: FN_1153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_2f251c7c003f, step: None, globals: FN_1154_GLOBALS, callees: FN_1154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_f5274483ed22, step: None, globals: FN_1155_GLOBALS, callees: FN_1155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_1156_GLOBALS, callees: FN_1156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_1157_GLOBALS, callees: FN_1157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_38278a82b9d1, step: Some(ctb_wasm_sub_85900_45392_87::ChunkFns::f_38278a82b9d1_step), globals: FN_1160_GLOBALS, callees: FN_1160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_478945c1ce2e, step: None, globals: FN_1162_GLOBALS, callees: FN_1162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_26::ChunkFns::f_ef21ee9eaca1, step: None, globals: FN_1163_GLOBALS, callees: FN_1163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_715bda946bf5, step: Some(ctb_wasm_sub_85900_45392_87::ChunkFns::f_715bda946bf5_step), globals: FN_1164_GLOBALS, callees: FN_1164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_4eee25c4f231, step: Some(ctb_wasm_sub_85900_45392_87::ChunkFns::f_4eee25c4f231_step), globals: FN_1165_GLOBALS, callees: FN_1165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_0718394f7069, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_0718394f7069_step), globals: FN_1166_GLOBALS, callees: FN_1166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_1222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_75730cc396b6, step: None, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ca43eec73f7b, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8012871997f5, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dada9c9b0c26, step: None, globals: FN_611_GLOBALS, callees: FN_611_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f610a02547cc, step: None, globals: FN_612_GLOBALS, callees: FN_612_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_b0995b75d844, step: None, globals: FN_777_GLOBALS, callees: FN_777_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_477430bc7b82, step: None, globals: FN_803_GLOBALS, callees: FN_803_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_a7a186cacb4a, step: None, globals: FN_804_GLOBALS, callees: FN_804_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45392_25::ChunkFns::f_2820b0dbf584, step: None, globals: FN_879_GLOBALS, callees: FN_879_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_72f54bbff774, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_72f54bbff774_step), globals: FN_830_GLOBALS, callees: FN_830_CALLEES },
];

static BOUND_SIG_P_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_84::ChunkFns::f_9a3809987c79, step: None, globals: FN_1087_GLOBALS, callees: FN_1087_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_7::ChunkFns::f_d0a9a0dd115a, step: None, globals: FN_458_GLOBALS, callees: FN_458_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_6b76c1d777d8, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_6b76c1d777d8_step), globals: FN_829_GLOBALS, callees: FN_829_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_0714c6d49273, step: None, globals: FN_747_GLOBALS, callees: FN_747_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_2_GLOBALS, callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b114806432b8, step: None, globals: FN_21_GLOBALS, callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_a0617c51bac9, step: Some(ctb_wasm_sub_85900_45392_1::ChunkFns::f_a0617c51bac9_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_13::ChunkFns::f_50fd6ba160a4, step: None, globals: FN_553_GLOBALS, callees: FN_553_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_1250_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_3_GLOBALS, callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f49caf54cdeb, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_10e9bfddc6ea, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_10e9bfddc6ea_step), globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_1::ChunkFns::f_b9bbd3387bcd, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_89fe9b71c539, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d8fbbc8ebc77, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_beebc4230884, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_beebc4230884_step), globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_19::ChunkFns::f_b1efcad15be7, step: Some(ctb_wasm_sub_85900_45392_19::ChunkFns::f_b1efcad15be7_step), globals: FN_762_GLOBALS, callees: FN_762_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_cec5d390c212, step: Some(ctb_wasm_sub_85900_45392_21::ChunkFns::f_cec5d390c212_step), globals: FN_808_GLOBALS, callees: FN_808_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_1167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_1198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_1200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_1219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a706929eb508, step: None, globals: FN_613_GLOBALS, callees: FN_613_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ab4ad25cd8b8, step: None, globals: FN_651_GLOBALS, callees: FN_651_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45392_21::ChunkFns::f_cc9daf390a3b, step: None, globals: FN_836_GLOBALS, callees: FN_836_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45392_36::ChunkFns::f_87e6b11c9fde, step: None, globals: FN_922_GLOBALS, callees: FN_922_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45392_87::ChunkFns::f_7898b90c99dd, step: None, globals: FN_1138_GLOBALS, callees: FN_1138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_1263_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_45392::ChunkFns::f_19cc1beca9cb, step: None, globals: FN_1_GLOBALS, callees: FN_1_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i64_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I64_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_RET_I32,
    sig_p_i32_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_RET_I32,
    sig_p_i32_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_RET_I32,
    sig_p_i32_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I32_I64_I64_RET_I64,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i64_ret_i64: BOUND_SIG_P_I32_I32_I64_RET_I64,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i64_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I64_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I64_RET_I32,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_I32_I32_I64_RET_I32,
    sig_p_i32_i64_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i64_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i64_i64_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I32_I64_RET_I32,
    sig_p_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i64_i64_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I64_RET_I32,
    sig_p_i32_i64_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_RET_I32,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I64_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I64_I32_I32_I32_RET_I32,
    sig_p_i64_i32_ret_i32: BOUND_SIG_P_I64_I32_RET_I32,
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
    (8590044089u128, [0x58, 0x53, 0x2f, 0x6e, 0x2d, 0xb2, 0xa0, 0xb7, 0x60, 0xbc, 0x39, 0x92, 0xf5, 0x57, 0x63, 0x7b, 0x6d, 0x88, 0xd8, 0xa1, 0x57, 0xba, 0x19, 0xcb, 0xf2, 0x95, 0x2e, 0xc3, 0x67, 0xa3, 0xbc, 0xf8]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_45392/l8590044089@l8590046232",
    accounting_version: 2u32,
    wasm_sha256: [0xcb, 0xe4, 0x65, 0x27, 0xcb, 0x91, 0xe5, 0x0f, 0x07, 0xc0, 0x42, 0x86, 0xb2, 0x32, 0x88, 0x3e, 0xea, 0xd2, 0x3f, 0x92, 0xff, 0x89, 0xa7, 0x29, 0xbe, 0xa1, 0x09, 0xc5, 0xbd, 0x35, 0xb2, 0x44],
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
    let g21: i64 = 0i64;
    let g22: i64 = 0i64;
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
    let g397: i32 = 0i32;
    let g398: i32 = 0i32;
    let g399: i32 = 0i32;
    let g400: i32 = 0i32;
    let g401: i32 = 0i32;
    let g402: i32 = 0i32;
    let g403: i32 = 0i32;
    let g404: i32 = 0i32;
    let g405: i32 = 0i32;
    let g406: i32 = 0i32;
    let g407: i32 = 0i32;
    let g408: i32 = 0i32;
    let g409: i32 = 0i32;
    let g410: i32 = 0i32;
    let g411: i32 = 0i32;
    let g412: i32 = 0i32;
    let g413: i32 = 0i32;
    let g414: i32 = 0i32;
    let g415: i32 = 0i32;
    let g416: i32 = 0i32;
    let g417: i32 = 0i32;
    let g418: i32 = 0i32;
    let g419: i32 = 0i32;
    let g420: i32 = 0i32;
    let g421: i32 = 0i32;
    let g422: i32 = 0i32;
    let g423: i32 = 0i32;
    let g424: i32 = 0i32;
    let g425: i32 = 0i32;
    let g426: i32 = 0i32;
    let g427: i32 = 0i32;
    let g428: i32 = 0i32;
    let g429: i32 = 0i32;
    let g430: i32 = 0i32;
    let g431: i32 = 0i32;
    let g432: i32 = 0i32;
    let g433: i32 = 0i32;
    let g434: i32 = 0i32;
    let g435: i32 = 0i32;
    let g436: i32 = 0i32;
    let g437: i32 = 0i32;
    let g438: i32 = 0i32;
    let g439: i32 = 0i32;
    let g440: i32 = 0i32;
    let g441: i32 = 0i32;
    let g442: i32 = 0i32;
    let g443: i32 = 0i32;
    let g444: i32 = 0i32;
    let g445: i32 = 0i32;
    let g446: i32 = 0i32;
    let g447: i32 = 0i32;
    let g448: i32 = 0i32;
    let g449: i32 = 0i32;
    let g450: i32 = 0i32;
    let g451: i32 = 0i32;
    let g452: i32 = 0i32;
    let g453: i32 = 0i32;
    let g454: i32 = 0i32;
    let g455: i32 = 0i32;
    let g456: i32 = 0i32;
    let g457: i32 = 0i32;
    let g458: i32 = 0i32;
    let g459: i32 = 0i32;
    let g460: i32 = 0i32;
    let g461: i32 = 0i32;
    let g462: i32 = 0i32;
    let g463: i32 = 0i32;
    let g464: i32 = 0i32;
    let g465: i32 = 0i32;
    let g466: i32 = 0i32;
    let g467: i32 = 0i32;
    let g468: i32 = 0i32;
    let g469: i32 = 0i32;
    let g470: i32 = 0i32;
    let g471: i32 = 0i32;
    let g472: i32 = 0i32;
    let g473: i32 = 0i32;
    let g474: i32 = 0i32;
    let g475: i32 = 0i32;
    let g476: i32 = 0i32;
    let g477: i32 = 0i32;
    let g478: i32 = 0i32;
    let g479: i32 = 0i32;
    let g480: i32 = 0i32;
    let g481: i32 = 0i32;
    let g482: i32 = 0i32;
    let g483: i32 = 0i32;
    let g484: i32 = 0i32;
    let g485: i32 = 0i32;
    let g486: i32 = 0i32;
    let g487: i32 = 0i32;
    let g488: i32 = 0i32;
    let g489: i32 = 0i32;
    let g490: i32 = 0i32;
    let g491: i32 = 0i32;
    let g492: i32 = 0i32;
    let g493: i32 = 0i32;
    let g494: i32 = 0i32;
    let g495: i32 = 0i32;
    let g496: i32 = 0i32;
    let g497: i32 = 0i32;
    let g498: i32 = 0i32;
    let g499: i32 = 0i32;
    let g500: i32 = 0i32;
    let g501: i32 = 0i32;
    let g502: i32 = 0i32;
    let g503: i32 = 0i32;
    let g504: i32 = 0i32;
    let g505: i32 = 0i32;
    let g506: i32 = 0i32;
    let g507: i32 = 0i32;
    let g508: i32 = 0i32;
    let g509: i32 = 0i32;
    let g510: i32 = 0i32;
    let g511: i32 = 0i32;
    let g512: i32 = 0i32;
    let g513: i32 = 0i32;
    let g514: i32 = 0i32;
    let g515: i32 = 0i32;
    let g516: i32 = 0i32;
    let g517: i32 = 0i32;
    let g518: i32 = 0i32;
    let g519: i32 = 0i32;
    let g520: i32 = 0i32;
    let g521: i32 = 0i32;
    let g522: i32 = 0i32;
    let g523: i32 = 0i32;
    let g524: i32 = 0i32;
    let g525: i32 = 0i32;
    let g526: i32 = 0i32;
    let g527: i32 = 0i32;
    let g528: i32 = 0i32;
    let g529: i32 = 0i32;
    let g530: i32 = 0i32;
    let g531: i32 = 0i32;
    let g532: i32 = 0i32;
    let g533: i32 = 0i32;
    let g534: i32 = 0i32;
    let g535: i32 = 0i32;
    let g536: i32 = 0i32;
    let g537: i32 = 0i32;
    let g538: i32 = 0i32;
    let g539: i32 = 0i32;
    let g540: i32 = 0i32;
    let g541: i32 = 0i32;
    let g542: i32 = 0i32;
    let g543: i32 = 0i32;
    let g544: i32 = 0i32;
    let g545: i32 = 0i32;
    let g546: i32 = 0i32;
    let g547: i32 = 0i32;
    let g548: i32 = 0i32;
    let g549: i32 = 0i32;
    let g550: i32 = 0i32;
    let g551: i32 = 0i32;
    let g552: i32 = 0i32;
    let g553: i32 = 0i32;
    let g554: i32 = 0i32;
    let g555: i32 = 0i32;
    let g556: i32 = 0i32;
    let g557: i32 = 0i32;
    let g558: i32 = 0i32;
    let g559: i32 = 0i32;
    let g560: i32 = 0i32;
    let g561: i32 = 0i32;
    let g562: i32 = 0i32;
    let g563: i32 = 0i32;
    let g564: i32 = 0i32;
    let g565: i32 = 0i32;
    let g566: i32 = 0i32;
    let g567: i32 = 0i32;
    let g568: i32 = 0i32;
    let g569: i32 = 0i32;
    let g570: i32 = 0i32;
    let g571: i32 = 0i32;
    let g572: i32 = 0i32;
    let g573: i32 = 0i32;
    let g574: i32 = 0i32;
    let g575: i32 = 0i32;
    let g576: i32 = 0i32;
    let g577: i32 = 0i32;
    let g578: i32 = 0i32;
    let g579: i32 = 0i32;
    let g580: i32 = 0i32;
    let g581: i32 = 0i32;
    let g582: i32 = 0i32;
    let g583: i32 = 0i32;
    let g584: i32 = 0i32;
    let g585: i32 = 0i32;
    let g586: i32 = 0i32;
    let g587: i32 = 0i32;
    let g588: i32 = 0i32;
    let g589: i32 = 0i32;
    let g590: i32 = 0i32;
    let g591: i32 = 0i32;
    let g592: i32 = 0i32;
    let g593: i32 = 0i32;
    let g594: i32 = 0i32;
    let g595: i32 = 0i32;
    let g596: i32 = 0i32;
    let g597: i32 = 0i32;
    let g598: i32 = 0i32;
    let g599: i32 = 0i32;
    let g600: i32 = 0i32;
    let g601: i32 = 0i32;
    let g602: i32 = 0i32;
    let g603: i32 = 0i32;
    let g604: i32 = 0i32;
    let g605: i32 = 0i32;
    let g606: i32 = 0i32;
    let g607: i32 = 0i32;
    let g608: i32 = 0i32;
    let g609: i32 = 0i32;
    let g610: i32 = 0i32;
    let g611: i32 = 0i32;
    let g612: i32 = 0i32;
    let g613: i32 = 0i32;
    let g614: i32 = 0i32;
    let g615: i32 = 0i32;
    let g616: i32 = 0i32;
    let g617: i32 = 0i32;
    let g618: i32 = 0i32;
    let g619: i32 = 0i32;
    let g620: i32 = 0i32;
    let g621: i32 = 0i32;
    let g622: i32 = 0i32;
    let g623: i32 = 0i32;
    let g624: i32 = 0i32;
    let g625: i32 = 0i32;
    let g626: i32 = 0i32;
    let g627: i32 = 0i32;
    let g628: i32 = 0i32;
    let g629: i32 = 0i32;
    let g630: i32 = 0i32;
    let g631: i32 = 0i32;
    let g632: i32 = 0i32;
    let g633: i32 = 0i32;
    let g634: i32 = 0i32;
    let g635: i32 = 0i32;
    let g636: i32 = 0i32;
    let g637: i32 = 0i32;
    let g638: i32 = 0i32;
    let g639: i32 = 0i32;
    let g640: i32 = 0i32;
    let g641: i32 = 0i32;
    let g642: i32 = 0i32;
    let g643: i32 = 0i32;
    let g644: i32 = 0i32;
    let g645: i32 = 0i32;
    let g646: i32 = 0i32;
    let g647: i32 = 0i32;
    let g648: i32 = 0i32;
    let g649: i32 = 0i32;
    let g650: i32 = 0i32;
    let g651: i32 = 0i32;
    let g652: i32 = 0i32;
    let g653: i32 = 0i32;
    let g654: i32 = 0i32;
    let g655: i32 = 0i32;
    let g656: i32 = 0i32;
    let g657: i32 = 0i32;
    let g658: i32 = 0i32;
    let g659: i32 = 0i32;
    let g660: i32 = 0i32;
    let g661: i32 = 0i32;
    let g662: i32 = 0i32;
    let g663: i32 = 0i32;
    let g664: i32 = 0i32;
    let g665: i32 = 0i32;
    let g666: i32 = 0i32;
    let g667: i32 = 0i32;
    let g668: i32 = 0i32;
    let g669: i32 = 0i32;
    let g670: i32 = 0i32;
    let g671: i32 = 0i32;
    let g672: i32 = 0i32;
    let g673: i32 = 0i32;
    let g674: i32 = 0i32;
    let g675: i32 = 0i32;
    let g676: i32 = 0i32;
    let g677: i32 = 0i32;
    let g678: i32 = 0i32;
    let g679: i32 = 0i32;
    let g680: i32 = 0i32;
    let g681: i32 = 0i32;
    let g682: i32 = 0i32;
    let g683: i32 = 0i32;
    let g684: i32 = 0i32;
    let g685: i32 = 0i32;
    let g686: i32 = 0i32;
    let g687: i32 = 0i32;
    let g688: i32 = 0i32;
    let g689: i32 = 0i32;
    let g690: i32 = 0i32;
    let g691: i32 = 0i32;
    let g692: i32 = 0i32;
    let g693: i32 = 0i32;
    let g694: i32 = 0i32;
    let g695: i32 = 0i32;
    let g696: i32 = 0i32;
    let g697: i32 = 0i32;
    let g698: i32 = 0i32;
    let g699: i32 = 0i32;
    let g700: i32 = 0i32;
    let g701: i32 = 0i32;
    let g702: i32 = 0i32;
    let g703: i32 = 0i32;
    let g704: i32 = 0i32;
    let g705: i32 = 0i32;
    let g706: i32 = 0i32;
    let g707: i32 = 0i32;
    let g708: i32 = 0i32;
    let g709: i32 = 0i32;
    let g710: i32 = 0i32;
    let g711: i32 = 0i32;
    let g712: i32 = 0i32;
    let g713: i32 = 0i32;
    let g714: i32 = 0i32;
    let g715: i32 = 0i32;
    let g716: i32 = 0i32;
    let g717: i32 = 0i32;
    let g718: i32 = 0i32;
    let g719: i32 = 0i32;
    let g720: i32 = 0i32;
    let g721: i32 = 0i32;
    let g722: i32 = 0i32;
    let g723: i32 = 0i32;
    let g724: i32 = 0i32;
    let g725: i32 = 0i32;
    let g726: i32 = 0i32;
    let g727: i32 = 0i32;
    let g728: i32 = 0i32;
    let g729: i32 = 0i32;
    let g730: i32 = 0i32;
    let g731: i32 = 0i32;
    let g732: i32 = 0i32;
    let g733: i32 = 0i32;
    let g734: i32 = 0i32;
    let g735: i32 = 0i32;
    let g736: i32 = 0i32;
    let g737: i32 = 0i32;
    let g738: i32 = 0i32;
    let g739: i32 = 0i32;
    let g740: i32 = 0i32;
    let g741: i32 = 0i32;
    let g742: i32 = 0i32;
    let g743: i32 = 0i32;
    let g744: i32 = 0i32;
    let g745: i32 = 0i32;
    let g746: i32 = 0i32;
    let g747: i32 = 0i32;
    let g748: i32 = 0i32;
    let g749: i32 = 0i32;
    let g750: i32 = 0i32;
    let g751: i32 = 0i32;
    let g752: i32 = 0i32;
    let g753: i32 = 0i32;
    let g754: i32 = 0i32;
    let g755: i32 = 0i32;
    let g756: i32 = 0i32;
    let g757: i32 = 0i32;
    let g758: i32 = 0i32;
    let g759: i32 = 0i32;
    let g760: i32 = 0i32;
    let g761: i32 = 0i32;
    let g762: i32 = 0i32;
    let g763: i32 = 0i32;
    let g764: i32 = 0i32;
    let g765: i32 = 0i32;
    let g766: i32 = 0i32;
    let g767: i32 = 0i32;
    let g768: i32 = 0i32;
    let g769: i32 = 0i32;
    let g770: i32 = 0i32;
    let g771: i32 = 0i32;
    let g772: i32 = 0i32;
    let g773: i32 = 0i32;
    let g774: i32 = 0i32;
    let g775: i32 = 0i32;
    let g776: i32 = 0i32;
    let g777: i32 = 0i32;
    let g778: i32 = 0i32;
    let g779: i32 = 0i32;
    let g780: i32 = 0i32;
    let g781: i32 = 0i32;
    let g782: i32 = 0i32;
    let g783: i32 = 0i32;
    let g784: i32 = 0i32;
    let g785: i32 = 0i32;
    let g786: i32 = 0i32;
    let g787: i32 = 0i32;
    let g788: i32 = 0i32;
    let g789: i32 = 0i32;
    let g790: i32 = 0i32;
    let g791: i32 = 0i32;
    let g792: i32 = 0i32;
    let g793: i32 = 0i32;
    let g794: i32 = 0i32;
    let g795: i32 = 0i32;
    let g796: i32 = 0i32;
    let g797: i32 = 0i32;
    let g798: i32 = 0i32;
    let g799: i32 = 0i32;
    let g800: i32 = 0i32;
    let g801: i32 = 0i32;
    let g802: i32 = 0i32;
    let g803: i32 = 0i32;
    let g804: i32 = 0i32;
    let g805: i32 = 0i32;
    let g806: i32 = 0i32;
    let g807: i32 = 0i32;
    let g808: i32 = 0i32;
    let g809: i32 = 0i32;
    let g810: i32 = 0i32;
    let g811: i32 = 0i32;
    let g812: i32 = 0i32;
    let g813: i32 = 0i32;
    let g814: i32 = 0i32;
    let g815: i32 = 0i32;
    let g816: i32 = 0i32;
    let g817: i32 = 0i32;
    let g818: i32 = 0i32;
    let g819: i32 = 0i32;
    let g820: i32 = 0i32;
    let g821: i32 = 0i32;
    let g822: i32 = 0i32;
    let g823: i32 = 0i32;
    let g824: i32 = 0i32;
    let g825: i32 = 0i32;
    let g826: i32 = 0i32;
    let g827: i32 = 0i32;
    let g828: i32 = 0i32;
    let g829: i32 = 0i32;
    let g830: i32 = 0i32;
    let g831: i32 = 0i32;
    let g832: i32 = 0i32;
    let g833: i32 = 0i32;
    let g834: i32 = 0i32;
    let g835: i32 = 0i32;
    let g836: i32 = 0i32;
    let g837: i32 = 0i32;
    let g838: i32 = 0i32;
    let g839: i32 = 0i32;
    let g840: i32 = 0i32;
    let g841: i32 = 0i32;
    let g842: i32 = 0i32;
    let g843: i32 = 0i32;
    let g844: i32 = 0i32;
    let g845: i32 = 0i32;
    let g846: i32 = 0i32;
    let g847: i32 = 0i32;
    let g848: i32 = 0i32;
    let g849: i32 = 0i32;
    let g850: i32 = 0i32;
    let g851: i32 = 0i32;
    let g852: i32 = 0i32;
    let g853: i32 = 0i32;
    let g854: i32 = 0i32;
    let g855: i32 = 0i32;
    let g856: i32 = 0i32;
    let g857: i32 = 0i32;
    let g858: i32 = 0i32;
    let g859: i32 = 0i32;
    let g860: i32 = 0i32;
    let g861: i32 = 0i32;
    let g862: i32 = 0i32;
    let g863: i32 = 0i32;
    let g864: i32 = 0i32;
    let g865: i32 = 0i32;
    let g866: i32 = 0i32;
    let g867: i32 = 0i32;
    let g868: i32 = 0i32;
    let g869: i32 = 0i32;
    let g870: i32 = 0i32;
    let g871: i32 = 0i32;
    let g872: i32 = 0i32;
    let g873: i32 = 0i32;
    let g874: i32 = 0i32;
    let g875: i32 = 0i32;
    let g876: i32 = 0i32;
    let g877: i32 = 0i32;
    let g878: i32 = 0i32;
    let g879: i32 = 0i32;
    let g880: i32 = 0i32;
    let g881: i32 = 0i32;
    let g882: i32 = 0i32;
    let g883: i32 = 0i32;
    let g884: i32 = 0i32;
    let g885: i32 = 0i32;
    let g886: i32 = 0i32;
    let g887: i32 = 0i32;
    let g888: i32 = 0i32;
    let g889: i32 = 0i32;
    let g890: i32 = 0i32;
    let g891: i32 = 0i32;
    let g892: i32 = 0i32;
    let g893: i32 = 0i32;
    let g894: i32 = 0i32;
    let g895: i32 = 0i32;
    let g896: i32 = 0i32;
    let g897: i32 = 0i32;
    let g898: i32 = 0i32;
    let g899: i32 = 0i32;
    let g900: i32 = 0i32;
    let g901: i32 = 0i32;
    let g902: i32 = 0i32;
    let g903: i32 = 0i32;
    let g904: i32 = 0i32;
    let g905: i32 = 0i32;
    let g906: i32 = 0i32;
    let g907: i32 = 0i32;
    let g908: i32 = 0i32;
    let g909: i32 = 0i32;
    let g910: i32 = 0i32;
    let g911: i32 = 0i32;
    let g912: i32 = 0i32;
    let g913: i32 = 0i32;
    let g914: i32 = 0i32;
    let g915: i32 = 0i32;
    let g916: i32 = 0i32;
    let g917: i32 = 0i32;
    let g918: i32 = 0i32;
    let g919: i32 = 0i32;
    let g920: i32 = 0i32;
    let g921: i32 = 0i32;
    let g922: i32 = 0i32;
    let g923: i32 = 0i32;
    let g924: i32 = 0i32;
    let g925: i32 = 0i32;
    let g926: i32 = 0i32;
    let g927: i32 = 0i32;
    let g928: i32 = 0i32;
    let g929: i32 = 0i32;
    let g930: i32 = 0i32;
    let g931: i32 = 0i32;
    let g932: i32 = 0i32;
    let g933: i32 = 0i32;
    let g934: i32 = 0i32;
    let g935: i32 = 0i32;
    let g936: i32 = 0i32;
    let g937: i32 = 0i32;
    let g938: i32 = 0i32;
    let g939: i32 = 0i32;
    let g940: i32 = 0i32;
    let g941: i32 = 0i32;
    let g942: i32 = 0i32;
    let g943: i32 = 0i32;
    let g944: i32 = 0i32;
    let g945: i32 = 0i32;
    let g946: i32 = 0i32;
    let g947: i32 = 0i32;
    let g948: i32 = 0i32;
    let g949: i32 = 0i32;
    let g950: i32 = 0i32;
    let g951: i32 = 0i32;
    let g952: i32 = 0i32;
    let g953: i32 = 0i32;
    let g954: i32 = 0i32;
    let g955: i32 = 0i32;
    let g956: i32 = 0i32;
    let g957: i32 = 0i32;
    let g958: i32 = 0i32;
    let g959: i32 = 0i32;
    let g960: i32 = 0i32;
    let g961: i32 = 0i32;
    let g962: i32 = 0i32;
    let g963: i32 = 0i32;
    let g964: i32 = 0i32;
    let g965: i32 = 0i32;
    let g966: i32 = 0i32;
    let g967: i32 = 0i32;
    let g968: i32 = 0i32;
    let g969: i32 = 0i32;
    let g970: i32 = 0i32;
    let g971: i32 = 0i32;
    let g972: i32 = 0i32;
    let g973: i32 = 0i32;
    let g974: i32 = 0i32;
    let g975: i32 = 0i32;
    let g976: i32 = 0i32;
    let g977: i32 = 0i32;
    let g978: i32 = 0i32;
    let g979: i32 = 0i32;
    let g980: i32 = 0i32;
    let g981: i32 = 0i32;
    let g982: i32 = 0i32;
    let g983: i32 = 0i32;
    let g984: i32 = 0i32;
    let g985: i32 = 0i32;
    let g986: i32 = 0i32;
    let g987: i32 = 0i32;
    let g988: i32 = 0i32;
    let g989: i32 = 0i32;
    let g990: i32 = 0i32;
    let g991: i32 = 0i32;
    let g992: i32 = 0i32;
    let g993: i32 = 0i32;
    let g994: i32 = 0i32;
    let g995: i32 = 0i32;
    let g996: i32 = 0i32;
    let g997: i32 = 0i32;
    let g998: i32 = 0i32;
    let g999: i32 = 0i32;
    let g1000: i32 = 0i32;
    let g1001: i32 = 0i32;
    let g1002: i32 = 0i32;
    let g1003: i32 = 0i32;
    let g1004: i32 = 0i32;
    let g1005: i32 = 0i32;
    let g1006: i32 = 0i32;
    let g1007: i32 = 0i32;
    let g1008: i32 = 0i32;
    let g1009: i32 = 0i32;
    let g1010: i32 = 0i32;
    let g1011: i32 = 0i32;
    let g1012: i32 = 0i32;
    let g1013: i32 = 0i32;
    let g1014: i32 = 0i32;
    let g1015: i32 = 0i32;
    let g1016: i32 = 0i32;
    let g1017: i32 = 0i32;
    let g1018: i32 = 0i32;
    let g1019: i32 = 0i32;
    let g1020: i32 = 0i32;
    let g1021: i32 = 0i32;
    let g1022: i32 = 0i32;
    let g1023: i32 = 0i32;
    let g1024: i32 = 0i32;
    let g1025: i32 = 0i32;
    let g1026: i32 = 0i32;
    let g1027: i32 = 0i32;
    let g1028: i32 = 0i32;
    let g1029: i32 = 0i32;
    let g1030: i32 = 0i32;
    let g1031: i32 = 0i32;
    let g1032: i32 = 0i32;
    let g1033: i32 = 0i32;
    let g1034: i32 = 0i32;
    let g1035: i32 = 0i32;
    let g1036: i32 = 0i32;
    let g1037: i32 = 0i32;
    let g1038: i32 = 0i32;
    let g1039: i32 = 0i32;
    let g1040: i32 = 0i32;
    let g1041: i32 = 0i32;
    let g1042: i32 = 0i32;
    let g1043: i32 = 0i32;
    let g1044: i32 = 0i32;
    let g1045: i32 = 0i32;
    let g1046: i32 = 0i32;
    let g1047: i32 = 0i32;
    let g1048: i32 = 0i32;
    let g1049: i32 = 0i32;
    let g1050: i32 = 0i32;
    let g1051: i32 = 0i32;
    let g1052: i32 = 0i32;
    let g1053: i32 = 0i32;
    let g1054: i32 = 0i32;
    let g1055: i32 = 0i32;
    let g1056: i32 = 0i32;
    let g1057: i32 = 0i32;
    let g1058: i32 = 0i32;
    let g1059: i32 = 0i32;
    let g1060: i32 = 0i32;
    let g1061: i32 = 0i32;
    let g1062: i32 = 0i32;
    let g1063: i32 = 0i32;
    let g1064: i32 = 0i32;
    let g1065: i32 = 0i32;
    let g1066: i32 = 0i32;
    let g1067: i32 = 0i32;
    let g1068: i32 = 0i32;
    let g1069: i32 = 0i32;
    let g1070: i32 = 0i32;
    let g1071: i32 = 0i32;
    let g1072: i32 = 0i32;
    let g1073: i32 = 0i32;
    let g1074: i32 = 0i32;
    let g1075: i32 = 0i32;
    let g1076: i32 = 0i32;
    let g1077: i32 = 0i32;
    let g1078: i32 = 0i32;
    let g1079: i32 = 0i32;
    let g1080: i32 = 0i32;
    let g1081: i32 = 0i32;
    let g1082: i32 = 0i32;
    let g1083: i32 = 0i32;
    let g1084: i32 = 0i32;
    let g1085: i32 = 0i32;
    let g1086: i32 = 0i32;
    let g1087: i32 = 0i32;
    let g1088: i32 = 0i32;
    let g1089: i32 = 0i32;
    let g1090: i32 = 0i32;
    let g1091: i32 = 0i32;
    let g1092: i32 = 0i32;
    let g1093: i32 = 0i32;
    let g1094: i32 = 0i32;
    let g1095: i32 = 0i32;
    let g1096: i32 = 0i32;
    let g1097: i32 = 0i32;
    let g1098: i32 = 0i32;
    let g1099: i32 = 0i32;
    let g1100: i32 = 0i32;
    let g1101: i32 = 0i32;
    let g1102: i32 = 0i32;
    let g1103: i32 = 0i32;
    let g1104: i32 = 0i32;
    let g1105: i32 = 0i32;
    let g1106: i32 = 0i32;
    let g1107: i32 = 0i32;
    let g1108: i32 = 0i32;
    let g1109: i32 = 0i32;
    let g1110: i32 = 0i32;
    let g1111: i32 = 0i32;
    let g1112: i32 = 0i32;
    let g1113: i32 = 0i32;
    let g1114: i32 = 0i32;
    let g1115: i32 = 0i32;
    let g1116: i32 = 0i32;
    let g1117: i32 = 0i32;
    let g1118: i32 = 0i32;
    let g1119: i32 = 0i32;
    let g1120: i32 = 0i32;
    let g1121: i32 = 0i32;
    let g1122: i32 = 0i32;
    let g1123: i32 = 0i32;
    let g1124: i32 = 0i32;
    let g1125: i32 = 0i32;
    let g1126: i32 = 0i32;
    let g1127: i32 = 0i32;
    let g1128: i32 = 0i32;
    let g1129: i32 = 0i32;
    let g1130: i32 = 0i32;
    let g1131: i32 = 0i32;
    let g1132: i32 = 0i32;
    let g1133: i32 = 0i32;
    let g1134: i32 = 0i32;
    let g1135: i32 = 0i32;
    let g1136: i32 = 0i32;
    let g1137: i32 = 0i32;
    let g1138: i64 = 0i64;
    let g1139: i32 = 0i32;
    let g1140: i32 = 0i32;
    let g1141: i32 = 0i32;
    let g1142: i32 = 0i32;
    let g1143: i32 = 0i32;
    let g1144: i32 = 0i32;
    let g1145: i32 = 0i32;
    let g1146: i32 = 0i32;
    let g1147: i32 = 0i32;
    let g1148: i32 = 0i32;
    let g1149: i32 = 0i32;
    let g1150: i32 = 0i32;
    let g1151: i32 = 0i32;
    let g1152: i32 = 0i32;
    let g1153: i32 = 0i32;
    let g1154: i32 = 0i32;
    let g1155: i32 = 0i32;
    let g1156: i32 = 0i32;
    let g1157: i32 = 0i32;
    let g1158: i32 = 0i32;
    let g1159: i32 = 0i32;
    let g1160: i32 = 0i32;
    let g1161: i32 = 0i32;
    let g1162: i32 = 0i32;
    let g1163: i32 = 0i32;
    let g1164: i32 = 0i32;
    let g1165: i32 = 0i32;
    let g1166: i32 = 0i32;
    let g1167: i32 = 0i32;
    let g1168: i32 = 0i32;
    let g1169: i32 = 0i32;
    let g1170: i32 = 0i32;
    let g1171: i32 = 0i32;
    let g1172: i32 = 0i32;
    let g1173: i32 = 0i32;
    let g1174: i32 = 256i32;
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
    vm.heap_ptr = g1174;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39, g40, g41, g42, g43, g44, g45, g46, g47, g48, g49, g50, g51, g52, g53, g54, g55, g56, g57, g58, g59, g60, g61, g62, g63, g64, g65, g66, g67, g68, g69, g70, g71, g72, g73, g74, g75, g76, g77, g78, g79, g80, g81, g82, g83, g84, g85, g86, g87, g88, g89, g90, g91, g92, g93, g94, g95, g96, g97, g98, g99, g100, g101, g102, g103, g104, g105, g106, g107, g108, g109, g110, g111, g112, g113, g114, g115, g116, g117, g118, g119, g120, g121, g122, g123, g124, g125, g126, g127, g128, g129, g130, g131, g132, g133, g134, g135, g136, g137, g138, g139, g140, g141, g142, g143, g144, g145, g146, g147, g148, g149, g150, g151, g152, g153, g154, g155, g156, g157, g158, g159, g160, g161, g162, g163, g164, g165, g166, g167, g168, g169, g170, g171, g172, g173, g174, g175, g176, g177, g178, g179, g180, g181, g182, g183, g184, g185, g186, g187, g188, g189, g190, g191, g192, g193, g194, g195, g196, g197, g198, g199, g200, g201, g202, g203, g204, g205, g206, g207, g208, g209, g210, g211, g212, g213, g214, g215, g216, g217, g218, g219, g220, g221, g222, g223, g224, g225, g226, g227, g228, g229, g230, g231, g232, g233, g234, g235, g236, g237, g238, g239, g240, g241, g242, g243, g244, g245, g246, g247, g248, g249, g250, g251, g252, g253, g254, g255, g256, g257, g258, g259, g260, g261, g262, g263, g264, g265, g266, g267, g268, g269, g270, g271, g272, g273, g274, g275, g276, g277, g278, g279, g280, g281, g282, g283, g284, g285, g286, g287, g288, g289, g290, g291, g292, g293, g294, g295, g296, g297, g298, g299, g300, g301, g302, g303, g304, g305, g306, g307, g308, g309, g310, g311, g312, g313, g314, g315, g316, g317, g318, g319, g320, g321, g322, g323, g324, g325, g326, g327, g328, g329, g330, g331, g332, g333, g334, g335, g336, g337, g338, g339, g340, g341, g342, g343, g344, g345, g346, g347, g348, g349, g350, g351, g352, g353, g354, g355, g356, g357, g358, g359, g360, g361, g362, g363, g364, g365, g366, g367, g368, g369, g370, g371, g372, g373, g374, g375, g376, g377, g378, g379, g380, g381, g382, g383, g384, g385, g386, g387, g388, g389, g390, g391, g392, g393, g394, g395, g396, g397, g398, g399, g400, g401, g402, g403, g404, g405, g406, g407, g408, g409, g410, g411, g412, g413, g414, g415, g416, g417, g418, g419, g420, g421, g422, g423, g424, g425, g426, g427, g428, g429, g430, g431, g432, g433, g434, g435, g436, g437, g438, g439, g440, g441, g442, g443, g444, g445, g446, g447, g448, g449, g450, g451, g452, g453, g454, g455, g456, g457, g458, g459, g460, g461, g462, g463, g464, g465, g466, g467, g468, g469, g470, g471, g472, g473, g474, g475, g476, g477, g478, g479, g480, g481, g482, g483, g484, g485, g486, g487, g488, g489, g490, g491, g492, g493, g494, g495, g496, g497, g498, g499, g500, g501, g502, g503, g504, g505, g506, g507, g508, g509, g510, g511, g512, g513, g514, g515, g516, g517, g518, g519, g520, g521, g522, g523, g524, g525, g526, g527, g528, g529, g530, g531, g532, g533, g534, g535, g536, g537, g538, g539, g540, g541, g542, g543, g544, g545, g546, g547, g548, g549, g550, g551, g552, g553, g554, g555, g556, g557, g558, g559, g560, g561, g562, g563, g564, g565, g566, g567, g568, g569, g570, g571, g572, g573, g574, g575, g576, g577, g578, g579, g580, g581, g582, g583, g584, g585, g586, g587, g588, g589, g590, g591, g592, g593, g594, g595, g596, g597, g598, g599, g600, g601, g602, g603, g604, g605, g606, g607, g608, g609, g610, g611, g612, g613, g614, g615, g616, g617, g618, g619, g620, g621, g622, g623, g624, g625, g626, g627, g628, g629, g630, g631, g632, g633, g634, g635, g636, g637, g638, g639, g640, g641, g642, g643, g644, g645, g646, g647, g648, g649, g650, g651, g652, g653, g654, g655, g656, g657, g658, g659, g660, g661, g662, g663, g664, g665, g666, g667, g668, g669, g670, g671, g672, g673, g674, g675, g676, g677, g678, g679, g680, g681, g682, g683, g684, g685, g686, g687, g688, g689, g690, g691, g692, g693, g694, g695, g696, g697, g698, g699, g700, g701, g702, g703, g704, g705, g706, g707, g708, g709, g710, g711, g712, g713, g714, g715, g716, g717, g718, g719, g720, g721, g722, g723, g724, g725, g726, g727, g728, g729, g730, g731, g732, g733, g734, g735, g736, g737, g738, g739, g740, g741, g742, g743, g744, g745, g746, g747, g748, g749, g750, g751, g752, g753, g754, g755, g756, g757, g758, g759, g760, g761, g762, g763, g764, g765, g766, g767, g768, g769, g770, g771, g772, g773, g774, g775, g776, g777, g778, g779, g780, g781, g782, g783, g784, g785, g786, g787, g788, g789, g790, g791, g792, g793, g794, g795, g796, g797, g798, g799, g800, g801, g802, g803, g804, g805, g806, g807, g808, g809, g810, g811, g812, g813, g814, g815, g816, g817, g818, g819, g820, g821, g822, g823, g824, g825, g826, g827, g828, g829, g830, g831, g832, g833, g834, g835, g836, g837, g838, g839, g840, g841, g842, g843, g844, g845, g846, g847, g848, g849, g850, g851, g852, g853, g854, g855, g856, g857, g858, g859, g860, g861, g862, g863, g864, g865, g866, g867, g868, g869, g870, g871, g872, g873, g874, g875, g876, g877, g878, g879, g880, g881, g882, g883, g884, g885, g886, g887, g888, g889, g890, g891, g892, g893, g894, g895, g896, g897, g898, g899, g900, g901, g902, g903, g904, g905, g906, g907, g908, g909, g910, g911, g912, g913, g914, g915, g916, g917, g918, g919, g920, g921, g922, g923, g924, g925, g926, g927, g928, g929, g930, g931, g932, g933, g934, g935, g936, g937, g938, g939, g940, g941, g942, g943, g944, g945, g946, g947, g948, g949, g950, g951, g952, g953, g954, g955, g956, g957, g958, g959, g960, g961, g962, g963, g964, g965, g966, g967, g968, g969, g970, g971, g972, g973, g974, g975, g976, g977, g978, g979, g980, g981, g982, g983, g984, g985, g986, g987, g988, g989, g990, g991, g992, g993, g994, g995, g996, g997, g998, g999, g1000, g1001, g1002, g1003, g1004, g1005, g1006, g1007, g1008, g1009, g1010, g1011, g1012, g1013, g1014, g1015, g1016, g1017, g1018, g1019, g1020, g1021, g1022, g1023, g1024, g1025, g1026, g1027, g1028, g1029, g1030, g1031, g1032, g1033, g1034, g1035, g1036, g1037, g1038, g1039, g1040, g1041, g1042, g1043, g1044, g1045, g1046, g1047, g1048, g1049, g1050, g1051, g1052, g1053, g1054, g1055, g1056, g1057, g1058, g1059, g1060, g1061, g1062, g1063, g1064, g1065, g1066, g1067, g1068, g1069, g1070, g1071, g1072, g1073, g1074, g1075, g1076, g1077, g1078, g1079, g1080, g1081, g1082, g1083, g1084, g1085, g1086, g1087, g1088, g1089, g1090, g1091, g1092, g1093, g1094, g1095, g1096, g1097, g1098, g1099, g1100, g1101, g1102, g1103, g1104, g1105, g1106, g1107, g1108, g1109, g1110, g1111, g1112, g1113, g1114, g1115, g1116, g1117, g1118, g1119, g1120, g1121, g1122, g1123, g1124, g1125, g1126, g1127, g1128, g1129, g1130, g1131, g1132, g1133, g1134, g1135, g1136, g1137, g1139, g1140, g1141, g1142, g1143, g1144, g1145, g1146, g1147, g1148, g1149, g1150, g1151, g1152, g1153, g1154, g1155, g1156, g1157, g1158, g1159, g1160, g1161, g1162, g1163, g1164, g1165, g1166, g1167, g1168, g1169, g1170, g1171, g1172, g1173];
    vm.globals_i64 = vec![g21, g22, g1138];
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
            "__c_19" => self.vm.globals_i32.get(21usize).copied(),
            "__c_20" => self.vm.globals_i32.get(22usize).copied(),
            "__c_21" => self.vm.globals_i32.get(23usize).copied(),
            "__c_22" => self.vm.globals_i32.get(24usize).copied(),
            "__c_23" => self.vm.globals_i32.get(25usize).copied(),
            "__c_24" => self.vm.globals_i32.get(26usize).copied(),
            "__c_25" => self.vm.globals_i32.get(27usize).copied(),
            "__c_26" => self.vm.globals_i32.get(28usize).copied(),
            "__c_27" => self.vm.globals_i32.get(29usize).copied(),
            "__c_28" => self.vm.globals_i32.get(30usize).copied(),
            "__c_29" => self.vm.globals_i32.get(31usize).copied(),
            "__c_30" => self.vm.globals_i32.get(32usize).copied(),
            "__c_31" => self.vm.globals_i32.get(33usize).copied(),
            "__c_32" => self.vm.globals_i32.get(34usize).copied(),
            "__c_33" => self.vm.globals_i32.get(35usize).copied(),
            "__c_34" => self.vm.globals_i32.get(36usize).copied(),
            "__c_35" => self.vm.globals_i32.get(37usize).copied(),
            "__c_36" => self.vm.globals_i32.get(38usize).copied(),
            "__c_37" => self.vm.globals_i32.get(39usize).copied(),
            "__c_38" => self.vm.globals_i32.get(40usize).copied(),
            "__c_39" => self.vm.globals_i32.get(41usize).copied(),
            "__c_40" => self.vm.globals_i32.get(42usize).copied(),
            "__c_41" => self.vm.globals_i32.get(43usize).copied(),
            "__c_42" => self.vm.globals_i32.get(44usize).copied(),
            "__c_43" => self.vm.globals_i32.get(45usize).copied(),
            "__c_44" => self.vm.globals_i32.get(46usize).copied(),
            "__c_45" => self.vm.globals_i32.get(47usize).copied(),
            "__c_46" => self.vm.globals_i32.get(48usize).copied(),
            "__c_47" => self.vm.globals_i32.get(49usize).copied(),
            "__c_48" => self.vm.globals_i32.get(50usize).copied(),
            "__c_49" => self.vm.globals_i32.get(51usize).copied(),
            "__c_50" => self.vm.globals_i32.get(52usize).copied(),
            "__c_51" => self.vm.globals_i32.get(53usize).copied(),
            "__c_52" => self.vm.globals_i32.get(54usize).copied(),
            "__c_53" => self.vm.globals_i32.get(55usize).copied(),
            "__c_54" => self.vm.globals_i32.get(56usize).copied(),
            "__c_55" => self.vm.globals_i32.get(57usize).copied(),
            "__c_56" => self.vm.globals_i32.get(58usize).copied(),
            "__c_57" => self.vm.globals_i32.get(59usize).copied(),
            "__c_58" => self.vm.globals_i32.get(60usize).copied(),
            "__c_59" => self.vm.globals_i32.get(61usize).copied(),
            "__c_60" => self.vm.globals_i32.get(62usize).copied(),
            "__c_61" => self.vm.globals_i32.get(63usize).copied(),
            "__c_62" => self.vm.globals_i32.get(64usize).copied(),
            "__c_63" => self.vm.globals_i32.get(65usize).copied(),
            "__c_64" => self.vm.globals_i32.get(66usize).copied(),
            "__c_65" => self.vm.globals_i32.get(67usize).copied(),
            "__c_66" => self.vm.globals_i32.get(68usize).copied(),
            "__c_67" => self.vm.globals_i32.get(69usize).copied(),
            "__c_68" => self.vm.globals_i32.get(70usize).copied(),
            "__c_69" => self.vm.globals_i32.get(71usize).copied(),
            "__c_70" => self.vm.globals_i32.get(72usize).copied(),
            "__c_71" => self.vm.globals_i32.get(73usize).copied(),
            "__c_72" => self.vm.globals_i32.get(74usize).copied(),
            "__c_73" => self.vm.globals_i32.get(75usize).copied(),
            "__c_74" => self.vm.globals_i32.get(76usize).copied(),
            "__c_75" => self.vm.globals_i32.get(77usize).copied(),
            "__c_76" => self.vm.globals_i32.get(78usize).copied(),
            "__c_77" => self.vm.globals_i32.get(79usize).copied(),
            "__c_78" => self.vm.globals_i32.get(80usize).copied(),
            "__c_79" => self.vm.globals_i32.get(81usize).copied(),
            "__c_80" => self.vm.globals_i32.get(82usize).copied(),
            "__c_81" => self.vm.globals_i32.get(83usize).copied(),
            "__c_82" => self.vm.globals_i32.get(84usize).copied(),
            "__c_83" => self.vm.globals_i32.get(85usize).copied(),
            "__c_84" => self.vm.globals_i32.get(86usize).copied(),
            "__c_85" => self.vm.globals_i32.get(87usize).copied(),
            "__c_86" => self.vm.globals_i32.get(88usize).copied(),
            "__c_87" => self.vm.globals_i32.get(89usize).copied(),
            "__c_88" => self.vm.globals_i32.get(90usize).copied(),
            "__c_89" => self.vm.globals_i32.get(91usize).copied(),
            "__c_90" => self.vm.globals_i32.get(92usize).copied(),
            "__c_91" => self.vm.globals_i32.get(93usize).copied(),
            "__c_92" => self.vm.globals_i32.get(94usize).copied(),
            "__c_93" => self.vm.globals_i32.get(95usize).copied(),
            "__c_94" => self.vm.globals_i32.get(96usize).copied(),
            "__c_95" => self.vm.globals_i32.get(97usize).copied(),
            "__c_96" => self.vm.globals_i32.get(98usize).copied(),
            "__c_97" => self.vm.globals_i32.get(99usize).copied(),
            "__c_98" => self.vm.globals_i32.get(100usize).copied(),
            "__c_99" => self.vm.globals_i32.get(101usize).copied(),
            "__c_100" => self.vm.globals_i32.get(102usize).copied(),
            "__c_101" => self.vm.globals_i32.get(103usize).copied(),
            "__c_102" => self.vm.globals_i32.get(104usize).copied(),
            "__c_103" => self.vm.globals_i32.get(105usize).copied(),
            "__c_104" => self.vm.globals_i32.get(106usize).copied(),
            "__c_105" => self.vm.globals_i32.get(107usize).copied(),
            "__c_106" => self.vm.globals_i32.get(108usize).copied(),
            "__c_107" => self.vm.globals_i32.get(109usize).copied(),
            "__c_108" => self.vm.globals_i32.get(110usize).copied(),
            "__c_109" => self.vm.globals_i32.get(111usize).copied(),
            "__c_110" => self.vm.globals_i32.get(112usize).copied(),
            "__c_111" => self.vm.globals_i32.get(113usize).copied(),
            "__c_112" => self.vm.globals_i32.get(114usize).copied(),
            "__c_113" => self.vm.globals_i32.get(115usize).copied(),
            "__c_114" => self.vm.globals_i32.get(116usize).copied(),
            "__c_115" => self.vm.globals_i32.get(117usize).copied(),
            "__c_116" => self.vm.globals_i32.get(118usize).copied(),
            "__c_117" => self.vm.globals_i32.get(119usize).copied(),
            "__c_118" => self.vm.globals_i32.get(120usize).copied(),
            "__c_119" => self.vm.globals_i32.get(121usize).copied(),
            "__c_120" => self.vm.globals_i32.get(122usize).copied(),
            "__c_121" => self.vm.globals_i32.get(123usize).copied(),
            "__c_122" => self.vm.globals_i32.get(124usize).copied(),
            "__c_123" => self.vm.globals_i32.get(125usize).copied(),
            "__c_124" => self.vm.globals_i32.get(126usize).copied(),
            "__c_125" => self.vm.globals_i32.get(127usize).copied(),
            "__c_126" => self.vm.globals_i32.get(128usize).copied(),
            "__c_127" => self.vm.globals_i32.get(129usize).copied(),
            "__c_128" => self.vm.globals_i32.get(130usize).copied(),
            "__c_129" => self.vm.globals_i32.get(131usize).copied(),
            "__c_130" => self.vm.globals_i32.get(132usize).copied(),
            "__c_131" => self.vm.globals_i32.get(133usize).copied(),
            "__c_132" => self.vm.globals_i32.get(134usize).copied(),
            "__c_133" => self.vm.globals_i32.get(135usize).copied(),
            "__c_134" => self.vm.globals_i32.get(136usize).copied(),
            "__c_135" => self.vm.globals_i32.get(137usize).copied(),
            "__c_136" => self.vm.globals_i32.get(138usize).copied(),
            "__c_137" => self.vm.globals_i32.get(139usize).copied(),
            "__c_138" => self.vm.globals_i32.get(140usize).copied(),
            "__c_139" => self.vm.globals_i32.get(141usize).copied(),
            "__c_140" => self.vm.globals_i32.get(142usize).copied(),
            "__c_141" => self.vm.globals_i32.get(143usize).copied(),
            "__c_142" => self.vm.globals_i32.get(144usize).copied(),
            "__c_143" => self.vm.globals_i32.get(145usize).copied(),
            "__c_144" => self.vm.globals_i32.get(146usize).copied(),
            "__c_145" => self.vm.globals_i32.get(147usize).copied(),
            "__c_146" => self.vm.globals_i32.get(148usize).copied(),
            "__c_147" => self.vm.globals_i32.get(149usize).copied(),
            "__c_148" => self.vm.globals_i32.get(150usize).copied(),
            "__c_149" => self.vm.globals_i32.get(151usize).copied(),
            "__c_150" => self.vm.globals_i32.get(152usize).copied(),
            "__c_151" => self.vm.globals_i32.get(153usize).copied(),
            "__c_152" => self.vm.globals_i32.get(154usize).copied(),
            "__c_153" => self.vm.globals_i32.get(155usize).copied(),
            "__c_154" => self.vm.globals_i32.get(156usize).copied(),
            "__c_155" => self.vm.globals_i32.get(157usize).copied(),
            "__c_156" => self.vm.globals_i32.get(158usize).copied(),
            "__c_157" => self.vm.globals_i32.get(159usize).copied(),
            "__c_158" => self.vm.globals_i32.get(160usize).copied(),
            "__c_159" => self.vm.globals_i32.get(161usize).copied(),
            "__c_160" => self.vm.globals_i32.get(162usize).copied(),
            "__c_161" => self.vm.globals_i32.get(163usize).copied(),
            "__c_162" => self.vm.globals_i32.get(164usize).copied(),
            "__c_163" => self.vm.globals_i32.get(165usize).copied(),
            "__c_164" => self.vm.globals_i32.get(166usize).copied(),
            "__c_165" => self.vm.globals_i32.get(167usize).copied(),
            "__c_166" => self.vm.globals_i32.get(168usize).copied(),
            "__c_167" => self.vm.globals_i32.get(169usize).copied(),
            "__c_168" => self.vm.globals_i32.get(170usize).copied(),
            "__c_169" => self.vm.globals_i32.get(171usize).copied(),
            "__c_170" => self.vm.globals_i32.get(172usize).copied(),
            "__c_171" => self.vm.globals_i32.get(173usize).copied(),
            "__c_172" => self.vm.globals_i32.get(174usize).copied(),
            "__c_173" => self.vm.globals_i32.get(175usize).copied(),
            "__c_174" => self.vm.globals_i32.get(176usize).copied(),
            "__c_175" => self.vm.globals_i32.get(177usize).copied(),
            "__c_176" => self.vm.globals_i32.get(178usize).copied(),
            "__c_177" => self.vm.globals_i32.get(179usize).copied(),
            "__c_178" => self.vm.globals_i32.get(180usize).copied(),
            "__c_179" => self.vm.globals_i32.get(181usize).copied(),
            "__c_180" => self.vm.globals_i32.get(182usize).copied(),
            "__c_181" => self.vm.globals_i32.get(183usize).copied(),
            "__c_182" => self.vm.globals_i32.get(184usize).copied(),
            "__c_183" => self.vm.globals_i32.get(185usize).copied(),
            "__c_184" => self.vm.globals_i32.get(186usize).copied(),
            "__c_185" => self.vm.globals_i32.get(187usize).copied(),
            "__c_186" => self.vm.globals_i32.get(188usize).copied(),
            "__c_187" => self.vm.globals_i32.get(189usize).copied(),
            "__c_188" => self.vm.globals_i32.get(190usize).copied(),
            "__c_189" => self.vm.globals_i32.get(191usize).copied(),
            "__c_190" => self.vm.globals_i32.get(192usize).copied(),
            "__c_191" => self.vm.globals_i32.get(193usize).copied(),
            "__c_192" => self.vm.globals_i32.get(194usize).copied(),
            "__c_193" => self.vm.globals_i32.get(195usize).copied(),
            "__c_194" => self.vm.globals_i32.get(196usize).copied(),
            "__c_195" => self.vm.globals_i32.get(197usize).copied(),
            "__c_196" => self.vm.globals_i32.get(198usize).copied(),
            "__c_197" => self.vm.globals_i32.get(199usize).copied(),
            "__c_198" => self.vm.globals_i32.get(200usize).copied(),
            "__c_199" => self.vm.globals_i32.get(201usize).copied(),
            "__c_200" => self.vm.globals_i32.get(202usize).copied(),
            "__c_201" => self.vm.globals_i32.get(203usize).copied(),
            "__c_202" => self.vm.globals_i32.get(204usize).copied(),
            "__c_203" => self.vm.globals_i32.get(205usize).copied(),
            "__c_204" => self.vm.globals_i32.get(206usize).copied(),
            "__c_205" => self.vm.globals_i32.get(207usize).copied(),
            "__c_206" => self.vm.globals_i32.get(208usize).copied(),
            "__c_207" => self.vm.globals_i32.get(209usize).copied(),
            "__c_208" => self.vm.globals_i32.get(210usize).copied(),
            "__c_209" => self.vm.globals_i32.get(211usize).copied(),
            "__c_210" => self.vm.globals_i32.get(212usize).copied(),
            "__c_211" => self.vm.globals_i32.get(213usize).copied(),
            "__c_212" => self.vm.globals_i32.get(214usize).copied(),
            "__c_213" => self.vm.globals_i32.get(215usize).copied(),
            "__c_214" => self.vm.globals_i32.get(216usize).copied(),
            "__c_215" => self.vm.globals_i32.get(217usize).copied(),
            "__c_216" => self.vm.globals_i32.get(218usize).copied(),
            "__c_217" => self.vm.globals_i32.get(219usize).copied(),
            "__c_218" => self.vm.globals_i32.get(220usize).copied(),
            "__c_219" => self.vm.globals_i32.get(221usize).copied(),
            "__c_220" => self.vm.globals_i32.get(222usize).copied(),
            "__c_221" => self.vm.globals_i32.get(223usize).copied(),
            "__c_222" => self.vm.globals_i32.get(224usize).copied(),
            "__c_223" => self.vm.globals_i32.get(225usize).copied(),
            "__c_224" => self.vm.globals_i32.get(226usize).copied(),
            "__c_225" => self.vm.globals_i32.get(227usize).copied(),
            "__c_226" => self.vm.globals_i32.get(228usize).copied(),
            "__c_227" => self.vm.globals_i32.get(229usize).copied(),
            "__c_228" => self.vm.globals_i32.get(230usize).copied(),
            "__c_229" => self.vm.globals_i32.get(231usize).copied(),
            "__c_230" => self.vm.globals_i32.get(232usize).copied(),
            "__c_231" => self.vm.globals_i32.get(233usize).copied(),
            "__c_232" => self.vm.globals_i32.get(234usize).copied(),
            "__c_233" => self.vm.globals_i32.get(235usize).copied(),
            "__c_234" => self.vm.globals_i32.get(236usize).copied(),
            "__c_235" => self.vm.globals_i32.get(237usize).copied(),
            "__c_236" => self.vm.globals_i32.get(238usize).copied(),
            "__c_237" => self.vm.globals_i32.get(239usize).copied(),
            "__c_238" => self.vm.globals_i32.get(240usize).copied(),
            "__c_239" => self.vm.globals_i32.get(241usize).copied(),
            "__c_240" => self.vm.globals_i32.get(242usize).copied(),
            "__c_241" => self.vm.globals_i32.get(243usize).copied(),
            "__c_242" => self.vm.globals_i32.get(244usize).copied(),
            "__c_243" => self.vm.globals_i32.get(245usize).copied(),
            "__c_244" => self.vm.globals_i32.get(246usize).copied(),
            "__c_245" => self.vm.globals_i32.get(247usize).copied(),
            "__c_246" => self.vm.globals_i32.get(248usize).copied(),
            "__c_247" => self.vm.globals_i32.get(249usize).copied(),
            "__c_248" => self.vm.globals_i32.get(250usize).copied(),
            "__c_249" => self.vm.globals_i32.get(251usize).copied(),
            "__c_250" => self.vm.globals_i32.get(252usize).copied(),
            "__c_251" => self.vm.globals_i32.get(253usize).copied(),
            "__c_252" => self.vm.globals_i32.get(254usize).copied(),
            "__c_253" => self.vm.globals_i32.get(255usize).copied(),
            "__c_254" => self.vm.globals_i32.get(256usize).copied(),
            "__c_255" => self.vm.globals_i32.get(257usize).copied(),
            "__c_256" => self.vm.globals_i32.get(258usize).copied(),
            "__c_257" => self.vm.globals_i32.get(259usize).copied(),
            "__c_258" => self.vm.globals_i32.get(260usize).copied(),
            "__c_259" => self.vm.globals_i32.get(261usize).copied(),
            "__c_260" => self.vm.globals_i32.get(262usize).copied(),
            "__c_261" => self.vm.globals_i32.get(263usize).copied(),
            "__c_262" => self.vm.globals_i32.get(264usize).copied(),
            "__c_263" => self.vm.globals_i32.get(265usize).copied(),
            "__c_264" => self.vm.globals_i32.get(266usize).copied(),
            "__c_265" => self.vm.globals_i32.get(267usize).copied(),
            "__c_266" => self.vm.globals_i32.get(268usize).copied(),
            "__c_267" => self.vm.globals_i32.get(269usize).copied(),
            "__c_268" => self.vm.globals_i32.get(270usize).copied(),
            "__c_269" => self.vm.globals_i32.get(271usize).copied(),
            "__c_270" => self.vm.globals_i32.get(272usize).copied(),
            "__c_271" => self.vm.globals_i32.get(273usize).copied(),
            "__c_272" => self.vm.globals_i32.get(274usize).copied(),
            "__c_273" => self.vm.globals_i32.get(275usize).copied(),
            "__c_274" => self.vm.globals_i32.get(276usize).copied(),
            "__c_275" => self.vm.globals_i32.get(277usize).copied(),
            "__c_276" => self.vm.globals_i32.get(278usize).copied(),
            "__c_277" => self.vm.globals_i32.get(279usize).copied(),
            "__c_278" => self.vm.globals_i32.get(280usize).copied(),
            "__c_279" => self.vm.globals_i32.get(281usize).copied(),
            "__c_280" => self.vm.globals_i32.get(282usize).copied(),
            "__c_281" => self.vm.globals_i32.get(283usize).copied(),
            "__c_282" => self.vm.globals_i32.get(284usize).copied(),
            "__c_283" => self.vm.globals_i32.get(285usize).copied(),
            "__c_284" => self.vm.globals_i32.get(286usize).copied(),
            "__c_285" => self.vm.globals_i32.get(287usize).copied(),
            "__c_286" => self.vm.globals_i32.get(288usize).copied(),
            "__c_287" => self.vm.globals_i32.get(289usize).copied(),
            "__c_288" => self.vm.globals_i32.get(290usize).copied(),
            "__c_289" => self.vm.globals_i32.get(291usize).copied(),
            "__c_290" => self.vm.globals_i32.get(292usize).copied(),
            "__c_291" => self.vm.globals_i32.get(293usize).copied(),
            "__c_292" => self.vm.globals_i32.get(294usize).copied(),
            "__c_293" => self.vm.globals_i32.get(295usize).copied(),
            "__c_294" => self.vm.globals_i32.get(296usize).copied(),
            "__c_295" => self.vm.globals_i32.get(297usize).copied(),
            "__c_296" => self.vm.globals_i32.get(298usize).copied(),
            "__c_297" => self.vm.globals_i32.get(299usize).copied(),
            "__c_298" => self.vm.globals_i32.get(300usize).copied(),
            "__c_299" => self.vm.globals_i32.get(301usize).copied(),
            "__c_300" => self.vm.globals_i32.get(302usize).copied(),
            "__c_301" => self.vm.globals_i32.get(303usize).copied(),
            "__c_302" => self.vm.globals_i32.get(304usize).copied(),
            "__c_303" => self.vm.globals_i32.get(305usize).copied(),
            "__c_304" => self.vm.globals_i32.get(306usize).copied(),
            "__c_305" => self.vm.globals_i32.get(307usize).copied(),
            "__c_306" => self.vm.globals_i32.get(308usize).copied(),
            "__c_307" => self.vm.globals_i32.get(309usize).copied(),
            "__c_308" => self.vm.globals_i32.get(310usize).copied(),
            "__c_309" => self.vm.globals_i32.get(311usize).copied(),
            "__c_310" => self.vm.globals_i32.get(312usize).copied(),
            "__c_311" => self.vm.globals_i32.get(313usize).copied(),
            "__c_312" => self.vm.globals_i32.get(314usize).copied(),
            "__c_313" => self.vm.globals_i32.get(315usize).copied(),
            "__c_314" => self.vm.globals_i32.get(316usize).copied(),
            "__c_315" => self.vm.globals_i32.get(317usize).copied(),
            "__c_316" => self.vm.globals_i32.get(318usize).copied(),
            "__c_317" => self.vm.globals_i32.get(319usize).copied(),
            "__c_318" => self.vm.globals_i32.get(320usize).copied(),
            "__c_319" => self.vm.globals_i32.get(321usize).copied(),
            "__c_320" => self.vm.globals_i32.get(322usize).copied(),
            "__c_321" => self.vm.globals_i32.get(323usize).copied(),
            "__c_322" => self.vm.globals_i32.get(324usize).copied(),
            "__c_323" => self.vm.globals_i32.get(325usize).copied(),
            "__c_324" => self.vm.globals_i32.get(326usize).copied(),
            "__c_325" => self.vm.globals_i32.get(327usize).copied(),
            "__c_326" => self.vm.globals_i32.get(328usize).copied(),
            "__c_327" => self.vm.globals_i32.get(329usize).copied(),
            "__c_328" => self.vm.globals_i32.get(330usize).copied(),
            "__c_329" => self.vm.globals_i32.get(331usize).copied(),
            "__c_330" => self.vm.globals_i32.get(332usize).copied(),
            "__c_331" => self.vm.globals_i32.get(333usize).copied(),
            "__c_332" => self.vm.globals_i32.get(334usize).copied(),
            "__c_333" => self.vm.globals_i32.get(335usize).copied(),
            "__c_334" => self.vm.globals_i32.get(336usize).copied(),
            "__c_335" => self.vm.globals_i32.get(337usize).copied(),
            "__c_336" => self.vm.globals_i32.get(338usize).copied(),
            "__c_337" => self.vm.globals_i32.get(339usize).copied(),
            "__c_338" => self.vm.globals_i32.get(340usize).copied(),
            "__c_339" => self.vm.globals_i32.get(341usize).copied(),
            "__c_340" => self.vm.globals_i32.get(342usize).copied(),
            "__c_341" => self.vm.globals_i32.get(343usize).copied(),
            "__c_342" => self.vm.globals_i32.get(344usize).copied(),
            "__c_343" => self.vm.globals_i32.get(345usize).copied(),
            "__c_344" => self.vm.globals_i32.get(346usize).copied(),
            "__c_345" => self.vm.globals_i32.get(347usize).copied(),
            "__c_346" => self.vm.globals_i32.get(348usize).copied(),
            "__c_347" => self.vm.globals_i32.get(349usize).copied(),
            "__c_348" => self.vm.globals_i32.get(350usize).copied(),
            "__c_349" => self.vm.globals_i32.get(351usize).copied(),
            "__c_350" => self.vm.globals_i32.get(352usize).copied(),
            "__c_351" => self.vm.globals_i32.get(353usize).copied(),
            "__c_352" => self.vm.globals_i32.get(354usize).copied(),
            "__c_353" => self.vm.globals_i32.get(355usize).copied(),
            "__c_354" => self.vm.globals_i32.get(356usize).copied(),
            "__c_355" => self.vm.globals_i32.get(357usize).copied(),
            "__c_356" => self.vm.globals_i32.get(358usize).copied(),
            "__c_357" => self.vm.globals_i32.get(359usize).copied(),
            "__c_358" => self.vm.globals_i32.get(360usize).copied(),
            "__c_359" => self.vm.globals_i32.get(361usize).copied(),
            "__c_360" => self.vm.globals_i32.get(362usize).copied(),
            "__c_361" => self.vm.globals_i32.get(363usize).copied(),
            "__c_362" => self.vm.globals_i32.get(364usize).copied(),
            "__c_363" => self.vm.globals_i32.get(365usize).copied(),
            "__c_364" => self.vm.globals_i32.get(366usize).copied(),
            "__c_365" => self.vm.globals_i32.get(367usize).copied(),
            "__c_366" => self.vm.globals_i32.get(368usize).copied(),
            "__c_367" => self.vm.globals_i32.get(369usize).copied(),
            "__c_368" => self.vm.globals_i32.get(370usize).copied(),
            "__c_369" => self.vm.globals_i32.get(371usize).copied(),
            "__c_370" => self.vm.globals_i32.get(372usize).copied(),
            "__c_371" => self.vm.globals_i32.get(373usize).copied(),
            "__c_372" => self.vm.globals_i32.get(374usize).copied(),
            "__c_373" => self.vm.globals_i32.get(375usize).copied(),
            "__c_374" => self.vm.globals_i32.get(376usize).copied(),
            "__c_375" => self.vm.globals_i32.get(377usize).copied(),
            "__c_376" => self.vm.globals_i32.get(378usize).copied(),
            "__c_377" => self.vm.globals_i32.get(379usize).copied(),
            "__c_378" => self.vm.globals_i32.get(380usize).copied(),
            "__c_379" => self.vm.globals_i32.get(381usize).copied(),
            "__c_380" => self.vm.globals_i32.get(382usize).copied(),
            "__c_381" => self.vm.globals_i32.get(383usize).copied(),
            "__c_382" => self.vm.globals_i32.get(384usize).copied(),
            "__c_383" => self.vm.globals_i32.get(385usize).copied(),
            "__c_384" => self.vm.globals_i32.get(386usize).copied(),
            "__c_385" => self.vm.globals_i32.get(387usize).copied(),
            "__c_386" => self.vm.globals_i32.get(388usize).copied(),
            "__c_387" => self.vm.globals_i32.get(389usize).copied(),
            "__c_388" => self.vm.globals_i32.get(390usize).copied(),
            "__c_389" => self.vm.globals_i32.get(391usize).copied(),
            "__c_390" => self.vm.globals_i32.get(392usize).copied(),
            "__c_391" => self.vm.globals_i32.get(393usize).copied(),
            "__c_392" => self.vm.globals_i32.get(394usize).copied(),
            "__c_393" => self.vm.globals_i32.get(395usize).copied(),
            "__c_394" => self.vm.globals_i32.get(396usize).copied(),
            "__c_395" => self.vm.globals_i32.get(397usize).copied(),
            "__c_396" => self.vm.globals_i32.get(398usize).copied(),
            "__c_397" => self.vm.globals_i32.get(399usize).copied(),
            "__c_398" => self.vm.globals_i32.get(400usize).copied(),
            "__c_399" => self.vm.globals_i32.get(401usize).copied(),
            "__c_400" => self.vm.globals_i32.get(402usize).copied(),
            "__c_401" => self.vm.globals_i32.get(403usize).copied(),
            "__c_402" => self.vm.globals_i32.get(404usize).copied(),
            "__c_403" => self.vm.globals_i32.get(405usize).copied(),
            "__c_404" => self.vm.globals_i32.get(406usize).copied(),
            "__c_405" => self.vm.globals_i32.get(407usize).copied(),
            "__c_406" => self.vm.globals_i32.get(408usize).copied(),
            "__c_407" => self.vm.globals_i32.get(409usize).copied(),
            "__c_408" => self.vm.globals_i32.get(410usize).copied(),
            "__c_409" => self.vm.globals_i32.get(411usize).copied(),
            "__c_410" => self.vm.globals_i32.get(412usize).copied(),
            "__c_411" => self.vm.globals_i32.get(413usize).copied(),
            "__c_412" => self.vm.globals_i32.get(414usize).copied(),
            "__c_413" => self.vm.globals_i32.get(415usize).copied(),
            "__c_414" => self.vm.globals_i32.get(416usize).copied(),
            "__c_415" => self.vm.globals_i32.get(417usize).copied(),
            "__c_416" => self.vm.globals_i32.get(418usize).copied(),
            "__c_417" => self.vm.globals_i32.get(419usize).copied(),
            "__c_418" => self.vm.globals_i32.get(420usize).copied(),
            "__c_419" => self.vm.globals_i32.get(421usize).copied(),
            "__c_420" => self.vm.globals_i32.get(422usize).copied(),
            "__c_421" => self.vm.globals_i32.get(423usize).copied(),
            "__c_422" => self.vm.globals_i32.get(424usize).copied(),
            "__c_423" => self.vm.globals_i32.get(425usize).copied(),
            "__c_424" => self.vm.globals_i32.get(426usize).copied(),
            "__c_425" => self.vm.globals_i32.get(427usize).copied(),
            "__c_426" => self.vm.globals_i32.get(428usize).copied(),
            "__c_427" => self.vm.globals_i32.get(429usize).copied(),
            "__c_428" => self.vm.globals_i32.get(430usize).copied(),
            "__c_429" => self.vm.globals_i32.get(431usize).copied(),
            "__c_430" => self.vm.globals_i32.get(432usize).copied(),
            "__c_431" => self.vm.globals_i32.get(433usize).copied(),
            "__c_432" => self.vm.globals_i32.get(434usize).copied(),
            "__c_433" => self.vm.globals_i32.get(435usize).copied(),
            "__c_434" => self.vm.globals_i32.get(436usize).copied(),
            "__c_435" => self.vm.globals_i32.get(437usize).copied(),
            "__c_436" => self.vm.globals_i32.get(438usize).copied(),
            "__c_437" => self.vm.globals_i32.get(439usize).copied(),
            "__c_438" => self.vm.globals_i32.get(440usize).copied(),
            "__c_439" => self.vm.globals_i32.get(441usize).copied(),
            "__c_440" => self.vm.globals_i32.get(442usize).copied(),
            "__c_441" => self.vm.globals_i32.get(443usize).copied(),
            "__c_442" => self.vm.globals_i32.get(444usize).copied(),
            "__c_443" => self.vm.globals_i32.get(445usize).copied(),
            "__c_444" => self.vm.globals_i32.get(446usize).copied(),
            "__c_445" => self.vm.globals_i32.get(447usize).copied(),
            "__c_446" => self.vm.globals_i32.get(448usize).copied(),
            "__c_447" => self.vm.globals_i32.get(449usize).copied(),
            "__c_448" => self.vm.globals_i32.get(450usize).copied(),
            "__c_449" => self.vm.globals_i32.get(451usize).copied(),
            "__c_450" => self.vm.globals_i32.get(452usize).copied(),
            "__c_451" => self.vm.globals_i32.get(453usize).copied(),
            "__c_452" => self.vm.globals_i32.get(454usize).copied(),
            "__c_453" => self.vm.globals_i32.get(455usize).copied(),
            "__c_454" => self.vm.globals_i32.get(456usize).copied(),
            "__c_455" => self.vm.globals_i32.get(457usize).copied(),
            "__c_456" => self.vm.globals_i32.get(458usize).copied(),
            "__c_457" => self.vm.globals_i32.get(459usize).copied(),
            "__c_458" => self.vm.globals_i32.get(460usize).copied(),
            "__c_459" => self.vm.globals_i32.get(461usize).copied(),
            "__c_460" => self.vm.globals_i32.get(462usize).copied(),
            "__c_461" => self.vm.globals_i32.get(463usize).copied(),
            "__c_462" => self.vm.globals_i32.get(464usize).copied(),
            "__c_463" => self.vm.globals_i32.get(465usize).copied(),
            "__c_464" => self.vm.globals_i32.get(466usize).copied(),
            "__c_465" => self.vm.globals_i32.get(467usize).copied(),
            "__c_466" => self.vm.globals_i32.get(468usize).copied(),
            "__c_467" => self.vm.globals_i32.get(469usize).copied(),
            "__c_468" => self.vm.globals_i32.get(470usize).copied(),
            "__c_469" => self.vm.globals_i32.get(471usize).copied(),
            "__c_470" => self.vm.globals_i32.get(472usize).copied(),
            "__c_471" => self.vm.globals_i32.get(473usize).copied(),
            "__c_472" => self.vm.globals_i32.get(474usize).copied(),
            "__c_473" => self.vm.globals_i32.get(475usize).copied(),
            "__c_474" => self.vm.globals_i32.get(476usize).copied(),
            "__c_475" => self.vm.globals_i32.get(477usize).copied(),
            "__c_476" => self.vm.globals_i32.get(478usize).copied(),
            "__c_477" => self.vm.globals_i32.get(479usize).copied(),
            "__c_478" => self.vm.globals_i32.get(480usize).copied(),
            "__c_479" => self.vm.globals_i32.get(481usize).copied(),
            "__c_480" => self.vm.globals_i32.get(482usize).copied(),
            "__c_481" => self.vm.globals_i32.get(483usize).copied(),
            "__c_482" => self.vm.globals_i32.get(484usize).copied(),
            "__c_483" => self.vm.globals_i32.get(485usize).copied(),
            "__c_484" => self.vm.globals_i32.get(486usize).copied(),
            "__c_485" => self.vm.globals_i32.get(487usize).copied(),
            "__c_486" => self.vm.globals_i32.get(488usize).copied(),
            "__c_487" => self.vm.globals_i32.get(489usize).copied(),
            "__c_488" => self.vm.globals_i32.get(490usize).copied(),
            "__c_489" => self.vm.globals_i32.get(491usize).copied(),
            "__c_490" => self.vm.globals_i32.get(492usize).copied(),
            "__c_491" => self.vm.globals_i32.get(493usize).copied(),
            "__c_492" => self.vm.globals_i32.get(494usize).copied(),
            "__c_493" => self.vm.globals_i32.get(495usize).copied(),
            "__c_494" => self.vm.globals_i32.get(496usize).copied(),
            "__c_495" => self.vm.globals_i32.get(497usize).copied(),
            "__c_496" => self.vm.globals_i32.get(498usize).copied(),
            "__c_497" => self.vm.globals_i32.get(499usize).copied(),
            "__c_498" => self.vm.globals_i32.get(500usize).copied(),
            "__c_499" => self.vm.globals_i32.get(501usize).copied(),
            "__c_500" => self.vm.globals_i32.get(502usize).copied(),
            "__c_501" => self.vm.globals_i32.get(503usize).copied(),
            "__c_502" => self.vm.globals_i32.get(504usize).copied(),
            "__c_503" => self.vm.globals_i32.get(505usize).copied(),
            "__c_504" => self.vm.globals_i32.get(506usize).copied(),
            "__c_505" => self.vm.globals_i32.get(507usize).copied(),
            "__c_506" => self.vm.globals_i32.get(508usize).copied(),
            "__c_507" => self.vm.globals_i32.get(509usize).copied(),
            "__c_508" => self.vm.globals_i32.get(510usize).copied(),
            "__c_509" => self.vm.globals_i32.get(511usize).copied(),
            "__c_510" => self.vm.globals_i32.get(512usize).copied(),
            "__c_511" => self.vm.globals_i32.get(513usize).copied(),
            "__c_512" => self.vm.globals_i32.get(514usize).copied(),
            "__c_513" => self.vm.globals_i32.get(515usize).copied(),
            "__c_514" => self.vm.globals_i32.get(516usize).copied(),
            "__c_515" => self.vm.globals_i32.get(517usize).copied(),
            "__c_516" => self.vm.globals_i32.get(518usize).copied(),
            "__c_517" => self.vm.globals_i32.get(519usize).copied(),
            "__c_518" => self.vm.globals_i32.get(520usize).copied(),
            "__c_519" => self.vm.globals_i32.get(521usize).copied(),
            "__c_520" => self.vm.globals_i32.get(522usize).copied(),
            "__c_521" => self.vm.globals_i32.get(523usize).copied(),
            "__c_522" => self.vm.globals_i32.get(524usize).copied(),
            "__c_523" => self.vm.globals_i32.get(525usize).copied(),
            "__c_524" => self.vm.globals_i32.get(526usize).copied(),
            "__c_525" => self.vm.globals_i32.get(527usize).copied(),
            "__c_526" => self.vm.globals_i32.get(528usize).copied(),
            "__c_527" => self.vm.globals_i32.get(529usize).copied(),
            "__c_528" => self.vm.globals_i32.get(530usize).copied(),
            "__c_529" => self.vm.globals_i32.get(531usize).copied(),
            "__c_530" => self.vm.globals_i32.get(532usize).copied(),
            "__c_531" => self.vm.globals_i32.get(533usize).copied(),
            "__c_532" => self.vm.globals_i32.get(534usize).copied(),
            "__c_533" => self.vm.globals_i32.get(535usize).copied(),
            "__c_534" => self.vm.globals_i32.get(536usize).copied(),
            "__c_535" => self.vm.globals_i32.get(537usize).copied(),
            "__c_536" => self.vm.globals_i32.get(538usize).copied(),
            "__c_537" => self.vm.globals_i32.get(539usize).copied(),
            "__c_538" => self.vm.globals_i32.get(540usize).copied(),
            "__c_539" => self.vm.globals_i32.get(541usize).copied(),
            "__c_540" => self.vm.globals_i32.get(542usize).copied(),
            "__c_541" => self.vm.globals_i32.get(543usize).copied(),
            "__c_542" => self.vm.globals_i32.get(544usize).copied(),
            "__c_543" => self.vm.globals_i32.get(545usize).copied(),
            "__c_544" => self.vm.globals_i32.get(546usize).copied(),
            "__c_545" => self.vm.globals_i32.get(547usize).copied(),
            "__c_546" => self.vm.globals_i32.get(548usize).copied(),
            "__c_547" => self.vm.globals_i32.get(549usize).copied(),
            "__c_548" => self.vm.globals_i32.get(550usize).copied(),
            "__c_549" => self.vm.globals_i32.get(551usize).copied(),
            "__c_550" => self.vm.globals_i32.get(552usize).copied(),
            "__c_551" => self.vm.globals_i32.get(553usize).copied(),
            "__c_552" => self.vm.globals_i32.get(554usize).copied(),
            "__c_553" => self.vm.globals_i32.get(555usize).copied(),
            "__c_554" => self.vm.globals_i32.get(556usize).copied(),
            "__c_555" => self.vm.globals_i32.get(557usize).copied(),
            "__c_556" => self.vm.globals_i32.get(558usize).copied(),
            "__c_557" => self.vm.globals_i32.get(559usize).copied(),
            "__c_558" => self.vm.globals_i32.get(560usize).copied(),
            "__c_559" => self.vm.globals_i32.get(561usize).copied(),
            "__c_560" => self.vm.globals_i32.get(562usize).copied(),
            "__c_561" => self.vm.globals_i32.get(563usize).copied(),
            "__c_562" => self.vm.globals_i32.get(564usize).copied(),
            "__c_563" => self.vm.globals_i32.get(565usize).copied(),
            "__c_564" => self.vm.globals_i32.get(566usize).copied(),
            "__c_565" => self.vm.globals_i32.get(567usize).copied(),
            "__c_566" => self.vm.globals_i32.get(568usize).copied(),
            "__c_567" => self.vm.globals_i32.get(569usize).copied(),
            "__c_568" => self.vm.globals_i32.get(570usize).copied(),
            "__c_569" => self.vm.globals_i32.get(571usize).copied(),
            "__c_570" => self.vm.globals_i32.get(572usize).copied(),
            "__c_571" => self.vm.globals_i32.get(573usize).copied(),
            "__c_572" => self.vm.globals_i32.get(574usize).copied(),
            "__c_573" => self.vm.globals_i32.get(575usize).copied(),
            "__c_574" => self.vm.globals_i32.get(576usize).copied(),
            "__c_575" => self.vm.globals_i32.get(577usize).copied(),
            "__c_576" => self.vm.globals_i32.get(578usize).copied(),
            "__c_577" => self.vm.globals_i32.get(579usize).copied(),
            "__c_578" => self.vm.globals_i32.get(580usize).copied(),
            "__c_579" => self.vm.globals_i32.get(581usize).copied(),
            "__c_580" => self.vm.globals_i32.get(582usize).copied(),
            "__c_581" => self.vm.globals_i32.get(583usize).copied(),
            "__c_582" => self.vm.globals_i32.get(584usize).copied(),
            "__c_583" => self.vm.globals_i32.get(585usize).copied(),
            "__c_584" => self.vm.globals_i32.get(586usize).copied(),
            "__c_585" => self.vm.globals_i32.get(587usize).copied(),
            "__c_586" => self.vm.globals_i32.get(588usize).copied(),
            "__c_587" => self.vm.globals_i32.get(589usize).copied(),
            "__c_588" => self.vm.globals_i32.get(590usize).copied(),
            "__c_589" => self.vm.globals_i32.get(591usize).copied(),
            "__c_590" => self.vm.globals_i32.get(592usize).copied(),
            "__c_591" => self.vm.globals_i32.get(593usize).copied(),
            "__c_592" => self.vm.globals_i32.get(594usize).copied(),
            "__c_593" => self.vm.globals_i32.get(595usize).copied(),
            "__c_594" => self.vm.globals_i32.get(596usize).copied(),
            "__c_595" => self.vm.globals_i32.get(597usize).copied(),
            "__c_596" => self.vm.globals_i32.get(598usize).copied(),
            "__c_597" => self.vm.globals_i32.get(599usize).copied(),
            "__c_598" => self.vm.globals_i32.get(600usize).copied(),
            "__c_599" => self.vm.globals_i32.get(601usize).copied(),
            "__c_600" => self.vm.globals_i32.get(602usize).copied(),
            "__c_601" => self.vm.globals_i32.get(603usize).copied(),
            "__c_602" => self.vm.globals_i32.get(604usize).copied(),
            "__c_603" => self.vm.globals_i32.get(605usize).copied(),
            "__c_604" => self.vm.globals_i32.get(606usize).copied(),
            "__c_605" => self.vm.globals_i32.get(607usize).copied(),
            "__c_606" => self.vm.globals_i32.get(608usize).copied(),
            "__c_607" => self.vm.globals_i32.get(609usize).copied(),
            "__c_608" => self.vm.globals_i32.get(610usize).copied(),
            "__c_609" => self.vm.globals_i32.get(611usize).copied(),
            "__c_610" => self.vm.globals_i32.get(612usize).copied(),
            "__c_611" => self.vm.globals_i32.get(613usize).copied(),
            "__c_612" => self.vm.globals_i32.get(614usize).copied(),
            "__c_613" => self.vm.globals_i32.get(615usize).copied(),
            "__c_614" => self.vm.globals_i32.get(616usize).copied(),
            "__c_615" => self.vm.globals_i32.get(617usize).copied(),
            "__c_616" => self.vm.globals_i32.get(618usize).copied(),
            "__c_617" => self.vm.globals_i32.get(619usize).copied(),
            "__c_618" => self.vm.globals_i32.get(620usize).copied(),
            "__c_619" => self.vm.globals_i32.get(621usize).copied(),
            "__c_620" => self.vm.globals_i32.get(622usize).copied(),
            "__c_621" => self.vm.globals_i32.get(623usize).copied(),
            "__c_622" => self.vm.globals_i32.get(624usize).copied(),
            "__c_623" => self.vm.globals_i32.get(625usize).copied(),
            "__c_624" => self.vm.globals_i32.get(626usize).copied(),
            "__c_625" => self.vm.globals_i32.get(627usize).copied(),
            "__c_626" => self.vm.globals_i32.get(628usize).copied(),
            "__c_627" => self.vm.globals_i32.get(629usize).copied(),
            "__c_628" => self.vm.globals_i32.get(630usize).copied(),
            "__c_629" => self.vm.globals_i32.get(631usize).copied(),
            "__c_630" => self.vm.globals_i32.get(632usize).copied(),
            "__c_631" => self.vm.globals_i32.get(633usize).copied(),
            "__c_632" => self.vm.globals_i32.get(634usize).copied(),
            "__c_633" => self.vm.globals_i32.get(635usize).copied(),
            "__c_634" => self.vm.globals_i32.get(636usize).copied(),
            "__c_635" => self.vm.globals_i32.get(637usize).copied(),
            "__c_636" => self.vm.globals_i32.get(638usize).copied(),
            "__c_637" => self.vm.globals_i32.get(639usize).copied(),
            "__c_638" => self.vm.globals_i32.get(640usize).copied(),
            "__c_639" => self.vm.globals_i32.get(641usize).copied(),
            "__c_640" => self.vm.globals_i32.get(642usize).copied(),
            "__c_641" => self.vm.globals_i32.get(643usize).copied(),
            "__c_642" => self.vm.globals_i32.get(644usize).copied(),
            "__c_643" => self.vm.globals_i32.get(645usize).copied(),
            "__c_644" => self.vm.globals_i32.get(646usize).copied(),
            "__c_645" => self.vm.globals_i32.get(647usize).copied(),
            "__c_646" => self.vm.globals_i32.get(648usize).copied(),
            "__c_647" => self.vm.globals_i32.get(649usize).copied(),
            "__c_648" => self.vm.globals_i32.get(650usize).copied(),
            "__c_649" => self.vm.globals_i32.get(651usize).copied(),
            "__c_650" => self.vm.globals_i32.get(652usize).copied(),
            "__c_651" => self.vm.globals_i32.get(653usize).copied(),
            "__c_652" => self.vm.globals_i32.get(654usize).copied(),
            "__c_653" => self.vm.globals_i32.get(655usize).copied(),
            "__c_654" => self.vm.globals_i32.get(656usize).copied(),
            "__c_655" => self.vm.globals_i32.get(657usize).copied(),
            "__c_656" => self.vm.globals_i32.get(658usize).copied(),
            "__c_657" => self.vm.globals_i32.get(659usize).copied(),
            "__c_658" => self.vm.globals_i32.get(660usize).copied(),
            "__c_659" => self.vm.globals_i32.get(661usize).copied(),
            "__c_660" => self.vm.globals_i32.get(662usize).copied(),
            "__c_661" => self.vm.globals_i32.get(663usize).copied(),
            "__c_662" => self.vm.globals_i32.get(664usize).copied(),
            "__c_663" => self.vm.globals_i32.get(665usize).copied(),
            "__c_664" => self.vm.globals_i32.get(666usize).copied(),
            "__c_665" => self.vm.globals_i32.get(667usize).copied(),
            "__c_666" => self.vm.globals_i32.get(668usize).copied(),
            "__c_667" => self.vm.globals_i32.get(669usize).copied(),
            "__c_668" => self.vm.globals_i32.get(670usize).copied(),
            "__c_669" => self.vm.globals_i32.get(671usize).copied(),
            "__c_670" => self.vm.globals_i32.get(672usize).copied(),
            "__c_671" => self.vm.globals_i32.get(673usize).copied(),
            "__c_672" => self.vm.globals_i32.get(674usize).copied(),
            "__c_673" => self.vm.globals_i32.get(675usize).copied(),
            "__c_674" => self.vm.globals_i32.get(676usize).copied(),
            "__c_675" => self.vm.globals_i32.get(677usize).copied(),
            "__c_676" => self.vm.globals_i32.get(678usize).copied(),
            "__c_677" => self.vm.globals_i32.get(679usize).copied(),
            "__c_678" => self.vm.globals_i32.get(680usize).copied(),
            "__c_679" => self.vm.globals_i32.get(681usize).copied(),
            "__c_680" => self.vm.globals_i32.get(682usize).copied(),
            "__c_681" => self.vm.globals_i32.get(683usize).copied(),
            "__c_682" => self.vm.globals_i32.get(684usize).copied(),
            "__c_683" => self.vm.globals_i32.get(685usize).copied(),
            "__c_684" => self.vm.globals_i32.get(686usize).copied(),
            "__c_685" => self.vm.globals_i32.get(687usize).copied(),
            "__c_686" => self.vm.globals_i32.get(688usize).copied(),
            "__c_687" => self.vm.globals_i32.get(689usize).copied(),
            "__c_688" => self.vm.globals_i32.get(690usize).copied(),
            "__c_689" => self.vm.globals_i32.get(691usize).copied(),
            "__c_690" => self.vm.globals_i32.get(692usize).copied(),
            "__c_691" => self.vm.globals_i32.get(693usize).copied(),
            "__c_692" => self.vm.globals_i32.get(694usize).copied(),
            "__c_693" => self.vm.globals_i32.get(695usize).copied(),
            "__c_694" => self.vm.globals_i32.get(696usize).copied(),
            "__c_695" => self.vm.globals_i32.get(697usize).copied(),
            "__c_696" => self.vm.globals_i32.get(698usize).copied(),
            "__c_697" => self.vm.globals_i32.get(699usize).copied(),
            "__c_698" => self.vm.globals_i32.get(700usize).copied(),
            "__c_699" => self.vm.globals_i32.get(701usize).copied(),
            "__c_700" => self.vm.globals_i32.get(702usize).copied(),
            "__c_701" => self.vm.globals_i32.get(703usize).copied(),
            "__c_702" => self.vm.globals_i32.get(704usize).copied(),
            "__c_703" => self.vm.globals_i32.get(705usize).copied(),
            "__c_704" => self.vm.globals_i32.get(706usize).copied(),
            "__c_705" => self.vm.globals_i32.get(707usize).copied(),
            "__c_706" => self.vm.globals_i32.get(708usize).copied(),
            "__c_707" => self.vm.globals_i32.get(709usize).copied(),
            "__c_708" => self.vm.globals_i32.get(710usize).copied(),
            "__c_709" => self.vm.globals_i32.get(711usize).copied(),
            "__c_710" => self.vm.globals_i32.get(712usize).copied(),
            "__c_711" => self.vm.globals_i32.get(713usize).copied(),
            "__c_712" => self.vm.globals_i32.get(714usize).copied(),
            "__c_713" => self.vm.globals_i32.get(715usize).copied(),
            "__c_714" => self.vm.globals_i32.get(716usize).copied(),
            "__c_715" => self.vm.globals_i32.get(717usize).copied(),
            "__c_716" => self.vm.globals_i32.get(718usize).copied(),
            "__c_717" => self.vm.globals_i32.get(719usize).copied(),
            "__c_718" => self.vm.globals_i32.get(720usize).copied(),
            "__c_719" => self.vm.globals_i32.get(721usize).copied(),
            "__c_720" => self.vm.globals_i32.get(722usize).copied(),
            "__c_721" => self.vm.globals_i32.get(723usize).copied(),
            "__c_722" => self.vm.globals_i32.get(724usize).copied(),
            "__c_723" => self.vm.globals_i32.get(725usize).copied(),
            "__c_724" => self.vm.globals_i32.get(726usize).copied(),
            "__c_725" => self.vm.globals_i32.get(727usize).copied(),
            "__c_726" => self.vm.globals_i32.get(728usize).copied(),
            "__c_727" => self.vm.globals_i32.get(729usize).copied(),
            "__c_728" => self.vm.globals_i32.get(730usize).copied(),
            "__c_729" => self.vm.globals_i32.get(731usize).copied(),
            "__c_730" => self.vm.globals_i32.get(732usize).copied(),
            "__c_731" => self.vm.globals_i32.get(733usize).copied(),
            "__c_732" => self.vm.globals_i32.get(734usize).copied(),
            "__c_733" => self.vm.globals_i32.get(735usize).copied(),
            "__c_734" => self.vm.globals_i32.get(736usize).copied(),
            "__c_735" => self.vm.globals_i32.get(737usize).copied(),
            "__c_736" => self.vm.globals_i32.get(738usize).copied(),
            "__c_737" => self.vm.globals_i32.get(739usize).copied(),
            "__c_738" => self.vm.globals_i32.get(740usize).copied(),
            "__c_739" => self.vm.globals_i32.get(741usize).copied(),
            "__c_740" => self.vm.globals_i32.get(742usize).copied(),
            "__c_741" => self.vm.globals_i32.get(743usize).copied(),
            "__c_742" => self.vm.globals_i32.get(744usize).copied(),
            "__c_743" => self.vm.globals_i32.get(745usize).copied(),
            "__c_744" => self.vm.globals_i32.get(746usize).copied(),
            "__c_745" => self.vm.globals_i32.get(747usize).copied(),
            "__c_746" => self.vm.globals_i32.get(748usize).copied(),
            "__c_747" => self.vm.globals_i32.get(749usize).copied(),
            "__c_748" => self.vm.globals_i32.get(750usize).copied(),
            "__c_749" => self.vm.globals_i32.get(751usize).copied(),
            "__c_750" => self.vm.globals_i32.get(752usize).copied(),
            "__c_751" => self.vm.globals_i32.get(753usize).copied(),
            "__c_752" => self.vm.globals_i32.get(754usize).copied(),
            "__c_753" => self.vm.globals_i32.get(755usize).copied(),
            "__c_754" => self.vm.globals_i32.get(756usize).copied(),
            "__c_755" => self.vm.globals_i32.get(757usize).copied(),
            "__c_756" => self.vm.globals_i32.get(758usize).copied(),
            "__c_757" => self.vm.globals_i32.get(759usize).copied(),
            "__c_758" => self.vm.globals_i32.get(760usize).copied(),
            "__c_759" => self.vm.globals_i32.get(761usize).copied(),
            "__c_760" => self.vm.globals_i32.get(762usize).copied(),
            "__c_761" => self.vm.globals_i32.get(763usize).copied(),
            "__c_762" => self.vm.globals_i32.get(764usize).copied(),
            "__c_763" => self.vm.globals_i32.get(765usize).copied(),
            "__c_764" => self.vm.globals_i32.get(766usize).copied(),
            "__c_765" => self.vm.globals_i32.get(767usize).copied(),
            "__c_766" => self.vm.globals_i32.get(768usize).copied(),
            "__c_767" => self.vm.globals_i32.get(769usize).copied(),
            "__c_768" => self.vm.globals_i32.get(770usize).copied(),
            "__c_769" => self.vm.globals_i32.get(771usize).copied(),
            "__c_770" => self.vm.globals_i32.get(772usize).copied(),
            "__c_771" => self.vm.globals_i32.get(773usize).copied(),
            "__c_772" => self.vm.globals_i32.get(774usize).copied(),
            "__c_773" => self.vm.globals_i32.get(775usize).copied(),
            "__c_774" => self.vm.globals_i32.get(776usize).copied(),
            "__c_775" => self.vm.globals_i32.get(777usize).copied(),
            "__c_776" => self.vm.globals_i32.get(778usize).copied(),
            "__c_777" => self.vm.globals_i32.get(779usize).copied(),
            "__c_778" => self.vm.globals_i32.get(780usize).copied(),
            "__c_779" => self.vm.globals_i32.get(781usize).copied(),
            "__c_780" => self.vm.globals_i32.get(782usize).copied(),
            "__c_781" => self.vm.globals_i32.get(783usize).copied(),
            "__c_782" => self.vm.globals_i32.get(784usize).copied(),
            "__c_783" => self.vm.globals_i32.get(785usize).copied(),
            "__c_784" => self.vm.globals_i32.get(786usize).copied(),
            "__c_785" => self.vm.globals_i32.get(787usize).copied(),
            "__c_786" => self.vm.globals_i32.get(788usize).copied(),
            "__c_787" => self.vm.globals_i32.get(789usize).copied(),
            "__c_788" => self.vm.globals_i32.get(790usize).copied(),
            "__c_789" => self.vm.globals_i32.get(791usize).copied(),
            "__c_790" => self.vm.globals_i32.get(792usize).copied(),
            "__c_791" => self.vm.globals_i32.get(793usize).copied(),
            "__c_792" => self.vm.globals_i32.get(794usize).copied(),
            "__c_793" => self.vm.globals_i32.get(795usize).copied(),
            "__c_794" => self.vm.globals_i32.get(796usize).copied(),
            "__c_795" => self.vm.globals_i32.get(797usize).copied(),
            "__c_796" => self.vm.globals_i32.get(798usize).copied(),
            "__c_797" => self.vm.globals_i32.get(799usize).copied(),
            "__c_798" => self.vm.globals_i32.get(800usize).copied(),
            "__c_799" => self.vm.globals_i32.get(801usize).copied(),
            "__c_800" => self.vm.globals_i32.get(802usize).copied(),
            "__c_801" => self.vm.globals_i32.get(803usize).copied(),
            "__c_802" => self.vm.globals_i32.get(804usize).copied(),
            "__c_803" => self.vm.globals_i32.get(805usize).copied(),
            "__c_804" => self.vm.globals_i32.get(806usize).copied(),
            "__c_805" => self.vm.globals_i32.get(807usize).copied(),
            "__c_806" => self.vm.globals_i32.get(808usize).copied(),
            "__c_807" => self.vm.globals_i32.get(809usize).copied(),
            "__c_808" => self.vm.globals_i32.get(810usize).copied(),
            "__c_809" => self.vm.globals_i32.get(811usize).copied(),
            "__c_810" => self.vm.globals_i32.get(812usize).copied(),
            "__c_811" => self.vm.globals_i32.get(813usize).copied(),
            "__c_812" => self.vm.globals_i32.get(814usize).copied(),
            "__c_813" => self.vm.globals_i32.get(815usize).copied(),
            "__c_814" => self.vm.globals_i32.get(816usize).copied(),
            "__c_815" => self.vm.globals_i32.get(817usize).copied(),
            "__c_816" => self.vm.globals_i32.get(818usize).copied(),
            "__c_817" => self.vm.globals_i32.get(819usize).copied(),
            "__c_818" => self.vm.globals_i32.get(820usize).copied(),
            "__c_819" => self.vm.globals_i32.get(821usize).copied(),
            "__c_820" => self.vm.globals_i32.get(822usize).copied(),
            "__c_821" => self.vm.globals_i32.get(823usize).copied(),
            "__c_822" => self.vm.globals_i32.get(824usize).copied(),
            "__c_823" => self.vm.globals_i32.get(825usize).copied(),
            "__c_824" => self.vm.globals_i32.get(826usize).copied(),
            "__c_825" => self.vm.globals_i32.get(827usize).copied(),
            "__c_826" => self.vm.globals_i32.get(828usize).copied(),
            "__c_827" => self.vm.globals_i32.get(829usize).copied(),
            "__c_828" => self.vm.globals_i32.get(830usize).copied(),
            "__c_829" => self.vm.globals_i32.get(831usize).copied(),
            "__c_830" => self.vm.globals_i32.get(832usize).copied(),
            "__c_831" => self.vm.globals_i32.get(833usize).copied(),
            "__c_832" => self.vm.globals_i32.get(834usize).copied(),
            "__c_833" => self.vm.globals_i32.get(835usize).copied(),
            "__c_834" => self.vm.globals_i32.get(836usize).copied(),
            "__c_835" => self.vm.globals_i32.get(837usize).copied(),
            "__c_836" => self.vm.globals_i32.get(838usize).copied(),
            "__c_837" => self.vm.globals_i32.get(839usize).copied(),
            "__c_838" => self.vm.globals_i32.get(840usize).copied(),
            "__c_839" => self.vm.globals_i32.get(841usize).copied(),
            "__c_840" => self.vm.globals_i32.get(842usize).copied(),
            "__c_841" => self.vm.globals_i32.get(843usize).copied(),
            "__c_842" => self.vm.globals_i32.get(844usize).copied(),
            "__c_843" => self.vm.globals_i32.get(845usize).copied(),
            "__c_844" => self.vm.globals_i32.get(846usize).copied(),
            "__c_845" => self.vm.globals_i32.get(847usize).copied(),
            "__c_846" => self.vm.globals_i32.get(848usize).copied(),
            "__c_847" => self.vm.globals_i32.get(849usize).copied(),
            "__c_848" => self.vm.globals_i32.get(850usize).copied(),
            "__c_849" => self.vm.globals_i32.get(851usize).copied(),
            "__c_850" => self.vm.globals_i32.get(852usize).copied(),
            "__c_851" => self.vm.globals_i32.get(853usize).copied(),
            "__c_852" => self.vm.globals_i32.get(854usize).copied(),
            "__c_853" => self.vm.globals_i32.get(855usize).copied(),
            "__c_854" => self.vm.globals_i32.get(856usize).copied(),
            "__c_855" => self.vm.globals_i32.get(857usize).copied(),
            "__c_856" => self.vm.globals_i32.get(858usize).copied(),
            "__c_857" => self.vm.globals_i32.get(859usize).copied(),
            "__c_858" => self.vm.globals_i32.get(860usize).copied(),
            "__c_859" => self.vm.globals_i32.get(861usize).copied(),
            "__c_860" => self.vm.globals_i32.get(862usize).copied(),
            "__c_861" => self.vm.globals_i32.get(863usize).copied(),
            "__c_862" => self.vm.globals_i32.get(864usize).copied(),
            "__c_863" => self.vm.globals_i32.get(865usize).copied(),
            "__c_864" => self.vm.globals_i32.get(866usize).copied(),
            "__c_865" => self.vm.globals_i32.get(867usize).copied(),
            "__c_866" => self.vm.globals_i32.get(868usize).copied(),
            "__c_867" => self.vm.globals_i32.get(869usize).copied(),
            "__c_868" => self.vm.globals_i32.get(870usize).copied(),
            "__c_869" => self.vm.globals_i32.get(871usize).copied(),
            "__c_870" => self.vm.globals_i32.get(872usize).copied(),
            "__c_871" => self.vm.globals_i32.get(873usize).copied(),
            "__c_872" => self.vm.globals_i32.get(874usize).copied(),
            "__c_873" => self.vm.globals_i32.get(875usize).copied(),
            "__c_874" => self.vm.globals_i32.get(876usize).copied(),
            "__c_875" => self.vm.globals_i32.get(877usize).copied(),
            "__c_876" => self.vm.globals_i32.get(878usize).copied(),
            "__c_877" => self.vm.globals_i32.get(879usize).copied(),
            "__c_878" => self.vm.globals_i32.get(880usize).copied(),
            "__c_879" => self.vm.globals_i32.get(881usize).copied(),
            "__c_880" => self.vm.globals_i32.get(882usize).copied(),
            "__c_881" => self.vm.globals_i32.get(883usize).copied(),
            "__c_882" => self.vm.globals_i32.get(884usize).copied(),
            "__c_883" => self.vm.globals_i32.get(885usize).copied(),
            "__c_884" => self.vm.globals_i32.get(886usize).copied(),
            "__c_885" => self.vm.globals_i32.get(887usize).copied(),
            "__c_886" => self.vm.globals_i32.get(888usize).copied(),
            "__c_887" => self.vm.globals_i32.get(889usize).copied(),
            "__c_888" => self.vm.globals_i32.get(890usize).copied(),
            "__c_889" => self.vm.globals_i32.get(891usize).copied(),
            "__c_890" => self.vm.globals_i32.get(892usize).copied(),
            "__c_891" => self.vm.globals_i32.get(893usize).copied(),
            "__c_892" => self.vm.globals_i32.get(894usize).copied(),
            "__c_893" => self.vm.globals_i32.get(895usize).copied(),
            "__c_894" => self.vm.globals_i32.get(896usize).copied(),
            "__c_895" => self.vm.globals_i32.get(897usize).copied(),
            "__c_896" => self.vm.globals_i32.get(898usize).copied(),
            "__c_897" => self.vm.globals_i32.get(899usize).copied(),
            "__c_898" => self.vm.globals_i32.get(900usize).copied(),
            "__c_899" => self.vm.globals_i32.get(901usize).copied(),
            "__c_900" => self.vm.globals_i32.get(902usize).copied(),
            "__c_901" => self.vm.globals_i32.get(903usize).copied(),
            "__c_902" => self.vm.globals_i32.get(904usize).copied(),
            "__c_903" => self.vm.globals_i32.get(905usize).copied(),
            "__c_904" => self.vm.globals_i32.get(906usize).copied(),
            "__c_905" => self.vm.globals_i32.get(907usize).copied(),
            "__c_906" => self.vm.globals_i32.get(908usize).copied(),
            "__c_907" => self.vm.globals_i32.get(909usize).copied(),
            "__c_908" => self.vm.globals_i32.get(910usize).copied(),
            "__c_909" => self.vm.globals_i32.get(911usize).copied(),
            "__c_910" => self.vm.globals_i32.get(912usize).copied(),
            "__c_911" => self.vm.globals_i32.get(913usize).copied(),
            "__c_912" => self.vm.globals_i32.get(914usize).copied(),
            "__c_913" => self.vm.globals_i32.get(915usize).copied(),
            "__c_914" => self.vm.globals_i32.get(916usize).copied(),
            "__c_915" => self.vm.globals_i32.get(917usize).copied(),
            "__c_916" => self.vm.globals_i32.get(918usize).copied(),
            "__c_917" => self.vm.globals_i32.get(919usize).copied(),
            "__c_918" => self.vm.globals_i32.get(920usize).copied(),
            "__c_919" => self.vm.globals_i32.get(921usize).copied(),
            "__c_920" => self.vm.globals_i32.get(922usize).copied(),
            "__c_921" => self.vm.globals_i32.get(923usize).copied(),
            "__c_922" => self.vm.globals_i32.get(924usize).copied(),
            "__c_923" => self.vm.globals_i32.get(925usize).copied(),
            "__c_924" => self.vm.globals_i32.get(926usize).copied(),
            "__c_925" => self.vm.globals_i32.get(927usize).copied(),
            "__c_926" => self.vm.globals_i32.get(928usize).copied(),
            "__c_927" => self.vm.globals_i32.get(929usize).copied(),
            "__c_928" => self.vm.globals_i32.get(930usize).copied(),
            "__c_929" => self.vm.globals_i32.get(931usize).copied(),
            "__c_930" => self.vm.globals_i32.get(932usize).copied(),
            "__c_931" => self.vm.globals_i32.get(933usize).copied(),
            "__c_932" => self.vm.globals_i32.get(934usize).copied(),
            "__c_933" => self.vm.globals_i32.get(935usize).copied(),
            "__c_934" => self.vm.globals_i32.get(936usize).copied(),
            "__c_935" => self.vm.globals_i32.get(937usize).copied(),
            "__c_936" => self.vm.globals_i32.get(938usize).copied(),
            "__c_937" => self.vm.globals_i32.get(939usize).copied(),
            "__c_938" => self.vm.globals_i32.get(940usize).copied(),
            "__c_939" => self.vm.globals_i32.get(941usize).copied(),
            "__c_940" => self.vm.globals_i32.get(942usize).copied(),
            "__c_941" => self.vm.globals_i32.get(943usize).copied(),
            "__c_942" => self.vm.globals_i32.get(944usize).copied(),
            "__c_943" => self.vm.globals_i32.get(945usize).copied(),
            "__c_944" => self.vm.globals_i32.get(946usize).copied(),
            "__c_945" => self.vm.globals_i32.get(947usize).copied(),
            "__c_946" => self.vm.globals_i32.get(948usize).copied(),
            "__c_947" => self.vm.globals_i32.get(949usize).copied(),
            "__c_948" => self.vm.globals_i32.get(950usize).copied(),
            "__c_949" => self.vm.globals_i32.get(951usize).copied(),
            "__c_950" => self.vm.globals_i32.get(952usize).copied(),
            "__c_951" => self.vm.globals_i32.get(953usize).copied(),
            "__c_952" => self.vm.globals_i32.get(954usize).copied(),
            "__c_953" => self.vm.globals_i32.get(955usize).copied(),
            "__c_954" => self.vm.globals_i32.get(956usize).copied(),
            "__c_955" => self.vm.globals_i32.get(957usize).copied(),
            "__c_956" => self.vm.globals_i32.get(958usize).copied(),
            "__c_957" => self.vm.globals_i32.get(959usize).copied(),
            "__c_958" => self.vm.globals_i32.get(960usize).copied(),
            "__c_959" => self.vm.globals_i32.get(961usize).copied(),
            "__c_960" => self.vm.globals_i32.get(962usize).copied(),
            "__c_961" => self.vm.globals_i32.get(963usize).copied(),
            "__c_962" => self.vm.globals_i32.get(964usize).copied(),
            "__c_963" => self.vm.globals_i32.get(965usize).copied(),
            "__c_964" => self.vm.globals_i32.get(966usize).copied(),
            "__c_965" => self.vm.globals_i32.get(967usize).copied(),
            "__c_966" => self.vm.globals_i32.get(968usize).copied(),
            "__c_967" => self.vm.globals_i32.get(969usize).copied(),
            "__c_968" => self.vm.globals_i32.get(970usize).copied(),
            "__c_969" => self.vm.globals_i32.get(971usize).copied(),
            "__c_970" => self.vm.globals_i32.get(972usize).copied(),
            "__c_971" => self.vm.globals_i32.get(973usize).copied(),
            "__c_972" => self.vm.globals_i32.get(974usize).copied(),
            "__c_973" => self.vm.globals_i32.get(975usize).copied(),
            "__c_974" => self.vm.globals_i32.get(976usize).copied(),
            "__c_975" => self.vm.globals_i32.get(977usize).copied(),
            "__c_976" => self.vm.globals_i32.get(978usize).copied(),
            "__c_977" => self.vm.globals_i32.get(979usize).copied(),
            "__c_978" => self.vm.globals_i32.get(980usize).copied(),
            "__c_979" => self.vm.globals_i32.get(981usize).copied(),
            "__c_980" => self.vm.globals_i32.get(982usize).copied(),
            "__c_981" => self.vm.globals_i32.get(983usize).copied(),
            "__c_982" => self.vm.globals_i32.get(984usize).copied(),
            "__c_983" => self.vm.globals_i32.get(985usize).copied(),
            "__c_984" => self.vm.globals_i32.get(986usize).copied(),
            "__c_985" => self.vm.globals_i32.get(987usize).copied(),
            "__c_986" => self.vm.globals_i32.get(988usize).copied(),
            "__c_987" => self.vm.globals_i32.get(989usize).copied(),
            "__c_988" => self.vm.globals_i32.get(990usize).copied(),
            "__c_989" => self.vm.globals_i32.get(991usize).copied(),
            "__c_990" => self.vm.globals_i32.get(992usize).copied(),
            "__c_991" => self.vm.globals_i32.get(993usize).copied(),
            "__c_992" => self.vm.globals_i32.get(994usize).copied(),
            "__c_993" => self.vm.globals_i32.get(995usize).copied(),
            "__c_994" => self.vm.globals_i32.get(996usize).copied(),
            "__c_995" => self.vm.globals_i32.get(997usize).copied(),
            "__c_996" => self.vm.globals_i32.get(998usize).copied(),
            "__c_997" => self.vm.globals_i32.get(999usize).copied(),
            "__c_998" => self.vm.globals_i32.get(1000usize).copied(),
            "__c_999" => self.vm.globals_i32.get(1001usize).copied(),
            "__c_1000" => self.vm.globals_i32.get(1002usize).copied(),
            "__c_1001" => self.vm.globals_i32.get(1003usize).copied(),
            "__c_1002" => self.vm.globals_i32.get(1004usize).copied(),
            "__c_1003" => self.vm.globals_i32.get(1005usize).copied(),
            "__c_1004" => self.vm.globals_i32.get(1006usize).copied(),
            "__c_1005" => self.vm.globals_i32.get(1007usize).copied(),
            "__c_1006" => self.vm.globals_i32.get(1008usize).copied(),
            "__c_1007" => self.vm.globals_i32.get(1009usize).copied(),
            "__c_1008" => self.vm.globals_i32.get(1010usize).copied(),
            "__c_1009" => self.vm.globals_i32.get(1011usize).copied(),
            "__c_1010" => self.vm.globals_i32.get(1012usize).copied(),
            "__c_1011" => self.vm.globals_i32.get(1013usize).copied(),
            "__c_1012" => self.vm.globals_i32.get(1014usize).copied(),
            "__c_1013" => self.vm.globals_i32.get(1015usize).copied(),
            "__c_1014" => self.vm.globals_i32.get(1016usize).copied(),
            "__c_1015" => self.vm.globals_i32.get(1017usize).copied(),
            "__c_1016" => self.vm.globals_i32.get(1018usize).copied(),
            "__c_1017" => self.vm.globals_i32.get(1019usize).copied(),
            "__c_1018" => self.vm.globals_i32.get(1020usize).copied(),
            "__c_1019" => self.vm.globals_i32.get(1021usize).copied(),
            "__c_1020" => self.vm.globals_i32.get(1022usize).copied(),
            "__c_1021" => self.vm.globals_i32.get(1023usize).copied(),
            "__c_1022" => self.vm.globals_i32.get(1024usize).copied(),
            "__c_1023" => self.vm.globals_i32.get(1025usize).copied(),
            "__c_1024" => self.vm.globals_i32.get(1026usize).copied(),
            "__c_1025" => self.vm.globals_i32.get(1027usize).copied(),
            "__c_1026" => self.vm.globals_i32.get(1028usize).copied(),
            "__c_1027" => self.vm.globals_i32.get(1029usize).copied(),
            "__c_1028" => self.vm.globals_i32.get(1030usize).copied(),
            "__c_1029" => self.vm.globals_i32.get(1031usize).copied(),
            "__c_1030" => self.vm.globals_i32.get(1032usize).copied(),
            "__c_1031" => self.vm.globals_i32.get(1033usize).copied(),
            "__c_1032" => self.vm.globals_i32.get(1034usize).copied(),
            "__c_1033" => self.vm.globals_i32.get(1035usize).copied(),
            "__c_1034" => self.vm.globals_i32.get(1036usize).copied(),
            "__c_1035" => self.vm.globals_i32.get(1037usize).copied(),
            "__c_1036" => self.vm.globals_i32.get(1038usize).copied(),
            "__c_1037" => self.vm.globals_i32.get(1039usize).copied(),
            "__c_1038" => self.vm.globals_i32.get(1040usize).copied(),
            "__c_1039" => self.vm.globals_i32.get(1041usize).copied(),
            "__c_1040" => self.vm.globals_i32.get(1042usize).copied(),
            "__c_1041" => self.vm.globals_i32.get(1043usize).copied(),
            "__c_1042" => self.vm.globals_i32.get(1044usize).copied(),
            "__c_1043" => self.vm.globals_i32.get(1045usize).copied(),
            "__c_1044" => self.vm.globals_i32.get(1046usize).copied(),
            "__c_1045" => self.vm.globals_i32.get(1047usize).copied(),
            "__c_1046" => self.vm.globals_i32.get(1048usize).copied(),
            "__c_1047" => self.vm.globals_i32.get(1049usize).copied(),
            "__c_1048" => self.vm.globals_i32.get(1050usize).copied(),
            "__c_1049" => self.vm.globals_i32.get(1051usize).copied(),
            "__c_1050" => self.vm.globals_i32.get(1052usize).copied(),
            "__c_1051" => self.vm.globals_i32.get(1053usize).copied(),
            "__c_1052" => self.vm.globals_i32.get(1054usize).copied(),
            "__c_1053" => self.vm.globals_i32.get(1055usize).copied(),
            "__c_1054" => self.vm.globals_i32.get(1056usize).copied(),
            "__c_1055" => self.vm.globals_i32.get(1057usize).copied(),
            "__c_1056" => self.vm.globals_i32.get(1058usize).copied(),
            "__c_1057" => self.vm.globals_i32.get(1059usize).copied(),
            "__c_1058" => self.vm.globals_i32.get(1060usize).copied(),
            "__c_1059" => self.vm.globals_i32.get(1061usize).copied(),
            "__c_1060" => self.vm.globals_i32.get(1062usize).copied(),
            "__c_1061" => self.vm.globals_i32.get(1063usize).copied(),
            "__c_1062" => self.vm.globals_i32.get(1064usize).copied(),
            "__c_1063" => self.vm.globals_i32.get(1065usize).copied(),
            "__c_1064" => self.vm.globals_i32.get(1066usize).copied(),
            "__c_1065" => self.vm.globals_i32.get(1067usize).copied(),
            "__c_1066" => self.vm.globals_i32.get(1068usize).copied(),
            "__c_1067" => self.vm.globals_i32.get(1069usize).copied(),
            "__c_1068" => self.vm.globals_i32.get(1070usize).copied(),
            "__c_1069" => self.vm.globals_i32.get(1071usize).copied(),
            "__c_1070" => self.vm.globals_i32.get(1072usize).copied(),
            "__c_1071" => self.vm.globals_i32.get(1073usize).copied(),
            "__c_1072" => self.vm.globals_i32.get(1074usize).copied(),
            "__c_1073" => self.vm.globals_i32.get(1075usize).copied(),
            "__c_1074" => self.vm.globals_i32.get(1076usize).copied(),
            "__c_1075" => self.vm.globals_i32.get(1077usize).copied(),
            "__c_1076" => self.vm.globals_i32.get(1078usize).copied(),
            "__c_1077" => self.vm.globals_i32.get(1079usize).copied(),
            "__c_1078" => self.vm.globals_i32.get(1080usize).copied(),
            "__c_1079" => self.vm.globals_i32.get(1081usize).copied(),
            "__c_1080" => self.vm.globals_i32.get(1082usize).copied(),
            "__c_1081" => self.vm.globals_i32.get(1083usize).copied(),
            "__c_1082" => self.vm.globals_i32.get(1084usize).copied(),
            "__c_1083" => self.vm.globals_i32.get(1085usize).copied(),
            "__c_1084" => self.vm.globals_i32.get(1086usize).copied(),
            "__c_1085" => self.vm.globals_i32.get(1087usize).copied(),
            "__c_1086" => self.vm.globals_i32.get(1088usize).copied(),
            "__c_1087" => self.vm.globals_i32.get(1089usize).copied(),
            "__c_1088" => self.vm.globals_i32.get(1090usize).copied(),
            "__c_1089" => self.vm.globals_i32.get(1091usize).copied(),
            "__c_1090" => self.vm.globals_i32.get(1092usize).copied(),
            "__c_1091" => self.vm.globals_i32.get(1093usize).copied(),
            "__c_1092" => self.vm.globals_i32.get(1094usize).copied(),
            "__c_1093" => self.vm.globals_i32.get(1095usize).copied(),
            "__c_1094" => self.vm.globals_i32.get(1096usize).copied(),
            "__c_1095" => self.vm.globals_i32.get(1097usize).copied(),
            "__c_1096" => self.vm.globals_i32.get(1098usize).copied(),
            "__c_1097" => self.vm.globals_i32.get(1099usize).copied(),
            "__c_1098" => self.vm.globals_i32.get(1100usize).copied(),
            "__c_1099" => self.vm.globals_i32.get(1101usize).copied(),
            "__c_1100" => self.vm.globals_i32.get(1102usize).copied(),
            "__c_1101" => self.vm.globals_i32.get(1103usize).copied(),
            "__c_1102" => self.vm.globals_i32.get(1104usize).copied(),
            "__c_1103" => self.vm.globals_i32.get(1105usize).copied(),
            "__c_1104" => self.vm.globals_i32.get(1106usize).copied(),
            "__c_1105" => self.vm.globals_i32.get(1107usize).copied(),
            "__c_1106" => self.vm.globals_i32.get(1108usize).copied(),
            "__c_1107" => self.vm.globals_i32.get(1109usize).copied(),
            "__c_1108" => self.vm.globals_i32.get(1110usize).copied(),
            "__c_1109" => self.vm.globals_i32.get(1111usize).copied(),
            "__c_1110" => self.vm.globals_i32.get(1112usize).copied(),
            "__c_1111" => self.vm.globals_i32.get(1113usize).copied(),
            "__c_1112" => self.vm.globals_i32.get(1114usize).copied(),
            "__c_1113" => self.vm.globals_i32.get(1115usize).copied(),
            "__c_1114" => self.vm.globals_i32.get(1116usize).copied(),
            "__c_1115" => self.vm.globals_i32.get(1117usize).copied(),
            "__c_1116" => self.vm.globals_i32.get(1118usize).copied(),
            "__c_1117" => self.vm.globals_i32.get(1119usize).copied(),
            "__c_1118" => self.vm.globals_i32.get(1120usize).copied(),
            "__c_1119" => self.vm.globals_i32.get(1121usize).copied(),
            "__c_1120" => self.vm.globals_i32.get(1122usize).copied(),
            "__c_1121" => self.vm.globals_i32.get(1123usize).copied(),
            "__c_1122" => self.vm.globals_i32.get(1124usize).copied(),
            "__c_1123" => self.vm.globals_i32.get(1125usize).copied(),
            "__c_1124" => self.vm.globals_i32.get(1126usize).copied(),
            "__c_1125" => self.vm.globals_i32.get(1127usize).copied(),
            "__c_1126" => self.vm.globals_i32.get(1128usize).copied(),
            "__c_1127" => self.vm.globals_i32.get(1129usize).copied(),
            "__c_1128" => self.vm.globals_i32.get(1130usize).copied(),
            "__c_1129" => self.vm.globals_i32.get(1131usize).copied(),
            "__c_1130" => self.vm.globals_i32.get(1132usize).copied(),
            "__c_1131" => self.vm.globals_i32.get(1133usize).copied(),
            "__c_1132" => self.vm.globals_i32.get(1134usize).copied(),
            "__c_1133" => self.vm.globals_i32.get(1135usize).copied(),
            "__c_1135" => self.vm.globals_i32.get(1136usize).copied(),
            "__c_1136" => self.vm.globals_i32.get(1137usize).copied(),
            "__c_1137" => self.vm.globals_i32.get(1138usize).copied(),
            "__c_1138" => self.vm.globals_i32.get(1139usize).copied(),
            "__c_1139" => self.vm.globals_i32.get(1140usize).copied(),
            "__c_1140" => self.vm.globals_i32.get(1141usize).copied(),
            "__c_1141" => self.vm.globals_i32.get(1142usize).copied(),
            "__c_1142" => self.vm.globals_i32.get(1143usize).copied(),
            "__c_1143" => self.vm.globals_i32.get(1144usize).copied(),
            "__c_1144" => self.vm.globals_i32.get(1145usize).copied(),
            "__c_1145" => self.vm.globals_i32.get(1146usize).copied(),
            "__c_1146" => self.vm.globals_i32.get(1147usize).copied(),
            "__c_1147" => self.vm.globals_i32.get(1148usize).copied(),
            "__c_1148" => self.vm.globals_i32.get(1149usize).copied(),
            "__c_1149" => self.vm.globals_i32.get(1150usize).copied(),
            "__c_1150" => self.vm.globals_i32.get(1151usize).copied(),
            "__c_1151" => self.vm.globals_i32.get(1152usize).copied(),
            "__c_1152" => self.vm.globals_i32.get(1153usize).copied(),
            "__c_1153" => self.vm.globals_i32.get(1154usize).copied(),
            "__c_1154" => self.vm.globals_i32.get(1155usize).copied(),
            "__c_1155" => self.vm.globals_i32.get(1156usize).copied(),
            "__c_1156" => self.vm.globals_i32.get(1157usize).copied(),
            "__c_1157" => self.vm.globals_i32.get(1158usize).copied(),
            "__c_1158" => self.vm.globals_i32.get(1159usize).copied(),
            "__c_1159" => self.vm.globals_i32.get(1160usize).copied(),
            "__c_1160" => self.vm.globals_i32.get(1161usize).copied(),
            "__c_1161" => self.vm.globals_i32.get(1162usize).copied(),
            "__c_1162" => self.vm.globals_i32.get(1163usize).copied(),
            "__c_1163" => self.vm.globals_i32.get(1164usize).copied(),
            "__c_1164" => self.vm.globals_i32.get(1165usize).copied(),
            "__c_1165" => self.vm.globals_i32.get(1166usize).copied(),
            "__c_1166" => self.vm.globals_i32.get(1167usize).copied(),
            "__c_1167" => self.vm.globals_i32.get(1168usize).copied(),
            "__c_1168" => self.vm.globals_i32.get(1169usize).copied(),
            "__c_1169" => self.vm.globals_i32.get(1170usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            "__c_17" => self.vm.globals_i64.get(0usize).copied(),
            "__c_18" => self.vm.globals_i64.get(1usize).copied(),
            "__c_1134" => self.vm.globals_i64.get(2usize).copied(),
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
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 5usize, host);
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

