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

//! Generated native Rust WebAssembly substitute descriptors `85899_99792_15`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 2usize, 1usize];
const FN_0_CALLEES: &[usize] = &[183usize];
const FN_1_GLOBALS: &[usize] = &[3usize, 2usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 49usize, 50usize, 51usize, 52usize, 53usize, 54usize, 55usize, 56usize, 57usize, 58usize, 59usize, 60usize, 61usize, 62usize, 63usize, 64usize, 65usize, 66usize, 67usize, 68usize, 69usize, 70usize, 71usize, 72usize, 73usize, 74usize, 75usize, 76usize, 77usize, 78usize, 79usize, 80usize, 81usize, 82usize, 83usize, 84usize, 85usize, 86usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 93usize, 94usize, 95usize, 96usize, 97usize, 98usize, 99usize, 100usize, 101usize, 102usize, 103usize, 104usize, 105usize, 106usize, 107usize, 108usize, 109usize, 110usize, 111usize, 112usize, 113usize, 114usize, 115usize, 116usize, 117usize, 118usize, 119usize, 120usize, 121usize, 122usize, 123usize, 124usize, 125usize, 126usize, 127usize, 128usize, 129usize, 130usize, 131usize, 132usize, 133usize, 134usize, 135usize, 136usize, 137usize, 138usize, 139usize, 140usize, 141usize, 142usize, 143usize, 144usize, 145usize, 146usize, 147usize, 148usize, 149usize, 150usize, 151usize, 152usize, 153usize, 154usize, 155usize, 156usize, 157usize, 158usize, 159usize, 160usize, 161usize, 162usize, 163usize, 164usize, 165usize, 166usize, 167usize, 168usize, 169usize, 170usize, 171usize, 172usize, 173usize, 174usize, 175usize, 176usize, 177usize, 178usize, 179usize, 180usize, 181usize, 182usize, 183usize, 184usize, 185usize, 186usize, 187usize, 188usize, 189usize, 190usize, 191usize, 192usize, 193usize, 194usize, 195usize, 196usize, 197usize, 198usize, 199usize, 200usize, 201usize, 202usize, 203usize, 204usize, 205usize, 206usize, 207usize, 208usize, 209usize, 210usize, 211usize, 212usize, 213usize, 214usize, 215usize, 216usize, 217usize, 218usize, 219usize, 220usize, 221usize, 222usize, 223usize, 224usize, 225usize, 226usize, 227usize, 228usize, 229usize, 230usize, 231usize, 232usize, 233usize, 234usize, 235usize, 236usize, 237usize, 238usize, 239usize, 240usize, 241usize, 242usize, 243usize, 244usize, 245usize, 246usize, 247usize, 248usize, 249usize, 250usize, 251usize, 252usize, 253usize, 254usize, 255usize, 256usize, 257usize, 258usize, 259usize, 260usize, 261usize, 262usize, 263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 269usize, 270usize, 271usize, 272usize, 273usize, 274usize, 275usize, 276usize, 277usize, 278usize, 279usize, 280usize, 281usize, 282usize, 283usize, 284usize, 285usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 292usize, 293usize, 294usize, 295usize, 296usize, 297usize, 298usize, 299usize, 300usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 311usize, 312usize, 313usize, 314usize, 315usize, 316usize, 317usize, 318usize, 319usize, 320usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 327usize, 328usize, 329usize, 330usize, 331usize, 332usize, 333usize, 334usize, 335usize, 336usize, 337usize, 338usize, 339usize, 340usize, 341usize, 342usize, 343usize, 344usize, 345usize, 346usize, 347usize, 348usize, 349usize, 350usize, 351usize, 352usize, 353usize, 354usize, 355usize, 356usize, 357usize, 358usize, 359usize, 360usize, 361usize, 362usize, 363usize, 364usize, 365usize, 366usize, 367usize, 368usize, 369usize, 370usize, 371usize, 372usize, 373usize, 374usize, 375usize, 376usize, 377usize, 378usize, 379usize, 380usize, 381usize, 382usize, 383usize, 384usize, 385usize, 386usize, 387usize, 388usize, 389usize, 390usize, 391usize, 392usize, 393usize, 394usize, 395usize, 396usize, 397usize, 398usize, 399usize, 400usize, 401usize, 402usize, 403usize, 404usize, 405usize, 406usize, 407usize, 408usize, 409usize, 410usize, 411usize, 412usize, 413usize, 414usize, 415usize, 416usize, 417usize, 418usize, 419usize, 420usize, 421usize, 422usize, 423usize, 424usize, 425usize, 426usize, 427usize, 428usize, 429usize, 430usize, 431usize, 432usize, 433usize, 434usize, 435usize, 436usize, 437usize, 438usize, 439usize, 440usize, 441usize, 442usize, 443usize, 444usize, 445usize, 446usize, 447usize, 448usize, 449usize, 450usize, 451usize, 452usize, 453usize, 454usize, 455usize, 456usize, 457usize, 458usize, 459usize, 460usize, 461usize, 462usize, 463usize, 464usize, 465usize, 466usize, 467usize, 468usize, 469usize, 470usize, 471usize, 472usize, 473usize, 474usize, 475usize, 476usize, 477usize, 478usize, 479usize, 480usize, 481usize, 482usize, 483usize, 484usize, 485usize, 486usize, 487usize, 488usize, 489usize, 490usize, 491usize, 492usize, 493usize, 494usize, 495usize, 496usize, 497usize, 498usize, 499usize, 500usize, 501usize, 502usize, 503usize, 504usize, 505usize, 506usize, 507usize, 508usize, 509usize, 510usize, 511usize, 512usize, 513usize, 514usize, 515usize, 516usize, 517usize, 518usize, 519usize, 520usize, 521usize, 522usize, 523usize, 524usize, 525usize, 526usize, 527usize, 528usize, 529usize, 530usize, 531usize, 532usize, 533usize, 534usize, 535usize, 536usize, 537usize, 538usize, 539usize, 540usize, 541usize, 542usize, 543usize, 544usize, 545usize, 546usize, 547usize, 548usize, 549usize, 550usize, 551usize, 552usize, 553usize, 554usize, 555usize, 556usize, 557usize, 558usize, 559usize, 560usize, 561usize, 562usize, 563usize, 564usize, 565usize, 566usize, 567usize, 568usize, 569usize, 570usize, 571usize, 572usize, 573usize, 574usize, 575usize, 576usize, 577usize, 578usize, 579usize, 580usize, 581usize, 582usize, 583usize, 584usize, 585usize, 586usize, 587usize, 588usize, 589usize, 590usize, 591usize, 592usize, 593usize, 594usize, 595usize, 596usize, 597usize, 598usize, 599usize, 600usize, 601usize, 602usize, 603usize, 604usize, 605usize, 606usize, 607usize, 608usize, 609usize, 610usize, 611usize, 612usize, 613usize, 614usize, 615usize, 616usize, 617usize, 618usize, 619usize, 620usize, 621usize, 622usize, 623usize, 624usize, 625usize, 626usize, 627usize, 628usize, 629usize, 630usize, 631usize, 632usize, 633usize, 634usize, 635usize, 636usize, 637usize, 638usize, 639usize, 640usize, 641usize, 642usize, 643usize, 644usize, 645usize, 646usize, 647usize, 648usize, 649usize, 650usize, 651usize, 652usize, 653usize, 654usize, 655usize, 656usize, 657usize, 658usize, 659usize, 660usize, 661usize, 662usize, 663usize, 664usize, 665usize, 666usize, 667usize, 668usize, 669usize, 670usize, 671usize, 672usize, 673usize, 674usize, 675usize, 676usize, 677usize, 678usize, 679usize, 680usize, 681usize, 682usize, 683usize, 684usize, 685usize, 686usize, 687usize, 688usize, 689usize, 690usize, 691usize, 692usize, 693usize, 694usize, 695usize, 696usize, 697usize, 698usize, 699usize, 700usize, 701usize, 702usize, 703usize, 704usize, 705usize, 706usize, 707usize, 708usize, 709usize, 710usize, 711usize, 712usize, 713usize, 714usize, 715usize, 716usize, 717usize, 718usize, 719usize, 720usize, 721usize, 722usize, 723usize, 724usize, 725usize, 726usize, 727usize, 728usize, 729usize, 730usize, 731usize, 732usize, 733usize, 734usize, 735usize, 736usize, 737usize, 738usize, 739usize, 740usize, 741usize, 742usize, 743usize, 744usize, 745usize, 746usize, 747usize, 748usize, 749usize, 750usize, 751usize, 752usize, 753usize, 754usize, 755usize, 756usize, 757usize, 758usize, 759usize, 760usize, 761usize, 762usize, 763usize, 764usize, 765usize, 766usize, 767usize, 768usize, 769usize, 770usize, 771usize, 772usize, 773usize, 774usize, 775usize, 776usize, 777usize, 778usize, 779usize, 780usize, 781usize, 782usize, 783usize, 784usize, 785usize, 786usize, 787usize, 788usize, 789usize, 790usize, 791usize, 792usize, 793usize, 794usize, 795usize, 796usize, 797usize, 798usize, 799usize, 800usize, 801usize, 802usize, 803usize, 804usize, 805usize, 806usize, 807usize, 808usize, 809usize, 810usize, 811usize, 812usize, 813usize, 814usize, 815usize, 816usize, 817usize, 818usize, 819usize, 820usize, 821usize, 822usize, 823usize, 824usize, 825usize, 826usize, 827usize, 828usize, 829usize, 830usize, 831usize, 832usize, 833usize, 834usize, 835usize, 836usize, 837usize, 838usize, 839usize, 840usize, 841usize, 842usize, 843usize, 844usize, 845usize, 846usize, 847usize, 848usize, 849usize, 850usize, 851usize, 852usize, 853usize, 854usize, 855usize, 856usize, 857usize, 858usize, 859usize, 860usize, 861usize, 862usize, 863usize, 864usize, 865usize, 866usize, 867usize, 868usize, 869usize, 870usize, 871usize, 872usize, 873usize, 874usize, 875usize, 876usize, 877usize, 878usize, 879usize, 880usize, 881usize, 882usize, 883usize, 884usize, 885usize, 886usize, 887usize, 888usize, 889usize, 890usize, 891usize, 892usize, 893usize, 894usize, 895usize, 896usize, 897usize, 898usize, 899usize, 900usize, 901usize, 902usize, 903usize, 904usize, 905usize, 906usize, 907usize, 908usize, 909usize, 910usize, 911usize, 912usize, 913usize, 914usize, 915usize, 916usize, 917usize, 918usize, 919usize, 920usize, 921usize, 922usize, 923usize, 924usize, 925usize, 926usize, 927usize, 928usize, 929usize, 930usize, 931usize, 932usize, 933usize, 934usize, 935usize, 936usize, 937usize, 938usize, 939usize, 940usize, 941usize, 942usize, 943usize, 944usize, 945usize, 946usize, 947usize, 948usize, 949usize, 950usize, 951usize, 952usize, 953usize, 954usize, 955usize, 956usize, 957usize, 958usize, 959usize, 960usize, 961usize, 962usize, 963usize, 964usize, 965usize, 966usize, 967usize, 968usize, 969usize, 970usize, 971usize, 972usize, 973usize, 974usize, 975usize, 976usize, 977usize, 978usize, 979usize, 980usize, 981usize, 982usize, 983usize, 984usize, 985usize, 986usize, 987usize, 988usize, 989usize, 990usize, 991usize, 992usize, 993usize, 994usize, 995usize, 996usize, 997usize, 998usize, 999usize, 1000usize, 1001usize, 1002usize, 1003usize, 1004usize, 1005usize, 1006usize, 1007usize, 1008usize, 1009usize, 1010usize, 1011usize, 1012usize, 1013usize, 1014usize, 1015usize, 1016usize, 1017usize, 1018usize, 1019usize, 1020usize, 1021usize, 1022usize, 1023usize, 1024usize, 1025usize, 1026usize, 1027usize, 1028usize, 1029usize, 1030usize, 1031usize, 1032usize, 1033usize, 1034usize, 1035usize, 1036usize, 1037usize, 1038usize, 1039usize, 1040usize, 1041usize, 1042usize, 1043usize, 1044usize, 1045usize, 1046usize, 1047usize, 1048usize, 1049usize, 1050usize, 1051usize, 1052usize, 1053usize, 1054usize, 1055usize, 1056usize, 1057usize, 1058usize, 1059usize, 1060usize, 1061usize, 1062usize, 1063usize, 1064usize, 1065usize, 1066usize, 1067usize, 1068usize, 1069usize, 1070usize, 1071usize, 1072usize, 1073usize, 1074usize, 1075usize, 1076usize, 1077usize, 1078usize, 1079usize, 1080usize, 1081usize, 1082usize, 1083usize, 1084usize, 1085usize, 1086usize, 1087usize, 1088usize, 1089usize, 1090usize, 1091usize, 1092usize, 1093usize, 1094usize, 1095usize, 1096usize];
const FN_1_CALLEES: &[usize] = &[183usize];
const FN_2_GLOBALS: &[usize] = &[2usize];
const FN_2_CALLEES: &[usize] = &[0usize, 183usize];
const FN_3_GLOBALS: &[usize] = &[2usize];
const FN_3_CALLEES: &[usize] = &[0usize, 183usize];
const FN_4_GLOBALS: &[usize] = &[2usize];
const FN_4_CALLEES: &[usize] = &[0usize, 183usize];
const FN_5_GLOBALS: &[usize] = &[2usize];
const FN_5_CALLEES: &[usize] = &[0usize, 183usize];
const FN_6_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_6_CALLEES: &[usize] = &[0usize, 183usize];
const FN_7_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_7_CALLEES: &[usize] = &[0usize, 8usize, 183usize];
const FN_8_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_8_CALLEES: &[usize] = &[0usize, 9usize, 183usize];
const FN_9_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_9_CALLEES: &[usize] = &[0usize, 0usize, 183usize];
const FN_10_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_10_CALLEES: &[usize] = &[0usize, 10usize, 183usize];
const FN_11_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_11_CALLEES: &[usize] = &[0usize, 1usize, 183usize];
const FN_12_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_12_CALLEES: &[usize] = &[0usize, 5usize, 183usize];
const FN_13_GLOBALS: &[usize] = &[2usize];
const FN_13_CALLEES: &[usize] = &[0usize, 165usize];
const FN_14_GLOBALS: &[usize] = &[2usize];
const FN_14_CALLEES: &[usize] = &[0usize, 165usize];
const FN_15_GLOBALS: &[usize] = &[2usize];
const FN_15_CALLEES: &[usize] = &[0usize];
const FN_16_GLOBALS: &[usize] = &[2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_GLOBALS: &[usize] = &[2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_GLOBALS: &[usize] = &[2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 2usize];
const FN_19_GLOBALS: &[usize] = &[2usize];
const FN_19_CALLEES: &[usize] = &[0usize, 183usize];
const FN_20_GLOBALS: &[usize] = &[2usize];
const FN_20_CALLEES: &[usize] = &[0usize, 183usize];
const FN_21_GLOBALS: &[usize] = &[2usize];
const FN_21_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 183usize];
const FN_22_GLOBALS: &[usize] = &[2usize];
const FN_22_CALLEES: &[usize] = &[0usize, 1usize, 183usize];
const FN_23_GLOBALS: &[usize] = &[2usize];
const FN_23_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_24_GLOBALS: &[usize] = &[2usize];
const FN_24_CALLEES: &[usize] = &[0usize, 5usize];
const FN_25_GLOBALS: &[usize] = &[2usize];
const FN_25_CALLEES: &[usize] = &[0usize, 1usize];
const FN_26_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_26_CALLEES: &[usize] = &[0usize, 165usize];
const FN_27_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_27_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 183usize];
const FN_28_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_28_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 183usize];
const FN_29_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_29_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 183usize];
const FN_30_GLOBALS: &[usize] = &[2usize];
const FN_30_CALLEES: &[usize] = &[0usize, 183usize];
const FN_31_GLOBALS: &[usize] = &[2usize];
const FN_31_CALLEES: &[usize] = &[0usize, 183usize];
const FN_32_GLOBALS: &[usize] = &[2usize];
const FN_32_CALLEES: &[usize] = &[0usize, 183usize];
const FN_33_GLOBALS: &[usize] = &[2usize];
const FN_33_CALLEES: &[usize] = &[0usize, 183usize];
const FN_34_GLOBALS: &[usize] = &[2usize];
const FN_34_CALLEES: &[usize] = &[0usize, 1usize, 166usize, 0usize, 183usize];
const FN_35_GLOBALS: &[usize] = &[2usize];
const FN_35_CALLEES: &[usize] = &[0usize, 0usize, 166usize, 1usize, 183usize];
const FN_36_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_36_CALLEES: &[usize] = &[0usize, 183usize, 19usize];
const FN_37_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_37_CALLEES: &[usize] = &[0usize, 183usize, 20usize];
const FN_38_GLOBALS: &[usize] = &[2usize];
const FN_38_CALLEES: &[usize] = &[0usize, 19usize, 166usize, 20usize, 17usize];
const FN_39_GLOBALS: &[usize] = &[2usize];
const FN_39_CALLEES: &[usize] = &[0usize, 20usize, 166usize, 19usize, 17usize];
const FN_40_GLOBALS: &[usize] = &[2usize];
const FN_40_CALLEES: &[usize] = &[0usize, 167usize];
const FN_41_GLOBALS: &[usize] = &[2usize];
const FN_41_CALLEES: &[usize] = &[0usize, 167usize];
const FN_42_GLOBALS: &[usize] = &[2usize];
const FN_42_CALLEES: &[usize] = &[0usize, 167usize];
const FN_43_GLOBALS: &[usize] = &[2usize];
const FN_43_CALLEES: &[usize] = &[0usize, 0usize, 166usize];
const FN_44_GLOBALS: &[usize] = &[2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 1usize, 183usize, 166usize];
const FN_45_GLOBALS: &[usize] = &[2usize, 11usize, 5usize];
const FN_45_CALLEES: &[usize] = &[0usize, 165usize, 183usize, 2usize, 184usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 168usize];
const FN_46_GLOBALS: &[usize] = &[2usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 183usize];
const FN_47_GLOBALS: &[usize] = &[2usize];
const FN_47_CALLEES: &[usize] = &[0usize, 26usize, 183usize];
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
const FN_58_CALLEES: &[usize] = &[0usize, 183usize];
const FN_59_GLOBALS: &[usize] = &[2usize];
const FN_59_CALLEES: &[usize] = &[0usize, 183usize];
const FN_60_GLOBALS: &[usize] = &[2usize];
const FN_60_CALLEES: &[usize] = &[0usize, 0usize];
const FN_61_GLOBALS: &[usize] = &[2usize];
const FN_61_CALLEES: &[usize] = &[0usize];
const FN_62_GLOBALS: &[usize] = &[2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 183usize];
const FN_63_GLOBALS: &[usize] = &[2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 2usize];
const FN_64_GLOBALS: &[usize] = &[2usize];
const FN_64_CALLEES: &[usize] = &[0usize, 183usize];
const FN_65_GLOBALS: &[usize] = &[2usize];
const FN_65_CALLEES: &[usize] = &[0usize, 183usize];
const FN_66_GLOBALS: &[usize] = &[2usize];
const FN_66_CALLEES: &[usize] = &[0usize, 183usize];
const FN_67_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_67_CALLEES: &[usize] = &[0usize, 13usize, 183usize];
const FN_68_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 15usize, 183usize, 14usize];
const FN_69_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_69_CALLEES: &[usize] = &[0usize, 183usize];
const FN_70_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_70_CALLEES: &[usize] = &[0usize, 21usize, 183usize, 11usize];
const FN_71_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_71_CALLEES: &[usize] = &[0usize, 183usize];
const FN_72_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_72_CALLEES: &[usize] = &[0usize, 8usize, 183usize];
const FN_73_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_73_CALLEES: &[usize] = &[0usize, 9usize, 183usize];
const FN_74_GLOBALS: &[usize] = &[2usize];
const FN_74_CALLEES: &[usize] = &[0usize, 169usize];
const FN_75_GLOBALS: &[usize] = &[2usize];
const FN_75_CALLEES: &[usize] = &[0usize, 169usize];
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
const FN_85_CALLEES: &[usize] = &[0usize, 169usize, 183usize, 26usize];
const FN_86_GLOBALS: &[usize] = &[2usize];
const FN_86_CALLEES: &[usize] = &[0usize, 44usize];
const FN_87_GLOBALS: &[usize] = &[2usize];
const FN_87_CALLEES: &[usize] = &[0usize, 45usize];
const FN_88_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_88_CALLEES: &[usize] = &[0usize, 169usize, 27usize, 11usize, 8usize, 15usize, 0usize, 3usize];
const FN_89_GLOBALS: &[usize] = &[2usize, 18usize, 21usize, 20usize];
const FN_89_CALLEES: &[usize] = &[0usize, 169usize];
const FN_90_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_90_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 183usize];
const FN_91_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_91_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 183usize];
const FN_92_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_92_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 183usize];
const FN_93_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize, 4usize];
const FN_93_CALLEES: &[usize] = &[0usize, 169usize, 183usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_94_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize];
const FN_94_CALLEES: &[usize] = &[0usize, 169usize, 183usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_95_GLOBALS: &[usize] = &[2usize];
const FN_95_CALLEES: &[usize] = &[0usize, 55usize, 15usize, 183usize, 44usize, 45usize];
const FN_96_GLOBALS: &[usize] = &[2usize];
const FN_96_CALLEES: &[usize] = &[0usize, 183usize];
const FN_97_GLOBALS: &[usize] = &[2usize];
const FN_97_CALLEES: &[usize] = &[0usize, 183usize];
const FN_98_GLOBALS: &[usize] = &[2usize];
const FN_98_CALLEES: &[usize] = &[0usize, 183usize];
const FN_99_GLOBALS: &[usize] = &[2usize];
const FN_99_CALLEES: &[usize] = &[0usize, 183usize];
const FN_100_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_100_CALLEES: &[usize] = &[0usize, 183usize, 14usize, 19usize, 13usize];
const FN_101_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_101_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 166usize, 1usize, 2usize];
const FN_102_GLOBALS: &[usize] = &[2usize];
const FN_102_CALLEES: &[usize] = &[0usize, 14usize, 10usize];
const FN_103_GLOBALS: &[usize] = &[2usize];
const FN_103_CALLEES: &[usize] = &[0usize, 14usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[2usize];
const FN_104_CALLEES: &[usize] = &[0usize, 14usize, 12usize];
const FN_105_GLOBALS: &[usize] = &[2usize, 21usize];
const FN_105_CALLEES: &[usize] = &[0usize, 169usize];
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
const FN_117_CALLEES: &[usize] = &[0usize, 35usize, 183usize];
const FN_118_GLOBALS: &[usize] = &[2usize];
const FN_118_CALLEES: &[usize] = &[0usize];
const FN_119_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_119_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 183usize];
const FN_120_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_120_CALLEES: &[usize] = &[0usize, 183usize];
const FN_121_GLOBALS: &[usize] = &[2usize];
const FN_121_CALLEES: &[usize] = &[0usize, 37usize];
const FN_122_GLOBALS: &[usize] = &[2usize];
const FN_122_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 183usize, 71usize];
const FN_123_GLOBALS: &[usize] = &[2usize];
const FN_123_CALLEES: &[usize] = &[0usize, 27usize, 39usize, 15usize, 71usize];
const FN_124_GLOBALS: &[usize] = &[2usize];
const FN_124_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_125_GLOBALS: &[usize] = &[2usize];
const FN_125_CALLEES: &[usize] = &[0usize, 5usize];
const FN_126_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_126_CALLEES: &[usize] = &[0usize, 183usize, 23usize, 1usize, 0usize];
const FN_127_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_127_CALLEES: &[usize] = &[0usize, 183usize, 42usize];
const FN_128_GLOBALS: &[usize] = &[2usize, 18usize, 4usize, 21usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 183usize, 0usize, 165usize, 19usize, 28usize];
const FN_129_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_129_CALLEES: &[usize] = &[0usize, 43usize, 183usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_130_CALLEES: &[usize] = &[0usize, 43usize, 183usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 183usize, 5usize];
const FN_132_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_132_CALLEES: &[usize] = &[0usize, 44usize, 183usize, 21usize];
const FN_133_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_133_CALLEES: &[usize] = &[0usize, 44usize, 183usize, 22usize];
const FN_134_GLOBALS: &[usize] = &[2usize];
const FN_134_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 24usize, 1usize, 8usize, 0usize, 0usize, 1usize, 185usize, 71usize];
const FN_135_GLOBALS: &[usize] = &[2usize];
const FN_135_CALLEES: &[usize] = &[0usize, 2usize, 23usize];
const FN_136_GLOBALS: &[usize] = &[2usize];
const FN_136_CALLEES: &[usize] = &[0usize, 73usize, 186usize];
const FN_137_GLOBALS: &[usize] = &[2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 170usize];
const FN_138_GLOBALS: &[usize] = &[2usize];
const FN_138_CALLEES: &[usize] = &[0usize, 170usize];
const FN_139_GLOBALS: &[usize] = &[2usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_GLOBALS: &[usize] = &[2usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_GLOBALS: &[usize] = &[2usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[2usize];
const FN_142_CALLEES: &[usize] = &[0usize, 74usize];
const FN_143_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_143_CALLEES: &[usize] = &[0usize, 36usize, 183usize];
const FN_144_GLOBALS: &[usize] = &[2usize];
const FN_144_CALLEES: &[usize] = &[0usize, 183usize];
const FN_145_GLOBALS: &[usize] = &[2usize];
const FN_145_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 8usize, 1usize, 0usize, 185usize];
const FN_146_GLOBALS: &[usize] = &[2usize];
const FN_146_CALLEES: &[usize] = &[0usize, 12usize, 23usize, 1usize, 2usize, 8usize, 1usize, 185usize, 35usize];
const FN_147_GLOBALS: &[usize] = &[2usize];
const FN_147_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 25usize, 23usize, 24usize, 0usize, 8usize, 0usize, 0usize, 185usize, 35usize];
const FN_148_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_148_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_149_GLOBALS: &[usize] = &[2usize];
const FN_149_CALLEES: &[usize] = &[0usize, 50usize, 84usize];
const FN_150_GLOBALS: &[usize] = &[2usize];
const FN_150_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_151_GLOBALS: &[usize] = &[2usize];
const FN_151_CALLEES: &[usize] = &[0usize, 24usize, 2usize, 23usize];
const FN_152_GLOBALS: &[usize] = &[2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 73usize, 183usize, 23usize, 25usize, 2usize, 1usize, 8usize, 0usize, 185usize, 35usize, 1usize, 166usize, 0usize, 0usize, 172usize, 24usize, 173usize, 87usize];
const FN_153_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_153_CALLEES: &[usize] = &[0usize, 36usize, 183usize, 88usize, 71usize];
const FN_154_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_154_CALLEES: &[usize] = &[0usize, 36usize, 183usize, 88usize, 71usize];
const FN_155_GLOBALS: &[usize] = &[2usize];
const FN_155_CALLEES: &[usize] = &[0usize, 90usize, 51usize, 84usize, 183usize];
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
const FN_166_CALLEES: &[usize] = &[0usize, 183usize];
const FN_167_GLOBALS: &[usize] = &[2usize];
const FN_167_CALLEES: &[usize] = &[0usize, 183usize];
const FN_168_GLOBALS: &[usize] = &[2usize];
const FN_168_CALLEES: &[usize] = &[0usize, 0usize];
const FN_169_GLOBALS: &[usize] = &[2usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 183usize];
const FN_170_GLOBALS: &[usize] = &[2usize];
const FN_170_CALLEES: &[usize] = &[0usize, 1usize, 183usize];
const FN_171_GLOBALS: &[usize] = &[2usize];
const FN_171_CALLEES: &[usize] = &[0usize, 183usize];
const FN_172_GLOBALS: &[usize] = &[2usize, 100usize, 101usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[2usize];
const FN_173_CALLEES: &[usize] = &[0usize];
const FN_174_GLOBALS: &[usize] = &[2usize, 1084usize];
const FN_174_CALLEES: &[usize] = &[0usize, 59usize, 2usize, 8usize];
const FN_175_GLOBALS: &[usize] = &[2usize];
const FN_175_CALLEES: &[usize] = &[0usize];
const FN_176_GLOBALS: &[usize] = &[2usize, 1084usize];
const FN_176_CALLEES: &[usize] = &[0usize, 61usize, 2usize, 8usize];
const FN_177_GLOBALS: &[usize] = &[2usize];
const FN_177_CALLEES: &[usize] = &[0usize, 54usize, 10usize, 166usize, 167usize, 1usize];
const FN_178_GLOBALS: &[usize] = &[2usize];
const FN_178_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 174usize, 0usize, 166usize, 167usize, 54usize, 10usize, 20usize, 187usize, 175usize];
const FN_179_GLOBALS: &[usize] = &[2usize];
const FN_179_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 185usize];
const FN_180_GLOBALS: &[usize] = &[2usize];
const FN_180_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 185usize];
const FN_181_GLOBALS: &[usize] = &[2usize];
const FN_181_CALLEES: &[usize] = &[0usize, 3usize, 183usize, 26usize, 176usize, 1usize, 177usize, 178usize, 179usize, 0usize, 19usize, 17usize, 174usize, 167usize, 2usize, 53usize, 1usize];
const FN_182_GLOBALS: &[usize] = &[2usize];
const FN_182_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 176usize, 183usize, 3usize, 180usize, 181usize, 178usize, 1usize, 0usize, 185usize];
const FN_183_GLOBALS: &[usize] = &[2usize, 36usize, 48usize, 177usize, 269usize];
const FN_183_CALLEES: &[usize] = &[0usize, 60usize, 183usize];
const FN_184_GLOBALS: &[usize] = &[2usize, 82usize];
const FN_184_CALLEES: &[usize] = &[0usize, 66usize, 183usize];
const FN_185_GLOBALS: &[usize] = &[2usize, 59usize, 48usize, 60usize, 54usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 3usize, 26usize, 57usize, 60usize, 61usize, 185usize];
const FN_186_GLOBALS: &[usize] = &[2usize, 52usize, 54usize, 55usize, 53usize, 48usize, 269usize];
const FN_186_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 3usize, 60usize, 185usize];
const FN_187_GLOBALS: &[usize] = &[2usize, 11usize, 27usize, 31usize, 28usize, 30usize];
const FN_187_CALLEES: &[usize] = &[0usize, 165usize, 56usize, 183usize, 13usize, 3usize, 12usize, 8usize, 60usize, 167usize, 1usize, 20usize, 2usize, 24usize, 55usize, 185usize];
const FN_188_GLOBALS: &[usize] = &[2usize, 601usize];
const FN_188_CALLEES: &[usize] = &[0usize, 62usize, 0usize, 0usize];
const FN_189_GLOBALS: &[usize] = &[2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_190_GLOBALS: &[usize] = &[2usize, 31usize, 36usize, 35usize, 37usize];
const FN_190_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 60usize, 3usize, 6usize, 4usize, 26usize, 179usize, 167usize, 55usize, 175usize, 2usize, 185usize];
const FN_191_GLOBALS: &[usize] = &[2usize, 42usize, 43usize, 45usize, 46usize];
const FN_191_CALLEES: &[usize] = &[0usize, 60usize];
const FN_192_GLOBALS: &[usize] = &[2usize, 42usize, 43usize, 44usize, 47usize, 48usize];
const FN_192_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize];
const FN_193_GLOBALS: &[usize] = &[2usize];
const FN_193_CALLEES: &[usize] = &[0usize, 27usize, 69usize, 0usize];
const FN_194_GLOBALS: &[usize] = &[2usize, 269usize, 48usize];
const FN_194_CALLEES: &[usize] = &[0usize, 3usize, 183usize, 27usize, 60usize, 1usize];
const FN_195_GLOBALS: &[usize] = &[2usize, 59usize, 60usize, 269usize, 48usize];
const FN_195_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 183usize, 7usize, 1usize, 185usize, 9usize, 2usize];
const FN_196_GLOBALS: &[usize] = &[2usize, 52usize, 54usize, 55usize, 53usize, 269usize, 48usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 183usize, 27usize, 60usize, 13usize, 185usize, 3usize];
const FN_197_GLOBALS: &[usize] = &[2usize, 27usize, 30usize, 31usize, 32usize, 28usize];
const FN_197_CALLEES: &[usize] = &[0usize, 1usize, 183usize, 27usize, 60usize, 61usize, 62usize, 7usize, 185usize, 166usize, 187usize, 2usize];
const FN_198_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_198_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 183usize, 19usize, 0usize, 17usize];
const FN_199_GLOBALS: &[usize] = &[2usize, 36usize, 601usize, 31usize, 32usize, 35usize, 37usize];
const FN_199_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 183usize, 1usize, 5usize, 62usize, 70usize, 7usize, 185usize, 166usize, 187usize, 175usize, 179usize, 2usize];
const FN_200_GLOBALS: &[usize] = &[2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 26usize, 176usize, 177usize, 178usize, 179usize];
const FN_201_GLOBALS: &[usize] = &[2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 183usize, 12usize, 182usize, 183usize, 7usize, 26usize, 5usize, 0usize, 185usize];
const FN_202_GLOBALS: &[usize] = &[2usize];
const FN_202_CALLEES: &[usize] = &[0usize, 54usize];
const FN_203_GLOBALS: &[usize] = &[2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 3usize];
const FN_204_GLOBALS: &[usize] = &[2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 13usize, 183usize];
const FN_205_GLOBALS: &[usize] = &[2usize];
const FN_205_CALLEES: &[usize] = &[0usize, 183usize, 13usize, 27usize, 3usize, 1usize, 185usize, 2usize, 13usize, 184usize];
const FN_206_GLOBALS: &[usize] = &[2usize];
const FN_206_CALLEES: &[usize] = &[0usize, 183usize, 2usize, 0usize, 1usize, 13usize, 4usize, 27usize, 185usize];
const FN_207_GLOBALS: &[usize] = &[2usize];
const FN_207_CALLEES: &[usize] = &[0usize, 53usize];
const FN_208_GLOBALS: &[usize] = &[2usize, 208usize, 214usize, 49usize, 52usize, 55usize, 57usize, 62usize, 63usize, 65usize, 66usize, 378usize, 76usize, 78usize, 82usize, 97usize, 98usize, 104usize, 105usize, 123usize, 124usize, 126usize, 145usize, 146usize, 171usize, 177usize, 199usize, 269usize];
const FN_208_CALLEES: &[usize] = &[0usize, 60usize];
const FN_209_GLOBALS: &[usize] = &[2usize, 601usize, 605usize, 609usize, 614usize, 616usize, 617usize, 1076usize, 1077usize, 1078usize];
const FN_209_CALLEES: &[usize] = &[0usize, 62usize];
const FN_210_GLOBALS: &[usize] = &[2usize, 145usize, 147usize, 171usize, 207usize];
const FN_210_CALLEES: &[usize] = &[0usize, 60usize];
const FN_211_GLOBALS: &[usize] = &[2usize, 285usize, 319usize, 350usize, 355usize, 364usize];
const FN_211_CALLEES: &[usize] = &[0usize, 60usize];
const FN_212_GLOBALS: &[usize] = &[2usize, 251usize, 268usize, 281usize, 284usize, 322usize, 345usize, 357usize, 363usize, 367usize, 372usize, 56usize, 61usize, 201usize, 52usize];
const FN_212_CALLEES: &[usize] = &[0usize, 60usize];
const FN_213_GLOBALS: &[usize] = &[2usize, 613usize, 614usize, 747usize, 886usize, 601usize];
const FN_213_CALLEES: &[usize] = &[0usize, 62usize];
const FN_214_GLOBALS: &[usize] = &[2usize];
const FN_214_CALLEES: &[usize] = &[0usize, 180usize, 181usize, 177usize];
const FN_215_GLOBALS: &[usize] = &[2usize, 35usize, 31usize, 32usize];
const FN_215_CALLEES: &[usize] = &[0usize, 60usize];
const FN_216_GLOBALS: &[usize] = &[2usize, 37usize];
const FN_216_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 1usize, 27usize, 60usize];
const FN_217_GLOBALS: &[usize] = &[2usize, 48usize, 36usize];
const FN_217_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize, 1usize, 8usize];
const FN_218_GLOBALS: &[usize] = &[2usize, 48usize, 8usize, 36usize, 37usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 183usize, 3usize, 2usize, 13usize, 4usize, 185usize];
const FN_219_GLOBALS: &[usize] = &[2usize, 48usize, 36usize, 37usize];
const FN_219_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 3usize, 2usize, 13usize, 4usize, 185usize];
const FN_220_GLOBALS: &[usize] = &[2usize, 48usize, 36usize];
const FN_220_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 13usize, 3usize, 8usize, 183usize, 185usize];
const FN_221_GLOBALS: &[usize] = &[2usize];
const FN_221_CALLEES: &[usize] = &[0usize, 27usize, 1usize, 13usize, 4usize, 185usize];
const FN_222_GLOBALS: &[usize] = &[2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 81usize, 13usize, 2usize, 1usize, 3usize, 185usize, 1usize, 13usize, 186usize, 183usize];
const FN_223_GLOBALS: &[usize] = &[2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 104usize];
const FN_224_GLOBALS: &[usize] = &[2usize];
const FN_224_CALLEES: &[usize] = &[0usize];
const FN_225_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_225_CALLEES: &[usize] = &[0usize, 64usize, 188usize, 65usize, 183usize, 79usize];
const FN_226_GLOBALS: &[usize] = &[2usize];
const FN_226_CALLEES: &[usize] = &[0usize, 188usize];
const FN_227_GLOBALS: &[usize] = &[2usize, 37usize, 48usize, 36usize, 35usize];
const FN_227_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 27usize, 60usize, 1usize, 78usize, 0usize, 0usize, 2usize];
const FN_228_GLOBALS: &[usize] = &[2usize];
const FN_228_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 3usize, 4usize, 7usize];
const FN_229_GLOBALS: &[usize] = &[2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 3usize];
const FN_230_GLOBALS: &[usize] = &[2usize];
const FN_230_CALLEES: &[usize] = &[0usize, 85usize, 183usize];
const FN_231_GLOBALS: &[usize] = &[2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 85usize, 183usize];
const FN_232_GLOBALS: &[usize] = &[2usize];
const FN_232_CALLEES: &[usize] = &[0usize, 85usize, 183usize];
const FN_233_GLOBALS: &[usize] = &[2usize];
const FN_233_CALLEES: &[usize] = &[0usize, 85usize, 183usize];
const FN_234_GLOBALS: &[usize] = &[2usize];
const FN_234_CALLEES: &[usize] = &[0usize, 43usize, 73usize, 183usize];
const FN_235_GLOBALS: &[usize] = &[2usize];
const FN_235_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 73usize];
const FN_236_GLOBALS: &[usize] = &[2usize];
const FN_236_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 13usize, 73usize];
const FN_237_GLOBALS: &[usize] = &[2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 6usize, 73usize];
const FN_238_GLOBALS: &[usize] = &[2usize];
const FN_238_CALLEES: &[usize] = &[0usize, 183usize, 7usize, 72usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_239_GLOBALS: &[usize] = &[2usize];
const FN_239_CALLEES: &[usize] = &[0usize, 183usize, 7usize, 72usize, 5usize, 3usize, 7usize, 4usize, 0usize, 8usize];
const FN_240_GLOBALS: &[usize] = &[2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 183usize, 3usize, 185usize];
const FN_241_GLOBALS: &[usize] = &[2usize];
const FN_241_CALLEES: &[usize] = &[0usize, 183usize, 165usize, 73usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 185usize, 95usize];
const FN_242_GLOBALS: &[usize] = &[2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 183usize, 73usize, 13usize, 1usize, 3usize, 185usize, 95usize];
const FN_243_GLOBALS: &[usize] = &[2usize];
const FN_243_CALLEES: &[usize] = &[0usize, 7usize, 183usize, 72usize, 165usize, 9usize, 4usize, 4usize];
const FN_244_GLOBALS: &[usize] = &[2usize];
const FN_244_CALLEES: &[usize] = &[0usize, 82usize, 98usize];
const FN_245_GLOBALS: &[usize] = &[2usize];
const FN_245_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 96usize, 187usize, 80usize];
const FN_246_GLOBALS: &[usize] = &[2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 183usize, 72usize, 165usize, 9usize, 4usize, 13usize, 73usize, 10usize, 1usize];
const FN_247_GLOBALS: &[usize] = &[2usize];
const FN_247_CALLEES: &[usize] = &[0usize, 82usize, 101usize];
const FN_248_GLOBALS: &[usize] = &[2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 85usize, 183usize, 97usize, 187usize, 1usize, 96usize, 80usize];
const FN_249_GLOBALS: &[usize] = &[2usize];
const FN_249_CALLEES: &[usize] = &[0usize, 183usize];
const FN_250_GLOBALS: &[usize] = &[2usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_GLOBALS: &[usize] = &[2usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_GLOBALS: &[usize] = &[2usize];
const FN_252_CALLEES: &[usize] = &[0usize, 64usize];
const FN_253_GLOBALS: &[usize] = &[2usize];
const FN_253_CALLEES: &[usize] = &[0usize, 65usize, 183usize];
const FN_254_GLOBALS: &[usize] = &[2usize];
const FN_254_CALLEES: &[usize] = &[0usize, 183usize, 109usize];
const FN_255_GLOBALS: &[usize] = &[2usize];
const FN_255_CALLEES: &[usize] = &[0usize, 183usize, 104usize];
const FN_256_GLOBALS: &[usize] = &[2usize];
const FN_256_CALLEES: &[usize] = &[0usize, 183usize, 7usize, 5usize, 27usize, 1usize, 185usize];
const FN_257_GLOBALS: &[usize] = &[2usize];
const FN_257_CALLEES: &[usize] = &[0usize, 27usize, 183usize];
const FN_258_GLOBALS: &[usize] = &[2usize];
const FN_258_CALLEES: &[usize] = &[0usize, 26usize, 183usize];
const FN_259_GLOBALS: &[usize] = &[2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 13usize, 92usize, 3usize, 185usize];
const FN_260_GLOBALS: &[usize] = &[2usize];
const FN_260_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize];
const FN_261_GLOBALS: &[usize] = &[2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 178usize];
const FN_262_GLOBALS: &[usize] = &[2usize];
const FN_262_CALLEES: &[usize] = &[0usize, 165usize];
const FN_263_GLOBALS: &[usize] = &[2usize];
const FN_263_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 185usize];
const FN_264_GLOBALS: &[usize] = &[2usize];
const FN_264_CALLEES: &[usize] = &[0usize, 185usize];
const FN_265_GLOBALS: &[usize] = &[2usize];
const FN_265_CALLEES: &[usize] = &[0usize, 111usize];
const FN_266_GLOBALS: &[usize] = &[2usize, 1087usize, 1088usize];
const FN_266_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_267_GLOBALS: &[usize] = &[2usize];
const FN_267_CALLEES: &[usize] = &[0usize, 183usize, 165usize, 7usize, 4usize, 28usize, 5usize, 2usize, 27usize, 185usize, 1usize];
const FN_268_GLOBALS: &[usize] = &[2usize];
const FN_268_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 5usize, 7usize, 2usize, 114usize, 5usize, 185usize, 7usize];
const FN_269_GLOBALS: &[usize] = &[2usize];
const FN_269_CALLEES: &[usize] = &[0usize, 72usize, 0usize];
const FN_270_GLOBALS: &[usize] = &[2usize];
const FN_270_CALLEES: &[usize] = &[0usize, 0usize];
const FN_271_GLOBALS: &[usize] = &[2usize];
const FN_271_CALLEES: &[usize] = &[0usize, 183usize, 13usize, 3usize, 185usize];
const FN_272_GLOBALS: &[usize] = &[2usize];
const FN_272_CALLEES: &[usize] = &[0usize, 4usize, 27usize, 183usize, 112usize];
const FN_273_GLOBALS: &[usize] = &[2usize];
const FN_273_CALLEES: &[usize] = &[0usize, 4usize, 27usize, 183usize, 112usize, 13usize, 4usize, 3usize, 185usize, 1usize];
const FN_274_GLOBALS: &[usize] = &[2usize];
const FN_274_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 4usize, 3usize, 185usize];
const FN_275_GLOBALS: &[usize] = &[2usize, 1085usize];
const FN_275_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 113usize];
const FN_276_GLOBALS: &[usize] = &[2usize, 1087usize, 1088usize];
const FN_276_CALLEES: &[usize] = &[0usize, 72usize, 5usize, 3usize];
const FN_277_GLOBALS: &[usize] = &[2usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 180usize, 181usize, 177usize];
const FN_278_GLOBALS: &[usize] = &[2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 183usize, 4usize, 5usize, 2usize, 185usize];
const FN_279_GLOBALS: &[usize] = &[2usize, 116usize, 48usize, 117usize];
const FN_279_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 3usize, 185usize, 185usize];
const FN_280_GLOBALS: &[usize] = &[2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 183usize, 120usize];
const FN_281_GLOBALS: &[usize] = &[2usize, 116usize];
const FN_281_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize];
const FN_282_GLOBALS: &[usize] = &[2usize, 42usize, 43usize];
const FN_282_CALLEES: &[usize] = &[0usize, 60usize];
const FN_283_GLOBALS: &[usize] = &[2usize, 45usize, 46usize];
const FN_283_CALLEES: &[usize] = &[0usize, 60usize];
const FN_284_GLOBALS: &[usize] = &[2usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 269usize];
const FN_284_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_285_GLOBALS: &[usize] = &[2usize];
const FN_285_CALLEES: &[usize] = &[0usize, 2usize, 13usize, 183usize];
const FN_286_GLOBALS: &[usize] = &[2usize];
const FN_286_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 183usize, 4usize, 5usize, 2usize, 185usize, 1usize, 177usize, 12usize, 111usize, 107usize];
const FN_287_GLOBALS: &[usize] = &[2usize, 52usize, 54usize, 56usize, 53usize, 269usize, 48usize];
const FN_287_CALLEES: &[usize] = &[0usize, 183usize, 182usize, 120usize, 0usize, 185usize, 4usize, 13usize, 3usize, 185usize];
const FN_288_GLOBALS: &[usize] = &[2usize, 52usize, 48usize, 53usize];
const FN_288_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_289_GLOBALS: &[usize] = &[2usize, 1085usize, 1090usize];
const FN_289_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 5usize];
const FN_290_GLOBALS: &[usize] = &[2usize, 52usize, 54usize, 66usize, 48usize, 53usize];
const FN_290_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_291_GLOBALS: &[usize] = &[2usize];
const FN_291_CALLEES: &[usize] = &[0usize, 4usize, 74usize];
const FN_292_GLOBALS: &[usize] = &[2usize, 1085usize];
const FN_292_CALLEES: &[usize] = &[0usize, 60usize, 77usize];
const FN_293_GLOBALS: &[usize] = &[2usize, 202usize, 48usize, 269usize, 36usize, 177usize];
const FN_293_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 182usize, 120usize, 72usize, 113usize];
const FN_294_GLOBALS: &[usize] = &[2usize, 213usize];
const FN_294_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 129usize];
const FN_295_GLOBALS: &[usize] = &[2usize, 222usize, 251usize, 233usize, 270usize, 247usize, 253usize, 254usize, 260usize, 229usize, 230usize];
const FN_295_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 0usize, 60usize];
const FN_296_GLOBALS: &[usize] = &[2usize, 1085usize, 208usize, 214usize];
const FN_296_CALLEES: &[usize] = &[0usize, 60usize];
const FN_297_GLOBALS: &[usize] = &[2usize, 1085usize, 52usize, 59usize, 48usize, 269usize, 36usize, 37usize, 42usize, 43usize, 45usize, 46usize, 53usize, 60usize];
const FN_297_CALLEES: &[usize] = &[0usize, 60usize, 0usize, 183usize, 0usize, 2usize, 185usize];
const FN_298_GLOBALS: &[usize] = &[2usize];
const FN_298_CALLEES: &[usize] = &[0usize, 4usize, 75usize];
const FN_299_GLOBALS: &[usize] = &[2usize, 213usize, 123usize, 124usize, 214usize];
const FN_299_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_300_GLOBALS: &[usize] = &[2usize, 1085usize];
const FN_300_CALLEES: &[usize] = &[0usize, 60usize, 76usize];
const FN_301_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 42usize, 43usize, 45usize, 46usize, 36usize, 37usize, 59usize, 60usize, 52usize, 53usize, 1085usize, 27usize];
const FN_301_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 2usize, 0usize, 105usize, 62usize, 106usize];
const FN_302_GLOBALS: &[usize] = &[2usize];
const FN_302_CALLEES: &[usize] = &[0usize, 12usize, 183usize, 188usize];
const FN_303_GLOBALS: &[usize] = &[2usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize];
const FN_303_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_304_GLOBALS: &[usize] = &[2usize, 59usize, 48usize, 60usize];
const FN_304_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_305_GLOBALS: &[usize] = &[2usize, 56usize];
const FN_305_CALLEES: &[usize] = &[0usize, 4usize, 185usize, 7usize, 72usize, 183usize, 4usize, 2usize, 5usize, 2usize, 185usize];
const FN_306_GLOBALS: &[usize] = &[2usize, 48usize, 36usize, 37usize];
const FN_306_CALLEES: &[usize] = &[0usize, 13usize, 60usize, 3usize, 185usize];
const FN_307_GLOBALS: &[usize] = &[2usize, 59usize, 54usize, 48usize, 55usize, 1085usize, 60usize, 269usize];
const FN_307_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 120usize, 182usize, 62usize, 13usize, 3usize, 185usize];
const FN_308_GLOBALS: &[usize] = &[2usize, 48usize, 269usize];
const FN_308_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_309_GLOBALS: &[usize] = &[2usize, 1094usize, 1095usize, 1096usize];
const FN_309_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_310_GLOBALS: &[usize] = &[2usize];
const FN_310_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 144usize, 2usize, 4usize, 146usize, 119usize, 185usize];
const FN_311_GLOBALS: &[usize] = &[2usize];
const FN_311_CALLEES: &[usize] = &[0usize, 187usize, 183usize];
const FN_312_GLOBALS: &[usize] = &[2usize];
const FN_312_CALLEES: &[usize] = &[0usize, 183usize, 172usize];
const FN_313_GLOBALS: &[usize] = &[2usize, 1086usize];
const FN_313_CALLEES: &[usize] = &[0usize, 183usize, 13usize, 3usize, 185usize];
const FN_314_GLOBALS: &[usize] = &[2usize, 36usize, 48usize, 177usize, 269usize, 161usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 185usize, 3usize, 185usize];
const FN_315_GLOBALS: &[usize] = &[2usize, 48usize, 269usize];
const FN_315_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize];
const FN_316_GLOBALS: &[usize] = &[2usize];
const FN_316_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 110usize];
const FN_317_GLOBALS: &[usize] = &[2usize];
const FN_317_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 13usize, 4usize, 3usize, 185usize, 1usize];
const FN_318_GLOBALS: &[usize] = &[2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 183usize, 64usize, 84usize, 188usize, 120usize, 65usize, 122usize, 0usize];
const FN_319_GLOBALS: &[usize] = &[2usize, 218usize, 202usize, 161usize, 82usize];
const FN_319_CALLEES: &[usize] = &[0usize, 183usize, 120usize, 0usize, 185usize, 120usize, 72usize];
const FN_320_GLOBALS: &[usize] = &[2usize, 218usize, 178usize, 36usize, 48usize, 177usize, 161usize, 179usize, 82usize, 56usize];
const FN_320_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 73usize, 185usize, 185usize, 120usize, 183usize, 0usize, 4usize, 120usize];
const FN_321_GLOBALS: &[usize] = &[2usize, 1085usize, 48usize, 269usize, 60usize, 53usize, 177usize, 201usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 59usize, 52usize, 54usize, 66usize, 76usize, 55usize];
const FN_321_CALLEES: &[usize] = &[0usize, 117usize, 183usize, 13usize, 0usize, 60usize, 3usize, 116usize, 0usize, 177usize, 4usize, 3usize, 13usize, 4usize, 1usize, 185usize];
const FN_322_GLOBALS: &[usize] = &[2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 121usize, 178usize, 183usize, 2usize];
const FN_323_GLOBALS: &[usize] = &[2usize, 218usize, 178usize, 161usize, 179usize, 76usize, 77usize, 78usize];
const FN_323_CALLEES: &[usize] = &[0usize, 183usize, 13usize, 3usize, 4usize, 185usize, 120usize, 0usize, 185usize, 182usize, 120usize, 72usize];
const FN_324_GLOBALS: &[usize] = &[2usize, 218usize, 161usize, 76usize, 77usize, 178usize, 179usize, 78usize];
const FN_324_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 1usize, 4usize, 185usize, 120usize, 0usize, 185usize, 120usize, 72usize, 182usize, 14usize];
const FN_325_GLOBALS: &[usize] = &[2usize, 207usize];
const FN_325_CALLEES: &[usize] = &[0usize, 73usize, 183usize, 0usize];
const FN_326_GLOBALS: &[usize] = &[2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 183usize];
const FN_327_GLOBALS: &[usize] = &[2usize, 145usize, 171usize];
const FN_327_CALLEES: &[usize] = &[0usize, 0usize, 183usize, 13usize, 73usize, 3usize, 185usize];
const FN_328_GLOBALS: &[usize] = &[2usize, 147usize, 176usize];
const FN_328_CALLEES: &[usize] = &[0usize, 113usize, 121usize, 177usize, 183usize, 0usize, 185usize, 73usize, 0usize, 0usize];
const FN_329_GLOBALS: &[usize] = &[2usize];
const FN_329_CALLEES: &[usize] = &[0usize, 185usize, 183usize, 72usize, 13usize, 3usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_330_GLOBALS: &[usize] = &[2usize, 1086usize];
const FN_330_CALLEES: &[usize] = &[0usize, 13usize, 72usize, 3usize, 183usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_331_GLOBALS: &[usize] = &[2usize, 172usize, 132usize, 175usize, 270usize];
const FN_331_CALLEES: &[usize] = &[0usize, 183usize, 3usize, 124usize, 72usize, 113usize, 121usize, 177usize, 138usize, 2usize, 133usize, 125usize, 0usize, 60usize];
const FN_332_GLOBALS: &[usize] = &[2usize, 172usize, 132usize, 175usize];
const FN_332_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 183usize, 113usize, 3usize, 124usize, 113usize, 15usize, 177usize];
const FN_333_GLOBALS: &[usize] = &[2usize];
const FN_333_CALLEES: &[usize] = &[0usize, 183usize, 6usize];
const FN_334_GLOBALS: &[usize] = &[2usize, 213usize, 214usize];
const FN_334_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 13usize];
const FN_335_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 36usize, 27usize, 37usize, 28usize, 59usize, 60usize, 1085usize, 213usize, 52usize, 214usize, 53usize, 1092usize, 1087usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 60usize, 3usize, 74usize, 72usize, 0usize, 177usize, 4usize, 62usize, 75usize, 113usize, 1usize, 5usize, 2usize, 185usize];
const FN_336_GLOBALS: &[usize] = &[2usize];
const FN_336_CALLEES: &[usize] = &[0usize, 148usize, 183usize, 0usize];
const FN_337_GLOBALS: &[usize] = &[2usize];
const FN_337_CALLEES: &[usize] = &[0usize, 10usize, 150usize];
const FN_338_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 36usize, 37usize, 27usize, 28usize, 59usize, 60usize, 1085usize, 1092usize, 1087usize];
const FN_338_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 74usize, 62usize, 75usize, 72usize, 113usize, 5usize, 2usize];
const FN_339_GLOBALS: &[usize] = &[2usize, 218usize, 178usize, 36usize, 48usize, 177usize, 161usize, 179usize];
const FN_339_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 73usize, 185usize, 185usize, 137usize, 64usize, 84usize, 183usize, 188usize, 120usize, 12usize, 65usize, 182usize, 71usize];
const FN_340_GLOBALS: &[usize] = &[2usize];
const FN_340_CALLEES: &[usize] = &[0usize, 178usize, 183usize, 65usize, 120usize];
const FN_341_GLOBALS: &[usize] = &[2usize];
const FN_341_CALLEES: &[usize] = &[0usize, 130usize, 150usize];
const FN_342_GLOBALS: &[usize] = &[2usize];
const FN_342_CALLEES: &[usize] = &[0usize, 9usize, 150usize];
const FN_343_GLOBALS: &[usize] = &[2usize];
const FN_343_CALLEES: &[usize] = &[0usize, 84usize, 183usize, 188usize, 120usize, 12usize, 65usize, 182usize, 71usize];
const FN_344_GLOBALS: &[usize] = &[2usize];
const FN_344_CALLEES: &[usize] = &[0usize, 183usize, 65usize, 120usize];
const FN_345_GLOBALS: &[usize] = &[2usize, 56usize, 217usize, 202usize, 36usize, 48usize, 177usize, 269usize];
const FN_345_CALLEES: &[usize] = &[0usize, 102usize, 64usize, 183usize, 73usize, 13usize, 3usize, 185usize, 185usize, 7usize, 5usize, 130usize];
const FN_346_GLOBALS: &[usize] = &[2usize];
const FN_346_CALLEES: &[usize] = &[0usize, 136usize, 127usize, 183usize, 64usize, 9usize];
const FN_347_GLOBALS: &[usize] = &[2usize, 171usize];
const FN_347_CALLEES: &[usize] = &[0usize, 73usize, 183usize, 0usize, 72usize, 113usize, 122usize, 177usize, 142usize, 118usize];
const FN_348_GLOBALS: &[usize] = &[2usize, 135usize];
const FN_348_CALLEES: &[usize] = &[0usize, 3usize, 183usize, 72usize, 113usize, 122usize, 177usize, 142usize, 118usize];
const FN_349_GLOBALS: &[usize] = &[2usize, 133usize];
const FN_349_CALLEES: &[usize] = &[0usize, 73usize, 3usize, 183usize, 72usize, 113usize, 122usize, 177usize, 119usize, 111usize];
const FN_350_GLOBALS: &[usize] = &[2usize, 147usize];
const FN_350_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 72usize, 113usize, 11usize];
const FN_351_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 1085usize, 52usize, 53usize];
const FN_351_CALLEES: &[usize] = &[0usize, 117usize, 183usize, 13usize, 0usize, 60usize, 3usize, 116usize, 72usize, 112usize, 2usize, 177usize, 11usize, 4usize, 185usize];
const FN_352_GLOBALS: &[usize] = &[2usize, 269usize, 48usize, 1085usize, 54usize];
const FN_352_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 60usize, 3usize, 62usize, 185usize];
const FN_353_GLOBALS: &[usize] = &[2usize, 145usize, 154usize, 171usize, 188usize, 199usize, 206usize, 207usize, 222usize, 251usize, 233usize, 270usize, 236usize, 247usize, 253usize, 254usize, 260usize, 229usize, 230usize];
const FN_353_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 183usize, 121usize, 178usize, 0usize, 60usize, 132usize, 127usize, 140usize, 141usize, 113usize, 13usize, 177usize, 14usize];
const FN_354_GLOBALS: &[usize] = &[2usize, 48usize];
const FN_354_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_355_GLOBALS: &[usize] = &[2usize, 48usize, 54usize, 55usize];
const FN_355_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_356_GLOBALS: &[usize] = &[2usize, 60usize, 1085usize, 54usize, 55usize];
const FN_356_CALLEES: &[usize] = &[0usize, 60usize, 0usize, 183usize, 0usize, 62usize, 0usize];
const FN_357_GLOBALS: &[usize] = &[2usize, 53usize];
const FN_357_CALLEES: &[usize] = &[0usize, 60usize, 0usize, 183usize, 0usize];
const FN_358_GLOBALS: &[usize] = &[2usize, 177usize];
const FN_358_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 60usize, 76usize, 183usize, 121usize, 178usize, 127usize, 140usize, 141usize, 128usize, 113usize, 2usize];
const FN_359_GLOBALS: &[usize] = &[2usize, 146usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 72usize, 165usize, 3usize, 185usize];
const FN_360_GLOBALS: &[usize] = &[2usize, 172usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 124usize, 72usize, 113usize, 122usize, 177usize, 0usize, 165usize, 3usize, 185usize];
const FN_361_GLOBALS: &[usize] = &[2usize, 171usize, 145usize, 172usize];
const FN_361_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 123usize, 113usize, 113usize, 73usize, 0usize, 72usize, 122usize, 177usize, 0usize, 185usize, 124usize, 165usize, 3usize, 185usize];
const FN_362_GLOBALS: &[usize] = &[2usize, 52usize];
const FN_362_CALLEES: &[usize] = &[0usize, 128usize, 177usize, 183usize, 178usize, 139usize, 65usize, 120usize, 136usize, 2usize, 133usize, 132usize, 134usize, 0usize, 185usize, 6usize];
const FN_363_GLOBALS: &[usize] = &[2usize];
const FN_363_CALLEES: &[usize] = &[0usize, 112usize, 183usize, 120usize, 126usize, 149usize, 178usize, 113usize, 15usize, 0usize];
const FN_364_GLOBALS: &[usize] = &[2usize, 147usize, 176usize];
const FN_364_CALLEES: &[usize] = &[0usize, 112usize, 183usize, 120usize, 121usize, 177usize, 178usize, 0usize, 60usize, 113usize, 182usize, 126usize, 149usize, 2usize, 15usize, 0usize];
const FN_365_GLOBALS: &[usize] = &[2usize, 356usize, 50usize, 51usize, 145usize, 154usize, 171usize, 188usize, 199usize, 206usize, 207usize];
const FN_365_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 120usize, 0usize, 4usize, 182usize, 185usize, 116usize, 72usize, 122usize, 177usize, 127usize, 11usize, 121usize, 60usize, 132usize, 117usize, 2usize];
const FN_366_GLOBALS: &[usize] = &[2usize, 202usize];
const FN_366_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 182usize, 120usize, 0usize, 185usize, 72usize, 2usize, 4usize, 13usize, 3usize, 13usize, 4usize, 185usize, 12usize, 138usize];
const FN_367_GLOBALS: &[usize] = &[2usize, 1095usize, 1096usize];
const FN_367_CALLEES: &[usize] = &[0usize, 183usize, 3usize, 5usize, 165usize, 0usize];
const FN_368_GLOBALS: &[usize] = &[2usize];
const FN_368_CALLEES: &[usize] = &[0usize, 1usize, 177usize];
const FN_369_GLOBALS: &[usize] = &[2usize, 135usize];
const FN_369_CALLEES: &[usize] = &[0usize, 73usize, 3usize, 183usize, 72usize, 113usize, 122usize, 177usize, 142usize, 152usize];
const FN_370_GLOBALS: &[usize] = &[2usize, 1094usize, 147usize, 144usize, 169usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 183usize, 5usize, 151usize, 0usize, 113usize, 1usize, 124usize, 135usize];
const FN_371_GLOBALS: &[usize] = &[2usize, 217usize, 202usize, 36usize, 48usize, 177usize, 269usize];
const FN_371_CALLEES: &[usize] = &[0usize, 73usize, 13usize, 3usize, 185usize, 4usize, 185usize];
const FN_372_GLOBALS: &[usize] = &[2usize];
const FN_372_CALLEES: &[usize] = &[0usize, 113usize, 183usize, 182usize, 120usize, 147usize, 27usize, 4usize, 165usize];
const FN_373_GLOBALS: &[usize] = &[2usize];
const FN_373_CALLEES: &[usize] = &[0usize, 183usize];
const FN_374_GLOBALS: &[usize] = &[2usize];
const FN_374_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 27usize, 183usize, 5usize, 185usize];
const FN_375_GLOBALS: &[usize] = &[2usize];
const FN_375_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 177usize, 12usize, 183usize, 3usize, 185usize];
const FN_376_GLOBALS: &[usize] = &[2usize, 94usize, 631usize, 76usize, 99usize, 630usize, 96usize, 77usize, 56usize, 95usize];
const FN_376_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 185usize, 13usize, 4usize, 7usize, 72usize, 5usize, 2usize, 185usize, 3usize];
const FN_377_GLOBALS: &[usize] = &[2usize, 94usize, 631usize, 76usize, 99usize, 630usize, 96usize, 52usize, 54usize, 56usize, 55usize, 53usize, 95usize, 77usize];
const FN_377_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 176usize, 177usize, 27usize, 183usize, 4usize, 73usize, 112usize, 102usize, 4usize, 185usize];
const FN_378_GLOBALS: &[usize] = &[2usize, 56usize];
const FN_378_CALLEES: &[usize] = &[0usize, 13usize, 112usize, 102usize, 123usize, 3usize, 185usize, 189usize, 183usize, 4usize, 113usize];
const FN_379_GLOBALS: &[usize] = &[2usize, 48usize, 269usize];
const FN_379_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 72usize];
const FN_380_GLOBALS: &[usize] = &[2usize, 82usize];
const FN_380_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 17usize];
const FN_381_GLOBALS: &[usize] = &[2usize, 346usize, 347usize, 367usize, 368usize, 54usize, 55usize, 365usize, 76usize, 77usize, 366usize, 372usize, 59usize];
const FN_381_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 0usize, 3usize, 17usize];
const FN_382_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 42usize, 43usize, 45usize, 46usize, 36usize, 37usize, 59usize, 60usize, 52usize, 53usize, 241usize, 270usize, 272usize, 160usize, 366usize, 372usize, 249usize, 257usize, 263usize, 227usize, 232usize, 82usize];
const FN_382_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 60usize, 1usize, 2usize, 0usize, 17usize, 72usize, 165usize, 3usize, 3usize, 4usize, 185usize];
const FN_383_GLOBALS: &[usize] = &[2usize, 229usize, 230usize, 82usize, 59usize, 233usize, 247usize, 253usize, 254usize, 260usize, 100usize];
const FN_383_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 185usize, 18usize, 3usize, 3usize];
const FN_384_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 42usize, 43usize, 45usize, 46usize, 59usize, 60usize, 52usize, 53usize, 36usize, 37usize, 233usize, 61usize, 235usize, 234usize, 270usize, 271usize, 229usize, 230usize, 253usize, 247usize, 248usize, 254usize, 255usize, 260usize, 261usize];
const FN_384_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 1usize, 0usize, 18usize, 3usize, 8usize, 3usize];
const FN_385_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 42usize, 43usize, 45usize, 46usize, 36usize, 37usize, 59usize, 60usize, 52usize, 53usize, 1085usize, 229usize, 230usize, 82usize, 233usize, 247usize, 254usize, 260usize, 253usize, 27usize];
const FN_385_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 60usize, 1usize, 2usize, 0usize, 105usize, 17usize, 3usize, 62usize, 106usize, 185usize];
const FN_386_GLOBALS: &[usize] = &[2usize, 233usize, 59usize, 61usize, 235usize, 236usize, 237usize];
const FN_386_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 18usize, 3usize, 3usize, 2usize, 0usize, 13usize, 13usize, 4usize, 185usize];
const FN_387_GLOBALS: &[usize] = &[2usize, 223usize, 251usize, 252usize, 222usize, 82usize, 224usize, 225usize, 226usize, 227usize, 59usize];
const FN_387_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 185usize, 0usize, 13usize, 16usize, 153usize, 13usize, 3usize, 3usize, 17usize, 7usize, 5usize, 6usize, 185usize];
const FN_388_GLOBALS: &[usize] = &[2usize];
const FN_388_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 183usize, 3usize, 185usize];
const FN_389_GLOBALS: &[usize] = &[2usize, 222usize, 251usize, 82usize, 224usize, 225usize, 226usize];
const FN_389_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 0usize, 185usize, 1usize, 2usize, 16usize, 0usize, 13usize, 163usize, 19usize, 7usize, 112usize, 113usize, 155usize, 6usize, 5usize];
const FN_390_GLOBALS: &[usize] = &[2usize, 229usize, 230usize, 101usize, 233usize, 247usize, 253usize, 254usize, 260usize, 100usize];
const FN_390_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 13usize, 3usize, 13usize, 4usize, 185usize];
const FN_391_GLOBALS: &[usize] = &[2usize, 251usize, 222usize, 224usize, 82usize, 252usize, 223usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 4usize, 4usize, 185usize];
const FN_392_GLOBALS: &[usize] = &[2usize];
const FN_392_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 183usize, 176usize, 177usize, 2usize, 1usize, 185usize];
const FN_393_GLOBALS: &[usize] = &[2usize, 225usize, 226usize];
const FN_393_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 183usize, 0usize, 185usize, 0usize, 13usize, 16usize, 153usize, 111usize, 28usize, 110usize, 3usize, 4usize, 185usize];
const FN_394_GLOBALS: &[usize] = &[2usize, 207usize, 145usize, 135usize, 270usize];
const FN_394_CALLEES: &[usize] = &[0usize, 153usize, 140usize, 183usize, 13usize, 29usize, 73usize, 0usize, 72usize, 113usize, 121usize, 177usize, 178usize, 0usize, 185usize, 5usize, 125usize, 60usize, 131usize, 5usize, 3usize, 4usize, 28usize, 112usize, 4usize, 3usize, 185usize, 1usize, 158usize, 118usize, 141usize];
const FN_395_GLOBALS: &[usize] = &[2usize, 135usize, 207usize];
const FN_395_CALLEES: &[usize] = &[0usize, 3usize, 183usize, 73usize, 0usize, 72usize, 113usize, 122usize, 177usize, 16usize];
const FN_396_GLOBALS: &[usize] = &[2usize];
const FN_396_CALLEES: &[usize] = &[0usize, 112usize];
const FN_397_GLOBALS: &[usize] = &[2usize];
const FN_397_CALLEES: &[usize] = &[0usize, 156usize, 183usize, 18usize, 164usize, 19usize, 162usize, 20usize];
const FN_398_GLOBALS: &[usize] = &[2usize, 350usize, 1085usize, 308usize, 309usize, 123usize, 62usize, 172usize, 132usize, 175usize, 207usize, 213usize, 214usize, 97usize, 76usize, 78usize, 77usize, 98usize, 124usize];
const FN_398_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 30usize, 2usize, 183usize, 60usize, 77usize, 31usize, 185usize, 3usize, 72usize, 113usize, 73usize, 0usize, 122usize, 177usize, 178usize, 132usize, 134usize, 0usize, 185usize, 4usize, 121usize, 28usize, 110usize];
const FN_399_GLOBALS: &[usize] = &[2usize, 222usize, 82usize, 233usize, 101usize, 346usize, 605usize, 59usize, 60usize, 235usize, 241usize, 232usize, 242usize, 234usize, 223usize];
const FN_399_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 112usize, 4usize, 66usize, 185usize];
const FN_400_GLOBALS: &[usize] = &[2usize];
const FN_400_CALLEES: &[usize] = &[0usize, 111usize];
const FN_401_GLOBALS: &[usize] = &[2usize];
const FN_401_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 3usize, 27usize, 4usize, 28usize, 4usize, 185usize, 1usize, 30usize, 14usize, 111usize, 115usize, 145usize, 31usize, 2usize, 0usize, 165usize];
const FN_402_GLOBALS: &[usize] = &[2usize];
const FN_402_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 118usize, 116usize, 3usize, 185usize, 183usize];
const FN_403_GLOBALS: &[usize] = &[2usize];
const FN_403_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 116usize, 157usize, 4usize, 185usize];
const FN_404_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 347usize, 42usize, 43usize, 45usize, 46usize, 59usize, 60usize, 52usize, 53usize, 36usize, 37usize];
const FN_404_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 1usize, 2usize, 0usize];
const FN_405_GLOBALS: &[usize] = &[2usize, 270usize, 271usize, 233usize, 100usize, 101usize, 234usize];
const FN_405_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 0usize, 60usize, 2usize, 3usize, 118usize, 7usize, 5usize, 115usize, 185usize, 13usize, 3usize, 66usize, 4usize, 13usize, 67usize];
const FN_406_GLOBALS: &[usize] = &[2usize, 270usize];
const FN_406_CALLEES: &[usize] = &[0usize, 116usize, 183usize, 73usize, 142usize, 153usize, 5usize, 177usize, 178usize, 125usize, 0usize, 60usize, 113usize, 121usize, 132usize, 5usize, 3usize, 13usize, 7usize, 5usize, 115usize, 185usize, 3usize];
const FN_407_GLOBALS: &[usize] = &[2usize];
const FN_407_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 115usize, 118usize, 3usize, 117usize, 116usize, 28usize, 154usize, 16usize, 111usize, 6usize, 185usize];
const FN_408_GLOBALS: &[usize] = &[2usize];
const FN_408_CALLEES: &[usize] = &[0usize, 30usize, 14usize, 116usize, 27usize, 183usize, 143usize, 31usize, 2usize, 0usize, 4usize, 185usize];
const FN_409_GLOBALS: &[usize] = &[2usize];
const FN_409_CALLEES: &[usize] = &[0usize, 30usize, 14usize, 27usize, 183usize, 31usize, 2usize, 0usize, 4usize, 185usize];
const FN_410_GLOBALS: &[usize] = &[2usize];
const FN_410_CALLEES: &[usize] = &[0usize, 160usize, 7usize, 4usize, 27usize, 183usize, 0usize, 4usize, 0usize, 30usize, 32usize, 2usize, 13usize, 31usize, 3usize, 185usize, 146usize];
const FN_411_GLOBALS: &[usize] = &[2usize];
const FN_411_CALLEES: &[usize] = &[0usize, 160usize, 13usize, 30usize, 2usize, 183usize, 14usize, 0usize, 4usize, 27usize, 31usize, 185usize, 3usize];
const FN_412_GLOBALS: &[usize] = &[2usize];
const FN_412_CALLEES: &[usize] = &[0usize, 161usize, 30usize, 13usize, 31usize, 183usize, 27usize, 14usize, 32usize, 2usize, 0usize, 185usize, 3usize, 118usize, 146usize];
const FN_413_GLOBALS: &[usize] = &[2usize];
const FN_413_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 112usize];
const FN_414_GLOBALS: &[usize] = &[2usize];
const FN_414_CALLEES: &[usize] = &[0usize, 0usize, 148usize, 13usize, 141usize, 147usize, 4usize, 183usize, 3usize, 185usize, 4usize, 21usize, 160usize, 30usize, 31usize, 27usize, 2usize];
const FN_415_GLOBALS: &[usize] = &[2usize, 269usize, 48usize];
const FN_415_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_416_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 36usize, 37usize, 42usize, 43usize, 45usize, 46usize, 52usize, 53usize, 59usize, 60usize, 233usize, 234usize];
const FN_416_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 60usize, 1usize, 2usize, 0usize, 13usize, 4usize, 155usize, 185usize];
const FN_417_GLOBALS: &[usize] = &[2usize];
const FN_417_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 183usize, 118usize, 4usize, 185usize, 141usize];
const FN_418_GLOBALS: &[usize] = &[2usize];
const FN_418_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 30usize, 13usize, 31usize, 183usize, 27usize, 3usize, 185usize, 111usize, 2usize, 4usize, 8usize];
const FN_419_GLOBALS: &[usize] = &[2usize];
const FN_419_CALLEES: &[usize] = &[0usize, 160usize, 27usize, 183usize, 13usize, 3usize, 30usize, 14usize, 0usize, 2usize, 0usize, 31usize, 111usize, 185usize];
const FN_420_GLOBALS: &[usize] = &[2usize];
const FN_420_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 111usize];
const FN_421_GLOBALS: &[usize] = &[2usize];
const FN_421_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 112usize, 111usize, 0usize];
const FN_422_GLOBALS: &[usize] = &[2usize, 251usize, 82usize, 233usize, 101usize, 346usize, 605usize, 235usize, 241usize, 232usize, 242usize, 234usize, 252usize];
const FN_422_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 67usize, 4usize, 66usize, 185usize];
const FN_423_GLOBALS: &[usize] = &[2usize, 251usize, 82usize, 225usize, 227usize, 226usize, 233usize, 101usize, 346usize, 605usize, 235usize, 281usize, 241usize, 232usize, 242usize, 283usize, 56usize, 369usize, 348usize, 349usize, 282usize, 234usize, 252usize];
const FN_423_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 4usize, 4usize, 67usize, 66usize, 185usize];
const FN_424_GLOBALS: &[usize] = &[2usize, 207usize, 145usize, 135usize];
const FN_424_CALLEES: &[usize] = &[0usize, 183usize, 140usize, 73usize, 0usize, 72usize, 113usize, 121usize, 177usize, 178usize, 0usize, 185usize, 131usize, 111usize];
const FN_425_GLOBALS: &[usize] = &[2usize, 59usize];
const FN_425_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 3usize, 17usize];
const FN_426_GLOBALS: &[usize] = &[2usize, 346usize, 605usize];
const FN_426_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize];
const FN_427_GLOBALS: &[usize] = &[2usize, 56usize];
const FN_427_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize];
const FN_428_GLOBALS: &[usize] = &[2usize, 251usize];
const FN_428_CALLEES: &[usize] = &[0usize, 7usize, 183usize, 0usize, 13usize, 5usize, 116usize, 117usize, 3usize, 28usize, 73usize, 5usize, 177usize, 125usize, 0usize, 60usize];
const FN_429_GLOBALS: &[usize] = &[2usize, 1085usize, 270usize];
const FN_429_CALLEES: &[usize] = &[0usize, 72usize, 60usize, 62usize, 183usize, 142usize, 113usize, 121usize, 177usize, 125usize, 0usize];
const FN_430_GLOBALS: &[usize] = &[2usize];
const FN_430_CALLEES: &[usize] = &[0usize, 9usize, 10usize];
const FN_431_GLOBALS: &[usize] = &[2usize, 235usize, 61usize];
const FN_431_CALLEES: &[usize] = &[0usize, 150usize, 183usize, 3usize, 2usize, 0usize, 185usize, 20usize, 149usize, 0usize];
const FN_432_GLOBALS: &[usize] = &[2usize, 270usize, 251usize, 222usize, 224usize, 225usize, 226usize, 233usize, 234usize, 100usize, 82usize, 235usize, 61usize];
const FN_432_CALLEES: &[usize] = &[0usize, 5usize, 177usize, 183usize, 178usize, 125usize, 0usize, 185usize, 72usize, 2usize, 4usize, 22usize, 2usize, 16usize, 0usize, 13usize, 18usize, 165usize, 3usize, 20usize, 149usize, 0usize];
const FN_433_GLOBALS: &[usize] = &[2usize];
const FN_433_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 156usize];
const FN_434_GLOBALS: &[usize] = &[2usize];
const FN_434_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 120usize, 64usize, 1usize, 17usize];
const FN_435_GLOBALS: &[usize] = &[2usize];
const FN_435_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 120usize, 64usize, 1usize, 17usize, 144usize];
const FN_436_GLOBALS: &[usize] = &[2usize];
const FN_436_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 120usize, 64usize, 1usize, 149usize];
const FN_437_GLOBALS: &[usize] = &[2usize];
const FN_437_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 120usize, 64usize, 0usize, 1usize, 151usize];
const FN_438_GLOBALS: &[usize] = &[2usize];
const FN_438_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 120usize, 64usize, 0usize, 1usize, 151usize, 177usize, 182usize, 178usize, 159usize, 165usize, 167usize, 166usize];
const FN_439_GLOBALS: &[usize] = &[2usize, 217usize, 202usize];
const FN_439_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 185usize, 13usize, 120usize, 17usize, 138usize];
const FN_440_GLOBALS: &[usize] = &[2usize];
const FN_440_CALLEES: &[usize] = &[0usize, 156usize, 183usize, 120usize, 149usize, 17usize];
const FN_441_GLOBALS: &[usize] = &[2usize];
const FN_441_CALLEES: &[usize] = &[0usize, 151usize, 177usize, 183usize, 182usize, 120usize, 178usize, 159usize, 17usize, 165usize, 167usize, 166usize];
const FN_442_GLOBALS: &[usize] = &[2usize];
const FN_442_CALLEES: &[usize] = &[0usize, 1usize, 106usize, 154usize, 183usize, 120usize, 17usize, 144usize];
const FN_443_GLOBALS: &[usize] = &[2usize, 100usize, 101usize];
const FN_443_CALLEES: &[usize] = &[0usize, 1usize, 106usize, 154usize, 183usize, 120usize, 0usize, 185usize, 2usize, 13usize, 17usize, 155usize];
const FN_444_GLOBALS: &[usize] = &[2usize, 222usize, 251usize, 346usize, 56usize];
const FN_444_CALLEES: &[usize] = &[0usize, 1usize, 106usize, 154usize, 183usize, 120usize, 0usize, 185usize, 155usize, 2usize, 17usize, 73usize, 23usize];
const FN_445_GLOBALS: &[usize] = &[2usize, 147usize, 133usize, 52usize];
const FN_445_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 2usize, 4usize, 0usize, 113usize, 122usize, 177usize, 126usize, 3usize, 0usize, 185usize, 11usize];
const FN_446_GLOBALS: &[usize] = &[2usize, 145usize, 131usize, 172usize, 132usize, 175usize];
const FN_446_CALLEES: &[usize] = &[0usize, 0usize, 183usize, 3usize, 158usize];
const FN_447_GLOBALS: &[usize] = &[2usize, 145usize, 131usize];
const FN_447_CALLEES: &[usize] = &[0usize, 73usize, 0usize];
const FN_448_GLOBALS: &[usize] = &[2usize];
const FN_448_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 183usize, 2usize, 1usize, 185usize];
const FN_449_GLOBALS: &[usize] = &[2usize, 145usize, 156usize, 171usize, 72usize];
const FN_449_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 13usize, 72usize, 28usize, 165usize, 3usize, 73usize, 27usize, 113usize, 121usize, 177usize, 178usize, 0usize, 185usize, 185usize];
const FN_450_GLOBALS: &[usize] = &[2usize, 66usize];
const FN_450_CALLEES: &[usize] = &[0usize, 183usize, 125usize, 13usize, 14usize, 3usize, 0usize, 28usize, 165usize, 72usize, 185usize, 1usize, 156usize, 157usize, 175usize, 159usize, 177usize, 112usize, 4usize, 27usize];
const FN_451_GLOBALS: &[usize] = &[2usize];
const FN_451_CALLEES: &[usize] = &[0usize, 183usize, 126usize, 177usize, 5usize];
const FN_452_GLOBALS: &[usize] = &[2usize, 72usize, 171usize, 145usize, 156usize, 66usize];
const FN_452_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 0usize, 13usize, 73usize, 123usize, 116usize, 117usize, 0usize, 72usize, 113usize, 121usize, 177usize, 178usize, 0usize, 60usize, 1usize, 156usize, 3usize, 185usize, 157usize, 175usize, 159usize];
const FN_453_GLOBALS: &[usize] = &[2usize];
const FN_453_CALLEES: &[usize] = &[0usize, 11usize, 178usize, 177usize, 183usize, 182usize, 120usize, 8usize];
const FN_454_GLOBALS: &[usize] = &[2usize, 213usize, 222usize, 251usize];
const FN_454_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 0usize, 60usize, 17usize, 144usize, 177usize, 8usize, 7usize, 5usize];
const FN_455_GLOBALS: &[usize] = &[2usize, 222usize, 213usize];
const FN_455_CALLEES: &[usize] = &[0usize, 177usize, 60usize, 183usize, 176usize, 126usize];
const FN_456_GLOBALS: &[usize] = &[2usize, 251usize, 222usize];
const FN_456_CALLEES: &[usize] = &[0usize, 126usize, 177usize, 183usize, 127usize, 64usize, 151usize, 159usize, 165usize, 167usize, 182usize, 120usize, 166usize, 72usize, 24usize, 176usize, 9usize, 10usize, 25usize, 17usize, 144usize, 9usize, 10usize];
const FN_457_GLOBALS: &[usize] = &[2usize, 213usize, 379usize, 214usize, 123usize, 56usize, 62usize, 97usize, 78usize, 98usize, 52usize, 54usize, 66usize, 610usize, 55usize, 381usize, 380usize, 53usize, 124usize];
const FN_457_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 183usize, 13usize, 3usize, 67usize, 4usize, 68usize, 6usize, 185usize];
const FN_458_GLOBALS: &[usize] = &[2usize, 251usize, 222usize];
const FN_458_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 24usize, 176usize, 9usize, 182usize, 120usize, 10usize];
const FN_459_GLOBALS: &[usize] = &[2usize, 222usize, 213usize, 214usize];
const FN_459_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 24usize, 176usize, 9usize, 182usize, 120usize, 10usize, 0usize, 185usize, 129usize, 127usize];
const FN_460_GLOBALS: &[usize] = &[2usize, 1085usize, 222usize, 272usize, 245usize, 269usize, 273usize, 355usize, 357usize, 372usize];
const FN_460_CALLEES: &[usize] = &[0usize, 60usize];
const FN_461_GLOBALS: &[usize] = &[2usize, 1090usize, 1085usize];
const FN_461_CALLEES: &[usize] = &[0usize, 185usize, 183usize, 72usize, 2usize, 62usize, 4usize];
const FN_462_GLOBALS: &[usize] = &[2usize];
const FN_462_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 110usize];
const FN_463_GLOBALS: &[usize] = &[2usize];
const FN_463_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 185usize];
const FN_464_GLOBALS: &[usize] = &[2usize, 100usize, 101usize, 36usize, 37usize, 52usize, 53usize, 27usize, 28usize, 76usize, 77usize, 123usize, 124usize, 245usize, 246usize, 94usize, 95usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 48usize, 269usize];
const FN_464_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 120usize, 182usize];
const FN_465_GLOBALS: &[usize] = &[2usize, 50usize, 51usize];
const FN_465_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 120usize, 0usize, 28usize, 182usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 185usize];
const FN_466_GLOBALS: &[usize] = &[2usize, 104usize, 63usize, 93usize, 125usize, 49usize, 56usize, 217usize, 356usize, 213usize, 214usize];
const FN_466_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 120usize, 0usize, 22usize, 13usize, 28usize, 0usize, 1usize, 0usize, 102usize, 2usize, 0usize, 60usize, 0usize, 7usize];
const FN_467_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 1090usize, 40usize, 41usize, 105usize, 106usize, 59usize, 57usize, 49usize, 52usize, 27usize, 36usize];
const FN_467_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 183usize, 0usize, 178usize, 182usize, 120usize, 1usize, 28usize, 60usize, 0usize, 4usize, 72usize, 2usize, 3usize, 162usize, 21usize, 0usize, 1usize, 0usize, 161usize, 1usize, 11usize, 22usize, 13usize, 185usize];
const FN_468_GLOBALS: &[usize] = &[2usize, 54usize, 48usize, 55usize, 1085usize];
const FN_468_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 22usize, 62usize, 13usize, 160usize, 182usize, 120usize];
const FN_469_GLOBALS: &[usize] = &[2usize, 76usize, 27usize, 54usize, 48usize, 55usize, 78usize];
const FN_469_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 182usize, 120usize, 22usize, 1usize, 11usize];
const FN_470_GLOBALS: &[usize] = &[2usize, 58usize];
const FN_470_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 2usize, 0usize, 28usize, 1usize, 13usize, 4usize, 3usize, 185usize, 13usize];
const FN_471_GLOBALS: &[usize] = &[2usize, 50usize, 51usize];
const FN_471_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 13usize, 182usize, 120usize, 1usize, 13usize, 4usize, 3usize, 185usize];
const FN_472_GLOBALS: &[usize] = &[2usize];
const FN_472_CALLEES: &[usize] = &[0usize, 126usize, 177usize, 183usize, 0usize, 13usize, 8usize, 7usize];
const FN_473_GLOBALS: &[usize] = &[2usize, 104usize, 63usize, 93usize, 125usize, 217usize, 356usize];
const FN_473_CALLEES: &[usize] = &[0usize, 183usize, 28usize];
const FN_474_GLOBALS: &[usize] = &[2usize];
const FN_474_CALLEES: &[usize] = &[0usize, 183usize];
const FN_475_GLOBALS: &[usize] = &[2usize, 269usize, 48usize];
const FN_475_CALLEES: &[usize] = &[0usize, 183usize, 120usize, 1usize, 0usize, 60usize, 182usize];
const FN_476_GLOBALS: &[usize] = &[2usize, 41usize, 106usize];
const FN_476_CALLEES: &[usize] = &[0usize, 28usize, 183usize, 182usize, 120usize];
const FN_477_GLOBALS: &[usize] = &[2usize, 251usize, 82usize, 233usize, 101usize, 346usize, 605usize, 59usize, 60usize, 235usize, 234usize, 252usize];
const FN_477_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 13usize, 3usize, 183usize, 112usize, 4usize, 68usize, 185usize];
const FN_478_GLOBALS: &[usize] = &[2usize, 251usize, 1090usize];
const FN_478_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 183usize, 5usize, 24usize, 176usize, 9usize, 10usize, 0usize, 179usize];
const FN_479_GLOBALS: &[usize] = &[2usize, 202usize];
const FN_479_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 182usize, 120usize, 0usize, 28usize, 13usize, 3usize, 13usize, 4usize, 185usize, 12usize, 1usize];
const FN_480_GLOBALS: &[usize] = &[2usize, 50usize, 51usize];
const FN_480_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 2usize, 28usize, 1usize, 182usize, 120usize, 13usize, 3usize, 4usize, 185usize, 29usize, 133usize, 164usize];
const FN_481_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 36usize, 177usize];
const FN_481_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 138usize, 139usize, 2usize, 182usize, 120usize, 1usize, 110usize, 0usize, 60usize, 0usize, 11usize, 177usize, 13usize, 8usize];
const FN_482_GLOBALS: &[usize] = &[2usize, 213usize, 222usize, 251usize, 1090usize, 214usize];
const FN_482_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 129usize, 127usize, 126usize, 149usize, 177usize, 125usize, 72usize, 112usize, 147usize, 182usize, 120usize, 27usize, 5usize, 24usize, 176usize, 9usize, 10usize, 26usize, 0usize, 177usize, 179usize];
const FN_483_GLOBALS: &[usize] = &[2usize];
const FN_483_CALLEES: &[usize] = &[0usize, 183usize];
const FN_484_GLOBALS: &[usize] = &[2usize, 356usize];
const FN_484_CALLEES: &[usize] = &[0usize, 183usize, 147usize, 27usize, 4usize, 5usize, 139usize, 5usize, 177usize, 11usize, 8usize, 2usize, 138usize];
const FN_485_GLOBALS: &[usize] = &[2usize, 356usize, 56usize, 217usize];
const FN_485_CALLEES: &[usize] = &[0usize, 134usize, 2usize, 13usize, 3usize, 102usize, 4usize, 185usize, 29usize, 183usize, 0usize, 28usize, 163usize, 2usize, 138usize, 139usize, 2usize, 182usize, 120usize, 13usize];
const FN_486_GLOBALS: &[usize] = &[2usize];
const FN_486_CALLEES: &[usize] = &[0usize, 106usize, 181usize, 105usize];
const FN_487_GLOBALS: &[usize] = &[2usize];
const FN_487_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 183usize, 164usize];
const FN_488_GLOBALS: &[usize] = &[2usize];
const FN_488_CALLEES: &[usize] = &[0usize, 108usize, 180usize, 107usize, 183usize];
const FN_489_CALLEES: &[usize] = &[183usize];
const FN_511_CALLEES: &[usize] = &[183usize];
const FN_512_CALLEES: &[usize] = &[183usize];
const FN_515_CALLEES: &[usize] = &[183usize];
const FN_518_CALLEES: &[usize] = &[171usize];
const FN_520_CALLEES: &[usize] = &[183usize];
const FN_523_CALLEES: &[usize] = &[183usize];
const FN_532_CALLEES: &[usize] = &[183usize];
const FN_533_CALLEES: &[usize] = &[183usize];
const FN_536_CALLEES: &[usize] = &[183usize];
const FN_538_CALLEES: &[usize] = &[183usize];
const FN_539_CALLEES: &[usize] = &[183usize];
const FN_541_CALLEES: &[usize] = &[183usize];
const FN_542_CALLEES: &[usize] = &[183usize];
const FN_543_CALLEES: &[usize] = &[185usize];
const FN_545_CALLEES: &[usize] = &[184usize];
const FN_546_CALLEES: &[usize] = &[183usize];
const FN_548_CALLEES: &[usize] = &[183usize];
const FN_552_GLOBALS: &[usize] = &[2usize];
const FN_552_CALLEES: &[usize] = &[183usize, 13usize, 187usize, 3usize, 185usize];
const FN_553_CALLEES: &[usize] = &[183usize];
const FN_554_CALLEES: &[usize] = &[183usize];
const FN_557_CALLEES: &[usize] = &[183usize];
const FN_558_CALLEES: &[usize] = &[183usize];
const FN_560_CALLEES: &[usize] = &[183usize];
const FN_563_CALLEES: &[usize] = &[0usize, 183usize, 182usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_63d2ed3ccee7, step: None, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_48448ca42f48, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_41a4faf2a316, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_41a4faf2a316_step), globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_48356c50e979, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_5cd7d0c4e390, step: None, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_ffd12ec1d41f, step: None, globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_b9474a5d852f, step: None, globals: FN_453_GLOBALS, callees: FN_453_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_e05a86bbf03f, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_28799b53cbe8, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_28799b53cbe8_step), globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_e62ce41e226b, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_957e701fecf7, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3e7667067826, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_befd86f8944b, step: None, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_33b5628ae443, step: None, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_39784dba71e5, step: None, globals: FN_408_GLOBALS, callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_d5383ce4afb3, step: None, globals: FN_417_GLOBALS, callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_cc991a868f06, step: None, globals: FN_450_GLOBALS, callees: FN_450_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_e66187f0f2d5, step: None, globals: FN_454_GLOBALS, callees: FN_454_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_c78c6696756c, step: None, globals: FN_456_GLOBALS, callees: FN_456_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_5c8b780c6783, step: None, globals: FN_478_GLOBALS, callees: FN_478_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1695cb9053ec, step: None, globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_c7eee432aeaa, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_c7eee432aeaa_step), globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_737a7159c669, step: None, globals: FN_472_GLOBALS, callees: FN_472_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_7662f38394d0, step: Some(ctb_wasm_sub_85899_99792_20::ChunkFns::f_7662f38394d0_step), globals: FN_475_GLOBALS, callees: FN_475_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_15757f3a8c86, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_51215d395059, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_5b6292361445, step: None, globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_93f2f9ee3f07, step: None, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_23dc46f4c49c, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_57ea5f11930e, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_12ef0516ef57, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e_step), globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e_step), globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3dbfe9c82391, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_3dbfe9c82391_step), globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_fddc8cf60d63, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_fddc8cf60d63_step), globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_46abdabb4b7f, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_840697663657, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_f47761c861f5, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_953e167f6fd9, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3e091db512a5, step: None, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_2f2ed3532e4b, step: None, globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_4930d1b6b671, step: None, globals: FN_397_GLOBALS, callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_0e9906df573d, step: None, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_767728a05e18, step: None, globals: FN_410_GLOBALS, callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_c066d5d92269, step: None, globals: FN_414_GLOBALS, callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_8a62801780fc, step: None, globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_916a1e6ffa42, step: None, globals: FN_431_GLOBALS, callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_b26d9c9b897d, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_b26d9c9b897d_step), globals: FN_441_GLOBALS, callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_16513ea639b7, step: None, globals: FN_452_GLOBALS, callees: FN_452_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_abb1c5ab1112, step: None, globals: FN_455_GLOBALS, callees: FN_455_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_67e42804af5f, step: None, globals: FN_458_GLOBALS, callees: FN_458_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_30b0e72f81a7, step: None, globals: FN_459_GLOBALS, callees: FN_459_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_8089e4296f27, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_8089e4296f27_step), globals: FN_461_GLOBALS, callees: FN_461_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_324bbee3a1bd, step: None, globals: FN_484_GLOBALS, callees: FN_484_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_7aaab6f18ee3, step: Some(ctb_wasm_sub_85899_99792_20::ChunkFns::f_7aaab6f18ee3_step), globals: FN_467_GLOBALS, callees: FN_467_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_650e30216ba3, step: None, globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_9cf2fcd80b2e, step: Some(ctb_wasm_sub_85899_99792_19::ChunkFns::f_9cf2fcd80b2e_step), globals: FN_466_GLOBALS, callees: FN_466_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_9f13c30259fe, step: None, globals: FN_465_GLOBALS, callees: FN_465_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_5f823776b2e8, step: None, globals: FN_474_GLOBALS, callees: FN_474_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_e5967ecdb176, step: None, globals: FN_479_GLOBALS, callees: FN_479_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_628cedb0b9c6, step: None, globals: FN_468_GLOBALS, callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_f40792fe8b8b, step: None, globals: FN_469_GLOBALS, callees: FN_469_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_dc9fe24fc521, step: None, globals: FN_481_GLOBALS, callees: FN_481_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_c5ec6cc14731, step: None, globals: FN_480_GLOBALS, callees: FN_480_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_550138d781ae, step: None, globals: FN_470_GLOBALS, callees: FN_470_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_e0792ca4bf5c, step: None, globals: FN_471_GLOBALS, callees: FN_471_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_7a0bb1700b63, step: None, globals: FN_76_GLOBALS, callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_d24a29c8e7ee_step), globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_79_GLOBALS, callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9_step), globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9_step), globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b45fc4e4813f, step: None, globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ec22f1389054, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_033b7dcab0ae, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_033b7dcab0ae_step), globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_31c22d459270, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3635f16485dc, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4d5ae129c8f0, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ca9846909cec, step: None, globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_5cd122db01d4, step: None, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_95a5585336de, step: None, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_6348be1f524a, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4fcb11c87883, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fdacc8c8597b, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_110_GLOBALS, callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_075d812c527c, step: None, globals: FN_111_GLOBALS, callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_112_GLOBALS, callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_113_GLOBALS, callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_67af27440d48, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_a5da11d16e5a, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_a5da11d16e5a_step), globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fd31424232ab, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f23483e9a19a, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c77d269a0534, step: None, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_12fe37f9b754, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_63317674d302, step: None, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8f1a9dd9742c, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e3d42f374098, step: None, globals: FN_145_GLOBALS, callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3bd03aaca2b7, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_3bd03aaca2b7_step), globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_863c3b5cc01b, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_863c3b5cc01b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8f0bc7227c55, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_8f0bc7227c55_step), globals: FN_148_GLOBALS, callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4bbcad764bb7, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_4bbcad764bb7_step), globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_5370dcb69599, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_5370dcb69599_step), globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_1b49964b581e, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3541d3f7f521, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b45a4dffbb10, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_17b3deb46881, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_358dc34d99d0, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f88786f70ec7, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_f88786f70ec7_step), globals: FN_156_GLOBALS, callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_49033e40bb0b, step: None, globals: FN_157_GLOBALS, callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_49033e40bb0b, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_49033e40bb0b, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b55aee4172f6, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_64c60db71a4c, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_64c60db71a4c_step), globals: FN_184_GLOBALS, callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c07b2f82863c, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f93825ff42f2, step: None, globals: FN_205_GLOBALS, callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ae768b44b40e, step: None, globals: FN_206_GLOBALS, callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_d12b908a9b2d, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c20fc0db162b, step: None, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c8e4616dfc06, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_789a9f36787d, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214_step), globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_eed5d39f6ecb, step: None, globals: FN_260_GLOBALS, callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ad234cae205c, step: None, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cd04fd23b282, step: None, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_be44db7a9a93, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_be44db7a9a93_step), globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_196f89d3dd73, step: None, globals: FN_273_GLOBALS, callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cd04fd23b282, step: None, globals: FN_274_GLOBALS, callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_723e0b27f8f5, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_e8d055c0121e, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_57207a815822, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ccb275b3bb84, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_ccb275b3bb84_step), globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1554ad3ca89f, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_85100e565779, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_80c729177f83, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_20b4cdc19f6f, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_20b4cdc19f6f_step), globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_c83ded29681a, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_c83ded29681a_step), globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a2017a5c5fb7, step: None, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_20f3c4af4e31, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_20f3c4af4e31_step), globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3895981f60b1, step: None, globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1d3724108190, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a4e2c2060e54, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_db47d4307cfd, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_986609c202b7, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_b60e117eea78, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_2573a552290a, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_fed7705fc428, step: None, globals: FN_371_GLOBALS, callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_43b52f547b0a, step: None, globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_c7ce7478b0d6, step: None, globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_7dc8332cc6f8, step: None, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_593499bb363d, step: None, globals: FN_393_GLOBALS, callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_2426c6d5a5e4, step: None, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_ab460377807f, step: Some(ctb_wasm_sub_85900_45292_3::ChunkFns::f_ab460377807f_step), globals: FN_396_GLOBALS, callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_e74f7f3d9d52, step: None, globals: FN_398_GLOBALS, callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_94ff7ac27c08, step: None, globals: FN_400_GLOBALS, callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_0dbfad11de06, step: None, globals: FN_402_GLOBALS, callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_aeba3fd55110, step: None, globals: FN_403_GLOBALS, callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_33b16f4c237f, step: None, globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_596d5afe3da8, step: None, globals: FN_428_GLOBALS, callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_6c6f1bce2029, step: None, globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_7ecd42fd9c64, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_7ecd42fd9c64_step), globals: FN_432_GLOBALS, callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_42d02082c55d, step: None, globals: FN_434_GLOBALS, callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_1dfd2d447d8d, step: None, globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_8bea8b51cb8f, step: None, globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_595cc7126a91, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_595cc7126a91_step), globals: FN_440_GLOBALS, callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_d07d096052e5, step: None, globals: FN_445_GLOBALS, callees: FN_445_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_0ec4f2485b17, step: None, globals: FN_446_GLOBALS, callees: FN_446_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_ba2c5fe48cac, step: Some(ctb_wasm_sub_85899_99792_19::ChunkFns::f_ba2c5fe48cac_step), globals: FN_447_GLOBALS, callees: FN_447_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_c27891288671, step: None, globals: FN_451_GLOBALS, callees: FN_451_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_f1839448b75b, step: None, globals: FN_462_GLOBALS, callees: FN_462_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_49913d791989, step: None, globals: FN_473_GLOBALS, callees: FN_473_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_70158aefedac, step: None, globals: FN_476_GLOBALS, callees: FN_476_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_a9ecdebc71f8, step: Some(ctb_wasm_sub_85899_99792_20::ChunkFns::f_a9ecdebc71f8_step), globals: FN_482_GLOBALS, callees: FN_482_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_a574a8f2a425, step: Some(ctb_wasm_sub_85899_99792_20::ChunkFns::f_a574a8f2a425_step), globals: FN_485_GLOBALS, callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_518_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_539_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_543_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_545_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_548_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_494cd64e3194, step: None, globals: FN_552_GLOBALS, callees: FN_552_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_adf501fd7ced, step: None, globals: FN_43_GLOBALS, callees: FN_43_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9ebdc246b26f, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_515_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_523_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_533_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_536_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_541_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3016506ff29e, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_c4e6272962c5, step: None, globals: FN_387_GLOBALS, callees: FN_387_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a2659f415753, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_a2659f415753_step), globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c80f0c9f4aff, step: None, globals: FN_257_GLOBALS, callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cfebf1ec7ebd, step: None, globals: FN_258_GLOBALS, callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_5ac996ab1fa8, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_680159fa23b5, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_4aefb03ad076, step: None, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_8be4e1075a4c, step: None, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_7a1f3fa8aa94, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_102ee4f69e71, step: None, globals: FN_430_GLOBALS, callees: FN_430_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a3499f2ce77e, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_531cb428cdfd, step: None, globals: FN_204_GLOBALS, callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9b294a19f372, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_adc042fd7a9b, step: None, globals: FN_227_GLOBALS, callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1a00fb871cc2, step: None, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_95806ac8c541, step: None, globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_8774169239dc, step: None, globals: FN_382_GLOBALS, callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_531b77a780a4, step: None, globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_398668cfc875, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_8a0556910ed5, step: None, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_055a1de2956b, step: None, globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_5f9e7ecaad6a, step: None, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_511_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_538_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_542_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8339532bc289, step: None, globals: FN_200_GLOBALS, callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_ce78b5ebbb4d, step: None, globals: FN_415_GLOBALS, callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7670c2866977, step: None, globals: FN_181_GLOBALS, callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_102946209b82, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_102946209b82_step), globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ec3bb393941c, step: None, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e25e2ffb3b90, step: None, globals: FN_195_GLOBALS, callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b392634b54c2, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_945503bfc797, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_62cc71966af2, step: None, globals: FN_199_GLOBALS, callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_0c8f0acb46f8, step: None, globals: FN_203_GLOBALS, callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_377b3c13c82c, step: None, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_619aebf7594c, step: None, globals: FN_238_GLOBALS, callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_06e18e3ee2ac, step: None, globals: FN_239_GLOBALS, callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_017d6f3795cb, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e1d508699f63, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7cbfb6bdd2ba, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_81d8dde14847, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_fad5457b19a7, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ce87a6d85163, step: None, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_19257c96bc35, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_349f57714ffe, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_349f57714ffe_step), globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_469e3b111217, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_dc8a69634de6, step: None, globals: FN_425_GLOBALS, callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_110cd55eaa7a, step: None, globals: FN_463_GLOBALS, callees: FN_463_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_21::ChunkFns::f_00a7a53dd99a, step: None, globals: FN_464_GLOBALS, callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_520_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_553_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45092_4::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_554_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_fec5bc7a2a95, step: None, globals: FN_192_GLOBALS, callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_50f50d9023b5, step: None, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_fea776ca3b0d, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_d3e02b5e41f1, step: None, globals: FN_381_GLOBALS, callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_558_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d5a37d12018f, step: None, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544_step), globals: FN_60_GLOBALS, callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_38165b4e9977, step: None, globals: FN_61_GLOBALS, callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab_step), globals: FN_63_GLOBALS, callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_167e5e154f26, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b3cea375d804, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_765986c3ab42, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_1b7182ea67f6, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_dfa72274294b, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8719118dd87a, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f033f11b6e28, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_63812f0c342e, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_73_GLOBALS, callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fa8f8ae09d49, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_fa8f8ae09d49_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_46cd4afef186, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_46cd4afef186_step), globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2f0187f188b1, step: None, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_1d52d09412ed, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_6a7120350e86, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bfebf3c39110, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_7a999835efd8, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0f40370ab253, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2d37d0151a4b, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_2d37d0151a4b_step), globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_64f6ae16f379, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_64f6ae16f379_step), globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8db473972ef2, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_8db473972ef2_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab_step), globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9f51cd0c4bd5, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f6747987ab99, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9eba63cf7ced, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_9eba63cf7ced_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b56c6eb9e6b2, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_b56c6eb9e6b2_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e_step), globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c679114596bc, step: None, globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9ed4d037da3c, step: None, globals: FN_144_GLOBALS, callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ed3f91e23729, step: None, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d5a37d12018f, step: None, globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3928a3ae449e, step: None, globals: FN_169_GLOBALS, callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9389bb02341d, step: None, globals: FN_170_GLOBALS, callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_167e5e154f26, step: None, globals: FN_171_GLOBALS, callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f221c7f1fbd1, step: None, globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3eeee9cae650, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_37e9724b6bc6, step: None, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_af6e6b4be306, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_755fd49ff3f8, step: None, globals: FN_176_GLOBALS, callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_acffd3f931d9, step: None, globals: FN_179_GLOBALS, callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_04c09b9e4e8d, step: None, globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e0dbb4c25749, step: None, globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ac402e1e40e9, step: None, globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a64c68dea688, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_76ccd768e6a4, step: None, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_11b79edcaba8, step: None, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b7d80c9b5096, step: None, globals: FN_198_GLOBALS, callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e3398a772713, step: None, globals: FN_201_GLOBALS, callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_202_GLOBALS, callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a522fb0a4946, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_66d5f181a7fb, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_1ddb1cd6581e, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_38cc5ece5d1a, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e0a265156abe, step: None, globals: FN_215_GLOBALS, callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_000ba57be2e5, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9a693e83c76f, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5392ce95bbc2, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dc0278cf9327, step: None, globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b628ba0d8a8a, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_b628ba0d8a8a_step), globals: FN_225_GLOBALS, callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f26a1a69752e, step: None, globals: FN_226_GLOBALS, callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9ff16aba9fb7, step: None, globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_05ca1b50312b, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_05ca1b50312b_step), globals: FN_229_GLOBALS, callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bfcb5566f397, step: None, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_110dbc0ca747, step: None, globals: FN_231_GLOBALS, callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_192b42f39b91, step: None, globals: FN_232_GLOBALS, callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_3951301054cf, step: None, globals: FN_233_GLOBALS, callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_57cef4532dcc, step: None, globals: FN_234_GLOBALS, callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_1edc2f5fef64, step: None, globals: FN_235_GLOBALS, callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9d83e1a2f3b9, step: None, globals: FN_236_GLOBALS, callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f55db4d3b2ec, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_f55db4d3b2ec_step), globals: FN_237_GLOBALS, callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8ab902086435, step: None, globals: FN_240_GLOBALS, callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ed57a825b057, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_ed57a825b057_step), globals: FN_241_GLOBALS, callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bed4f4528c3a, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_bed4f4528c3a_step), globals: FN_242_GLOBALS, callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_923b22a31195, step: None, globals: FN_243_GLOBALS, callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_244_GLOBALS, callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c6d7c5850211, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_c6d7c5850211_step), globals: FN_245_GLOBALS, callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a9f78c6a20d1, step: None, globals: FN_246_GLOBALS, callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_247_GLOBALS, callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_134bec651ac3, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_134bec651ac3_step), globals: FN_248_GLOBALS, callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_587b8ce74919, step: None, globals: FN_249_GLOBALS, callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dc0278cf9327, step: None, globals: FN_250_GLOBALS, callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dc0278cf9327, step: None, globals: FN_251_GLOBALS, callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_2045b80cdba1, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1_step), globals: FN_254_GLOBALS, callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1_step), globals: FN_255_GLOBALS, callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_87ade5bad1e2, step: None, globals: FN_256_GLOBALS, callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b3696505904c, step: None, globals: FN_259_GLOBALS, callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e23bb380a6b7, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7a91a463d4c6, step: None, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c1d1f3f34f9d, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_c1d1f3f34f9d_step), globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_96fd90c2bc60, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_96fd90c2bc60_step), globals: FN_275_GLOBALS, callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e1088f2ddcca, step: None, globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_6678894ce4fa, step: None, globals: FN_277_GLOBALS, callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_73eb0b7207e9, step: None, globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_80b25052220f, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_862adaffa1c9, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b1265c32abce, step: None, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_43dd4f85d9e8, step: None, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_43dd4f85d9e8, step: None, globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_653f8e493d5c, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_84700a2e8e7e, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_0e34c06ad983, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_4858055100c5, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_399385d8d0fa, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68_step), globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_0dc3c92ff30b, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_0dc3c92ff30b_step), globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_6e9059c74f72, step: None, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cb53c4e13ed7, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be_step), globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_31c2cbc63095, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f35996dc8d69, step: None, globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_d9c9f8270b7d, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7ccdac51fdbd, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_11babef33697, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8922d2ed74d2, step: None, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adaf81fef6c, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8fd9aa5e91eb, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_51b8db2f2f52, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_3706e44a46e0, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_b8c3f8cf5aeb, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_afc1854f69c7, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ddf1989c87d3, step: None, globals: FN_340_GLOBALS, callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_09ed45fe95a6, step: None, globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_b72fac9e6c53, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_7b7ae0943e02, step: None, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_bf21c54646c8, step: None, globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a0eca323df9a, step: None, globals: FN_375_GLOBALS, callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_67ddf05de27f, step: None, globals: FN_386_GLOBALS, callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_573be3cb8ece, step: None, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_24eee3bd3033, step: None, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_2ba8964dd740, step: None, globals: FN_392_GLOBALS, callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_5cad587b1494, step: None, globals: FN_399_GLOBALS, callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_7adad165e250, step: None, globals: FN_401_GLOBALS, callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_13ecf901dd51, step: None, globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_e3a9a504bbe9, step: None, globals: FN_412_GLOBALS, callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_b51f009593b6, step: None, globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_db945305a864, step: None, globals: FN_418_GLOBALS, callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_71a779177ee5, step: None, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_74c4ec35a5be, step: None, globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_fa41448e046f, step: None, globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_ff5c78dfbcb4, step: None, globals: FN_433_GLOBALS, callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_cc20ba712f06, step: None, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_5e1fdf1672b9, step: None, globals: FN_436_GLOBALS, callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_ea8c01f38f2c, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_4fb247896a6d, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_4fb247896a6d_step), globals: FN_442_GLOBALS, callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_d3e512c8792b, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_d3e512c8792b_step), globals: FN_443_GLOBALS, callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_98dcca149274, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_98dcca149274_step), globals: FN_444_GLOBALS, callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_c3eda34473ba, step: None, globals: FN_448_GLOBALS, callees: FN_448_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_87c198a9c8f7, step: None, globals: FN_449_GLOBALS, callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_21::ChunkFns::f_b0ec26476f24, step: None, globals: FN_457_GLOBALS, callees: FN_457_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_4531f2a49365, step: None, globals: FN_460_GLOBALS, callees: FN_460_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_21::ChunkFns::f_edead982aa08, step: None, globals: FN_477_GLOBALS, callees: FN_477_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_4484e7643202, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_4484e7643202_step), globals: FN_486_GLOBALS, callees: FN_486_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_074b80a60f8b, step: None, globals: FN_487_GLOBALS, callees: FN_487_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_0718394f7069, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_0718394f7069_step), globals: FN_488_GLOBALS, callees: FN_488_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_546_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_75730cc396b6, step: None, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ca43eec73f7b, step: None, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8012871997f5, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dada9c9b0c26, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f610a02547cc, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_0714c6d49273, step: None, globals: FN_409_GLOBALS, callees: FN_409_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_2_GLOBALS, callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b114806432b8, step: None, globals: FN_21_GLOBALS, callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_560_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_3_GLOBALS, callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f49caf54cdeb, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_89fe9b71c539, step: None, globals: FN_62_GLOBALS, callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d8fbbc8ebc77, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_beebc4230884, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_beebc4230884_step), globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_10e9bfddc6ea, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_10e9bfddc6ea_step), globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_489_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_512_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_532_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_557_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a706929eb508, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ab4ad25cd8b8, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_86c19fc6619d, step: None, globals: FN_483_GLOBALS, callees: FN_483_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_563_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4feb50368978, step: None, globals: FN_1_GLOBALS, callees: FN_1_CALLEES },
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
    (1116720u128, [0xc6, 0xe1, 0x7a, 0xfa, 0x45, 0x9a, 0xa5, 0x47, 0x26, 0x85, 0xfb, 0x22, 0x4e, 0x38, 0xae, 0x0b, 0x44, 0x95, 0x3f, 0xc7, 0x34, 0xf7, 0x77, 0xe7, 0x8a, 0x1b, 0x13, 0xa4, 0x36, 0x91, 0xae, 0x91]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590045956",
    accounting_version: 2u32,
    wasm_sha256: [0x03, 0xc1, 0xa3, 0x6e, 0x70, 0xd5, 0x25, 0xf8, 0x30, 0x6c, 0x7f, 0x02, 0x4a, 0x3f, 0x8e, 0x18, 0xd3, 0xa9, 0xac, 0x04, 0xa5, 0x65, 0xdf, 0x07, 0x13, 0x90, 0x80, 0x41, 0x2b, 0xbd, 0x76, 0xaf],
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
    let g1097: i32 = 256i32;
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
    vm.heap_ptr = g1097;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39, g40, g41, g42, g43, g44, g45, g46, g47, g48, g49, g50, g51, g52, g53, g54, g55, g56, g57, g58, g59, g60, g61, g62, g63, g64, g65, g66, g67, g68, g69, g70, g71, g72, g73, g74, g75, g76, g77, g78, g79, g80, g81, g82, g83, g84, g85, g86, g87, g88, g89, g90, g91, g92, g93, g94, g95, g96, g97, g98, g99, g100, g101, g102, g103, g104, g105, g106, g107, g108, g109, g110, g111, g112, g113, g114, g115, g116, g117, g118, g119, g120, g121, g122, g123, g124, g125, g126, g127, g128, g129, g130, g131, g132, g133, g134, g135, g136, g137, g138, g139, g140, g141, g142, g143, g144, g145, g146, g147, g148, g149, g150, g151, g152, g153, g154, g155, g156, g157, g158, g159, g160, g161, g162, g163, g164, g165, g166, g167, g168, g169, g170, g171, g172, g173, g174, g175, g176, g177, g178, g179, g180, g181, g182, g183, g184, g185, g186, g187, g188, g189, g190, g191, g192, g193, g194, g195, g196, g197, g198, g199, g200, g201, g202, g203, g204, g205, g206, g207, g208, g209, g210, g211, g212, g213, g214, g215, g216, g217, g218, g219, g220, g221, g222, g223, g224, g225, g226, g227, g228, g229, g230, g231, g232, g233, g234, g235, g236, g237, g238, g239, g240, g241, g242, g243, g244, g245, g246, g247, g248, g249, g250, g251, g252, g253, g254, g255, g256, g257, g258, g259, g260, g261, g262, g263, g264, g265, g266, g267, g268, g269, g270, g271, g272, g273, g274, g275, g276, g277, g278, g279, g280, g281, g282, g283, g284, g285, g286, g287, g288, g289, g290, g291, g292, g293, g294, g295, g296, g297, g298, g299, g300, g301, g302, g303, g304, g305, g306, g307, g308, g309, g310, g311, g312, g313, g314, g315, g316, g317, g318, g319, g320, g321, g322, g323, g324, g325, g326, g327, g328, g329, g330, g331, g332, g333, g334, g335, g336, g337, g338, g339, g340, g341, g342, g343, g344, g345, g346, g347, g348, g349, g350, g351, g352, g353, g354, g355, g356, g357, g358, g359, g360, g361, g362, g363, g364, g365, g366, g367, g368, g369, g370, g371, g372, g373, g374, g375, g376, g377, g378, g379, g380, g381, g382, g383, g384, g385, g386, g387, g388, g389, g390, g391, g392, g393, g394, g395, g396, g397, g398, g399, g400, g401, g402, g403, g404, g405, g406, g407, g408, g409, g410, g411, g412, g413, g414, g415, g416, g417, g418, g419, g420, g421, g422, g423, g424, g425, g426, g427, g428, g429, g430, g431, g432, g433, g434, g435, g436, g437, g438, g439, g440, g441, g442, g443, g444, g445, g446, g447, g448, g449, g450, g451, g452, g453, g454, g455, g456, g457, g458, g459, g460, g461, g462, g463, g464, g465, g466, g467, g468, g469, g470, g471, g472, g473, g474, g475, g476, g477, g478, g479, g480, g481, g482, g483, g484, g485, g486, g487, g488, g489, g490, g491, g492, g493, g494, g495, g496, g497, g498, g499, g500, g501, g502, g503, g504, g505, g506, g507, g508, g509, g510, g511, g512, g513, g514, g515, g516, g517, g518, g519, g520, g521, g522, g523, g524, g525, g526, g527, g528, g529, g530, g531, g532, g533, g534, g535, g536, g537, g538, g539, g540, g541, g542, g543, g544, g545, g546, g547, g548, g549, g550, g551, g552, g553, g554, g555, g556, g557, g558, g559, g560, g561, g562, g563, g564, g565, g566, g567, g568, g569, g570, g571, g572, g573, g574, g575, g576, g577, g578, g579, g580, g581, g582, g583, g584, g585, g586, g587, g588, g589, g590, g591, g592, g593, g594, g595, g596, g597, g598, g599, g600, g601, g602, g603, g604, g605, g606, g607, g608, g609, g610, g611, g612, g613, g614, g615, g616, g617, g618, g619, g620, g621, g622, g623, g624, g625, g626, g627, g628, g629, g630, g631, g632, g633, g634, g635, g636, g637, g638, g639, g640, g641, g642, g643, g644, g645, g646, g647, g648, g649, g650, g651, g652, g653, g654, g655, g656, g657, g658, g659, g660, g661, g662, g663, g664, g665, g666, g667, g668, g669, g670, g671, g672, g673, g674, g675, g676, g677, g678, g679, g680, g681, g682, g683, g684, g685, g686, g687, g688, g689, g690, g691, g692, g693, g694, g695, g696, g697, g698, g699, g700, g701, g702, g703, g704, g705, g706, g707, g708, g709, g710, g711, g712, g713, g714, g715, g716, g717, g718, g719, g720, g721, g722, g723, g724, g725, g726, g727, g728, g729, g730, g731, g732, g733, g734, g735, g736, g737, g738, g739, g740, g741, g742, g743, g744, g745, g746, g747, g748, g749, g750, g751, g752, g753, g754, g755, g756, g757, g758, g759, g760, g761, g762, g763, g764, g765, g766, g767, g768, g769, g770, g771, g772, g773, g774, g775, g776, g777, g778, g779, g780, g781, g782, g783, g784, g785, g786, g787, g788, g789, g790, g791, g792, g793, g794, g795, g796, g797, g798, g799, g800, g801, g802, g803, g804, g805, g806, g807, g808, g809, g810, g811, g812, g813, g814, g815, g816, g817, g818, g819, g820, g821, g822, g823, g824, g825, g826, g827, g828, g829, g830, g831, g832, g833, g834, g835, g836, g837, g838, g839, g840, g841, g842, g843, g844, g845, g846, g847, g848, g849, g850, g851, g852, g853, g854, g855, g856, g857, g858, g859, g860, g861, g862, g863, g864, g865, g866, g867, g868, g869, g870, g871, g872, g873, g874, g875, g876, g877, g878, g879, g880, g881, g882, g883, g884, g885, g886, g887, g888, g889, g890, g891, g892, g893, g894, g895, g896, g897, g898, g899, g900, g901, g902, g903, g904, g905, g906, g907, g908, g909, g910, g911, g912, g913, g914, g915, g916, g917, g918, g919, g920, g921, g922, g923, g924, g925, g926, g927, g928, g929, g930, g931, g932, g933, g934, g935, g936, g937, g938, g939, g940, g941, g942, g943, g944, g945, g946, g947, g948, g949, g950, g951, g952, g953, g954, g955, g956, g957, g958, g959, g960, g961, g962, g963, g964, g965, g966, g967, g968, g969, g970, g971, g972, g973, g974, g975, g976, g977, g978, g979, g980, g981, g982, g983, g984, g985, g986, g987, g988, g989, g990, g991, g992, g993, g994, g995, g996, g997, g998, g999, g1000, g1001, g1002, g1003, g1004, g1005, g1006, g1007, g1008, g1009, g1010, g1011, g1012, g1013, g1014, g1015, g1016, g1017, g1018, g1019, g1020, g1021, g1022, g1023, g1024, g1025, g1026, g1027, g1028, g1029, g1030, g1031, g1032, g1033, g1034, g1035, g1036, g1037, g1038, g1039, g1040, g1041, g1042, g1043, g1044, g1045, g1046, g1047, g1048, g1049, g1050, g1051, g1052, g1053, g1054, g1055, g1056, g1057, g1058, g1059, g1060, g1061, g1062, g1063, g1064, g1065, g1066, g1067, g1068, g1069, g1070, g1071, g1072, g1073, g1074, g1075, g1076, g1077, g1078, g1079, g1080, g1081, g1082, g1083, g1084, g1085, g1086, g1087, g1088, g1089, g1090, g1091, g1092, g1093, g1094, g1095, g1096];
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
            "__c_393" => self.vm.globals_i32.get(397usize).copied(),
            "__c_394" => self.vm.globals_i32.get(398usize).copied(),
            "__c_395" => self.vm.globals_i32.get(399usize).copied(),
            "__c_396" => self.vm.globals_i32.get(400usize).copied(),
            "__c_397" => self.vm.globals_i32.get(401usize).copied(),
            "__c_398" => self.vm.globals_i32.get(402usize).copied(),
            "__c_399" => self.vm.globals_i32.get(403usize).copied(),
            "__c_400" => self.vm.globals_i32.get(404usize).copied(),
            "__c_401" => self.vm.globals_i32.get(405usize).copied(),
            "__c_402" => self.vm.globals_i32.get(406usize).copied(),
            "__c_403" => self.vm.globals_i32.get(407usize).copied(),
            "__c_404" => self.vm.globals_i32.get(408usize).copied(),
            "__c_405" => self.vm.globals_i32.get(409usize).copied(),
            "__c_406" => self.vm.globals_i32.get(410usize).copied(),
            "__c_407" => self.vm.globals_i32.get(411usize).copied(),
            "__c_408" => self.vm.globals_i32.get(412usize).copied(),
            "__c_409" => self.vm.globals_i32.get(413usize).copied(),
            "__c_410" => self.vm.globals_i32.get(414usize).copied(),
            "__c_411" => self.vm.globals_i32.get(415usize).copied(),
            "__c_412" => self.vm.globals_i32.get(416usize).copied(),
            "__c_413" => self.vm.globals_i32.get(417usize).copied(),
            "__c_414" => self.vm.globals_i32.get(418usize).copied(),
            "__c_415" => self.vm.globals_i32.get(419usize).copied(),
            "__c_416" => self.vm.globals_i32.get(420usize).copied(),
            "__c_417" => self.vm.globals_i32.get(421usize).copied(),
            "__c_418" => self.vm.globals_i32.get(422usize).copied(),
            "__c_419" => self.vm.globals_i32.get(423usize).copied(),
            "__c_420" => self.vm.globals_i32.get(424usize).copied(),
            "__c_421" => self.vm.globals_i32.get(425usize).copied(),
            "__c_422" => self.vm.globals_i32.get(426usize).copied(),
            "__c_423" => self.vm.globals_i32.get(427usize).copied(),
            "__c_424" => self.vm.globals_i32.get(428usize).copied(),
            "__c_425" => self.vm.globals_i32.get(429usize).copied(),
            "__c_426" => self.vm.globals_i32.get(430usize).copied(),
            "__c_427" => self.vm.globals_i32.get(431usize).copied(),
            "__c_428" => self.vm.globals_i32.get(432usize).copied(),
            "__c_429" => self.vm.globals_i32.get(433usize).copied(),
            "__c_430" => self.vm.globals_i32.get(434usize).copied(),
            "__c_431" => self.vm.globals_i32.get(435usize).copied(),
            "__c_432" => self.vm.globals_i32.get(436usize).copied(),
            "__c_433" => self.vm.globals_i32.get(437usize).copied(),
            "__c_434" => self.vm.globals_i32.get(438usize).copied(),
            "__c_435" => self.vm.globals_i32.get(439usize).copied(),
            "__c_436" => self.vm.globals_i32.get(440usize).copied(),
            "__c_437" => self.vm.globals_i32.get(441usize).copied(),
            "__c_438" => self.vm.globals_i32.get(442usize).copied(),
            "__c_439" => self.vm.globals_i32.get(443usize).copied(),
            "__c_440" => self.vm.globals_i32.get(444usize).copied(),
            "__c_441" => self.vm.globals_i32.get(445usize).copied(),
            "__c_442" => self.vm.globals_i32.get(446usize).copied(),
            "__c_443" => self.vm.globals_i32.get(447usize).copied(),
            "__c_444" => self.vm.globals_i32.get(448usize).copied(),
            "__c_445" => self.vm.globals_i32.get(449usize).copied(),
            "__c_446" => self.vm.globals_i32.get(450usize).copied(),
            "__c_447" => self.vm.globals_i32.get(451usize).copied(),
            "__c_448" => self.vm.globals_i32.get(452usize).copied(),
            "__c_449" => self.vm.globals_i32.get(453usize).copied(),
            "__c_450" => self.vm.globals_i32.get(454usize).copied(),
            "__c_451" => self.vm.globals_i32.get(455usize).copied(),
            "__c_452" => self.vm.globals_i32.get(456usize).copied(),
            "__c_453" => self.vm.globals_i32.get(457usize).copied(),
            "__c_454" => self.vm.globals_i32.get(458usize).copied(),
            "__c_455" => self.vm.globals_i32.get(459usize).copied(),
            "__c_456" => self.vm.globals_i32.get(460usize).copied(),
            "__c_457" => self.vm.globals_i32.get(461usize).copied(),
            "__c_458" => self.vm.globals_i32.get(462usize).copied(),
            "__c_459" => self.vm.globals_i32.get(463usize).copied(),
            "__c_460" => self.vm.globals_i32.get(464usize).copied(),
            "__c_461" => self.vm.globals_i32.get(465usize).copied(),
            "__c_462" => self.vm.globals_i32.get(466usize).copied(),
            "__c_463" => self.vm.globals_i32.get(467usize).copied(),
            "__c_464" => self.vm.globals_i32.get(468usize).copied(),
            "__c_465" => self.vm.globals_i32.get(469usize).copied(),
            "__c_466" => self.vm.globals_i32.get(470usize).copied(),
            "__c_467" => self.vm.globals_i32.get(471usize).copied(),
            "__c_468" => self.vm.globals_i32.get(472usize).copied(),
            "__c_469" => self.vm.globals_i32.get(473usize).copied(),
            "__c_470" => self.vm.globals_i32.get(474usize).copied(),
            "__c_471" => self.vm.globals_i32.get(475usize).copied(),
            "__c_472" => self.vm.globals_i32.get(476usize).copied(),
            "__c_473" => self.vm.globals_i32.get(477usize).copied(),
            "__c_474" => self.vm.globals_i32.get(478usize).copied(),
            "__c_475" => self.vm.globals_i32.get(479usize).copied(),
            "__c_476" => self.vm.globals_i32.get(480usize).copied(),
            "__c_477" => self.vm.globals_i32.get(481usize).copied(),
            "__c_478" => self.vm.globals_i32.get(482usize).copied(),
            "__c_479" => self.vm.globals_i32.get(483usize).copied(),
            "__c_480" => self.vm.globals_i32.get(484usize).copied(),
            "__c_481" => self.vm.globals_i32.get(485usize).copied(),
            "__c_482" => self.vm.globals_i32.get(486usize).copied(),
            "__c_483" => self.vm.globals_i32.get(487usize).copied(),
            "__c_484" => self.vm.globals_i32.get(488usize).copied(),
            "__c_485" => self.vm.globals_i32.get(489usize).copied(),
            "__c_486" => self.vm.globals_i32.get(490usize).copied(),
            "__c_487" => self.vm.globals_i32.get(491usize).copied(),
            "__c_488" => self.vm.globals_i32.get(492usize).copied(),
            "__c_489" => self.vm.globals_i32.get(493usize).copied(),
            "__c_490" => self.vm.globals_i32.get(494usize).copied(),
            "__c_491" => self.vm.globals_i32.get(495usize).copied(),
            "__c_492" => self.vm.globals_i32.get(496usize).copied(),
            "__c_493" => self.vm.globals_i32.get(497usize).copied(),
            "__c_494" => self.vm.globals_i32.get(498usize).copied(),
            "__c_495" => self.vm.globals_i32.get(499usize).copied(),
            "__c_496" => self.vm.globals_i32.get(500usize).copied(),
            "__c_497" => self.vm.globals_i32.get(501usize).copied(),
            "__c_498" => self.vm.globals_i32.get(502usize).copied(),
            "__c_499" => self.vm.globals_i32.get(503usize).copied(),
            "__c_500" => self.vm.globals_i32.get(504usize).copied(),
            "__c_501" => self.vm.globals_i32.get(505usize).copied(),
            "__c_502" => self.vm.globals_i32.get(506usize).copied(),
            "__c_503" => self.vm.globals_i32.get(507usize).copied(),
            "__c_504" => self.vm.globals_i32.get(508usize).copied(),
            "__c_505" => self.vm.globals_i32.get(509usize).copied(),
            "__c_506" => self.vm.globals_i32.get(510usize).copied(),
            "__c_507" => self.vm.globals_i32.get(511usize).copied(),
            "__c_508" => self.vm.globals_i32.get(512usize).copied(),
            "__c_509" => self.vm.globals_i32.get(513usize).copied(),
            "__c_510" => self.vm.globals_i32.get(514usize).copied(),
            "__c_511" => self.vm.globals_i32.get(515usize).copied(),
            "__c_512" => self.vm.globals_i32.get(516usize).copied(),
            "__c_513" => self.vm.globals_i32.get(517usize).copied(),
            "__c_514" => self.vm.globals_i32.get(518usize).copied(),
            "__c_515" => self.vm.globals_i32.get(519usize).copied(),
            "__c_516" => self.vm.globals_i32.get(520usize).copied(),
            "__c_517" => self.vm.globals_i32.get(521usize).copied(),
            "__c_518" => self.vm.globals_i32.get(522usize).copied(),
            "__c_519" => self.vm.globals_i32.get(523usize).copied(),
            "__c_520" => self.vm.globals_i32.get(524usize).copied(),
            "__c_521" => self.vm.globals_i32.get(525usize).copied(),
            "__c_522" => self.vm.globals_i32.get(526usize).copied(),
            "__c_523" => self.vm.globals_i32.get(527usize).copied(),
            "__c_524" => self.vm.globals_i32.get(528usize).copied(),
            "__c_525" => self.vm.globals_i32.get(529usize).copied(),
            "__c_526" => self.vm.globals_i32.get(530usize).copied(),
            "__c_527" => self.vm.globals_i32.get(531usize).copied(),
            "__c_528" => self.vm.globals_i32.get(532usize).copied(),
            "__c_529" => self.vm.globals_i32.get(533usize).copied(),
            "__c_530" => self.vm.globals_i32.get(534usize).copied(),
            "__c_531" => self.vm.globals_i32.get(535usize).copied(),
            "__c_532" => self.vm.globals_i32.get(536usize).copied(),
            "__c_533" => self.vm.globals_i32.get(537usize).copied(),
            "__c_534" => self.vm.globals_i32.get(538usize).copied(),
            "__c_535" => self.vm.globals_i32.get(539usize).copied(),
            "__c_536" => self.vm.globals_i32.get(540usize).copied(),
            "__c_537" => self.vm.globals_i32.get(541usize).copied(),
            "__c_538" => self.vm.globals_i32.get(542usize).copied(),
            "__c_539" => self.vm.globals_i32.get(543usize).copied(),
            "__c_540" => self.vm.globals_i32.get(544usize).copied(),
            "__c_541" => self.vm.globals_i32.get(545usize).copied(),
            "__c_542" => self.vm.globals_i32.get(546usize).copied(),
            "__c_543" => self.vm.globals_i32.get(547usize).copied(),
            "__c_544" => self.vm.globals_i32.get(548usize).copied(),
            "__c_545" => self.vm.globals_i32.get(549usize).copied(),
            "__c_546" => self.vm.globals_i32.get(550usize).copied(),
            "__c_547" => self.vm.globals_i32.get(551usize).copied(),
            "__c_548" => self.vm.globals_i32.get(552usize).copied(),
            "__c_549" => self.vm.globals_i32.get(553usize).copied(),
            "__c_550" => self.vm.globals_i32.get(554usize).copied(),
            "__c_551" => self.vm.globals_i32.get(555usize).copied(),
            "__c_552" => self.vm.globals_i32.get(556usize).copied(),
            "__c_553" => self.vm.globals_i32.get(557usize).copied(),
            "__c_554" => self.vm.globals_i32.get(558usize).copied(),
            "__c_555" => self.vm.globals_i32.get(559usize).copied(),
            "__c_556" => self.vm.globals_i32.get(560usize).copied(),
            "__c_557" => self.vm.globals_i32.get(561usize).copied(),
            "__c_558" => self.vm.globals_i32.get(562usize).copied(),
            "__c_559" => self.vm.globals_i32.get(563usize).copied(),
            "__c_560" => self.vm.globals_i32.get(564usize).copied(),
            "__c_561" => self.vm.globals_i32.get(565usize).copied(),
            "__c_562" => self.vm.globals_i32.get(566usize).copied(),
            "__c_563" => self.vm.globals_i32.get(567usize).copied(),
            "__c_564" => self.vm.globals_i32.get(568usize).copied(),
            "__c_565" => self.vm.globals_i32.get(569usize).copied(),
            "__c_566" => self.vm.globals_i32.get(570usize).copied(),
            "__c_567" => self.vm.globals_i32.get(571usize).copied(),
            "__c_568" => self.vm.globals_i32.get(572usize).copied(),
            "__c_569" => self.vm.globals_i32.get(573usize).copied(),
            "__c_570" => self.vm.globals_i32.get(574usize).copied(),
            "__c_571" => self.vm.globals_i32.get(575usize).copied(),
            "__c_572" => self.vm.globals_i32.get(576usize).copied(),
            "__c_573" => self.vm.globals_i32.get(577usize).copied(),
            "__c_574" => self.vm.globals_i32.get(578usize).copied(),
            "__c_575" => self.vm.globals_i32.get(579usize).copied(),
            "__c_576" => self.vm.globals_i32.get(580usize).copied(),
            "__c_577" => self.vm.globals_i32.get(581usize).copied(),
            "__c_578" => self.vm.globals_i32.get(582usize).copied(),
            "__c_579" => self.vm.globals_i32.get(583usize).copied(),
            "__c_580" => self.vm.globals_i32.get(584usize).copied(),
            "__c_581" => self.vm.globals_i32.get(585usize).copied(),
            "__c_582" => self.vm.globals_i32.get(586usize).copied(),
            "__c_583" => self.vm.globals_i32.get(587usize).copied(),
            "__c_584" => self.vm.globals_i32.get(588usize).copied(),
            "__c_585" => self.vm.globals_i32.get(589usize).copied(),
            "__c_586" => self.vm.globals_i32.get(590usize).copied(),
            "__c_587" => self.vm.globals_i32.get(591usize).copied(),
            "__c_588" => self.vm.globals_i32.get(592usize).copied(),
            "__c_589" => self.vm.globals_i32.get(593usize).copied(),
            "__c_590" => self.vm.globals_i32.get(594usize).copied(),
            "__c_591" => self.vm.globals_i32.get(595usize).copied(),
            "__c_592" => self.vm.globals_i32.get(596usize).copied(),
            "__c_593" => self.vm.globals_i32.get(597usize).copied(),
            "__c_594" => self.vm.globals_i32.get(598usize).copied(),
            "__c_595" => self.vm.globals_i32.get(599usize).copied(),
            "__c_596" => self.vm.globals_i32.get(600usize).copied(),
            "__c_597" => self.vm.globals_i32.get(601usize).copied(),
            "__c_598" => self.vm.globals_i32.get(602usize).copied(),
            "__c_599" => self.vm.globals_i32.get(603usize).copied(),
            "__c_600" => self.vm.globals_i32.get(604usize).copied(),
            "__c_601" => self.vm.globals_i32.get(605usize).copied(),
            "__c_602" => self.vm.globals_i32.get(606usize).copied(),
            "__c_603" => self.vm.globals_i32.get(607usize).copied(),
            "__c_604" => self.vm.globals_i32.get(608usize).copied(),
            "__c_605" => self.vm.globals_i32.get(609usize).copied(),
            "__c_606" => self.vm.globals_i32.get(610usize).copied(),
            "__c_607" => self.vm.globals_i32.get(611usize).copied(),
            "__c_608" => self.vm.globals_i32.get(612usize).copied(),
            "__c_609" => self.vm.globals_i32.get(613usize).copied(),
            "__c_610" => self.vm.globals_i32.get(614usize).copied(),
            "__c_611" => self.vm.globals_i32.get(615usize).copied(),
            "__c_612" => self.vm.globals_i32.get(616usize).copied(),
            "__c_613" => self.vm.globals_i32.get(617usize).copied(),
            "__c_614" => self.vm.globals_i32.get(618usize).copied(),
            "__c_615" => self.vm.globals_i32.get(619usize).copied(),
            "__c_616" => self.vm.globals_i32.get(620usize).copied(),
            "__c_617" => self.vm.globals_i32.get(621usize).copied(),
            "__c_618" => self.vm.globals_i32.get(622usize).copied(),
            "__c_619" => self.vm.globals_i32.get(623usize).copied(),
            "__c_620" => self.vm.globals_i32.get(624usize).copied(),
            "__c_621" => self.vm.globals_i32.get(625usize).copied(),
            "__c_622" => self.vm.globals_i32.get(626usize).copied(),
            "__c_623" => self.vm.globals_i32.get(627usize).copied(),
            "__c_624" => self.vm.globals_i32.get(628usize).copied(),
            "__c_625" => self.vm.globals_i32.get(629usize).copied(),
            "__c_626" => self.vm.globals_i32.get(630usize).copied(),
            "__c_627" => self.vm.globals_i32.get(631usize).copied(),
            "__c_628" => self.vm.globals_i32.get(632usize).copied(),
            "__c_629" => self.vm.globals_i32.get(633usize).copied(),
            "__c_630" => self.vm.globals_i32.get(634usize).copied(),
            "__c_631" => self.vm.globals_i32.get(635usize).copied(),
            "__c_632" => self.vm.globals_i32.get(636usize).copied(),
            "__c_633" => self.vm.globals_i32.get(637usize).copied(),
            "__c_634" => self.vm.globals_i32.get(638usize).copied(),
            "__c_635" => self.vm.globals_i32.get(639usize).copied(),
            "__c_636" => self.vm.globals_i32.get(640usize).copied(),
            "__c_637" => self.vm.globals_i32.get(641usize).copied(),
            "__c_638" => self.vm.globals_i32.get(642usize).copied(),
            "__c_639" => self.vm.globals_i32.get(643usize).copied(),
            "__c_640" => self.vm.globals_i32.get(644usize).copied(),
            "__c_641" => self.vm.globals_i32.get(645usize).copied(),
            "__c_642" => self.vm.globals_i32.get(646usize).copied(),
            "__c_643" => self.vm.globals_i32.get(647usize).copied(),
            "__c_644" => self.vm.globals_i32.get(648usize).copied(),
            "__c_645" => self.vm.globals_i32.get(649usize).copied(),
            "__c_646" => self.vm.globals_i32.get(650usize).copied(),
            "__c_647" => self.vm.globals_i32.get(651usize).copied(),
            "__c_648" => self.vm.globals_i32.get(652usize).copied(),
            "__c_649" => self.vm.globals_i32.get(653usize).copied(),
            "__c_650" => self.vm.globals_i32.get(654usize).copied(),
            "__c_651" => self.vm.globals_i32.get(655usize).copied(),
            "__c_652" => self.vm.globals_i32.get(656usize).copied(),
            "__c_653" => self.vm.globals_i32.get(657usize).copied(),
            "__c_654" => self.vm.globals_i32.get(658usize).copied(),
            "__c_655" => self.vm.globals_i32.get(659usize).copied(),
            "__c_656" => self.vm.globals_i32.get(660usize).copied(),
            "__c_657" => self.vm.globals_i32.get(661usize).copied(),
            "__c_658" => self.vm.globals_i32.get(662usize).copied(),
            "__c_659" => self.vm.globals_i32.get(663usize).copied(),
            "__c_660" => self.vm.globals_i32.get(664usize).copied(),
            "__c_661" => self.vm.globals_i32.get(665usize).copied(),
            "__c_662" => self.vm.globals_i32.get(666usize).copied(),
            "__c_663" => self.vm.globals_i32.get(667usize).copied(),
            "__c_664" => self.vm.globals_i32.get(668usize).copied(),
            "__c_665" => self.vm.globals_i32.get(669usize).copied(),
            "__c_666" => self.vm.globals_i32.get(670usize).copied(),
            "__c_667" => self.vm.globals_i32.get(671usize).copied(),
            "__c_668" => self.vm.globals_i32.get(672usize).copied(),
            "__c_669" => self.vm.globals_i32.get(673usize).copied(),
            "__c_670" => self.vm.globals_i32.get(674usize).copied(),
            "__c_671" => self.vm.globals_i32.get(675usize).copied(),
            "__c_672" => self.vm.globals_i32.get(676usize).copied(),
            "__c_673" => self.vm.globals_i32.get(677usize).copied(),
            "__c_674" => self.vm.globals_i32.get(678usize).copied(),
            "__c_675" => self.vm.globals_i32.get(679usize).copied(),
            "__c_676" => self.vm.globals_i32.get(680usize).copied(),
            "__c_677" => self.vm.globals_i32.get(681usize).copied(),
            "__c_678" => self.vm.globals_i32.get(682usize).copied(),
            "__c_679" => self.vm.globals_i32.get(683usize).copied(),
            "__c_680" => self.vm.globals_i32.get(684usize).copied(),
            "__c_681" => self.vm.globals_i32.get(685usize).copied(),
            "__c_682" => self.vm.globals_i32.get(686usize).copied(),
            "__c_683" => self.vm.globals_i32.get(687usize).copied(),
            "__c_684" => self.vm.globals_i32.get(688usize).copied(),
            "__c_685" => self.vm.globals_i32.get(689usize).copied(),
            "__c_686" => self.vm.globals_i32.get(690usize).copied(),
            "__c_687" => self.vm.globals_i32.get(691usize).copied(),
            "__c_688" => self.vm.globals_i32.get(692usize).copied(),
            "__c_689" => self.vm.globals_i32.get(693usize).copied(),
            "__c_690" => self.vm.globals_i32.get(694usize).copied(),
            "__c_691" => self.vm.globals_i32.get(695usize).copied(),
            "__c_692" => self.vm.globals_i32.get(696usize).copied(),
            "__c_693" => self.vm.globals_i32.get(697usize).copied(),
            "__c_694" => self.vm.globals_i32.get(698usize).copied(),
            "__c_695" => self.vm.globals_i32.get(699usize).copied(),
            "__c_696" => self.vm.globals_i32.get(700usize).copied(),
            "__c_697" => self.vm.globals_i32.get(701usize).copied(),
            "__c_698" => self.vm.globals_i32.get(702usize).copied(),
            "__c_699" => self.vm.globals_i32.get(703usize).copied(),
            "__c_700" => self.vm.globals_i32.get(704usize).copied(),
            "__c_701" => self.vm.globals_i32.get(705usize).copied(),
            "__c_702" => self.vm.globals_i32.get(706usize).copied(),
            "__c_703" => self.vm.globals_i32.get(707usize).copied(),
            "__c_704" => self.vm.globals_i32.get(708usize).copied(),
            "__c_705" => self.vm.globals_i32.get(709usize).copied(),
            "__c_706" => self.vm.globals_i32.get(710usize).copied(),
            "__c_707" => self.vm.globals_i32.get(711usize).copied(),
            "__c_708" => self.vm.globals_i32.get(712usize).copied(),
            "__c_709" => self.vm.globals_i32.get(713usize).copied(),
            "__c_710" => self.vm.globals_i32.get(714usize).copied(),
            "__c_711" => self.vm.globals_i32.get(715usize).copied(),
            "__c_712" => self.vm.globals_i32.get(716usize).copied(),
            "__c_713" => self.vm.globals_i32.get(717usize).copied(),
            "__c_714" => self.vm.globals_i32.get(718usize).copied(),
            "__c_715" => self.vm.globals_i32.get(719usize).copied(),
            "__c_716" => self.vm.globals_i32.get(720usize).copied(),
            "__c_717" => self.vm.globals_i32.get(721usize).copied(),
            "__c_718" => self.vm.globals_i32.get(722usize).copied(),
            "__c_719" => self.vm.globals_i32.get(723usize).copied(),
            "__c_720" => self.vm.globals_i32.get(724usize).copied(),
            "__c_721" => self.vm.globals_i32.get(725usize).copied(),
            "__c_722" => self.vm.globals_i32.get(726usize).copied(),
            "__c_723" => self.vm.globals_i32.get(727usize).copied(),
            "__c_724" => self.vm.globals_i32.get(728usize).copied(),
            "__c_725" => self.vm.globals_i32.get(729usize).copied(),
            "__c_726" => self.vm.globals_i32.get(730usize).copied(),
            "__c_727" => self.vm.globals_i32.get(731usize).copied(),
            "__c_728" => self.vm.globals_i32.get(732usize).copied(),
            "__c_729" => self.vm.globals_i32.get(733usize).copied(),
            "__c_730" => self.vm.globals_i32.get(734usize).copied(),
            "__c_731" => self.vm.globals_i32.get(735usize).copied(),
            "__c_732" => self.vm.globals_i32.get(736usize).copied(),
            "__c_733" => self.vm.globals_i32.get(737usize).copied(),
            "__c_734" => self.vm.globals_i32.get(738usize).copied(),
            "__c_735" => self.vm.globals_i32.get(739usize).copied(),
            "__c_736" => self.vm.globals_i32.get(740usize).copied(),
            "__c_737" => self.vm.globals_i32.get(741usize).copied(),
            "__c_738" => self.vm.globals_i32.get(742usize).copied(),
            "__c_739" => self.vm.globals_i32.get(743usize).copied(),
            "__c_740" => self.vm.globals_i32.get(744usize).copied(),
            "__c_741" => self.vm.globals_i32.get(745usize).copied(),
            "__c_742" => self.vm.globals_i32.get(746usize).copied(),
            "__c_743" => self.vm.globals_i32.get(747usize).copied(),
            "__c_744" => self.vm.globals_i32.get(748usize).copied(),
            "__c_745" => self.vm.globals_i32.get(749usize).copied(),
            "__c_746" => self.vm.globals_i32.get(750usize).copied(),
            "__c_747" => self.vm.globals_i32.get(751usize).copied(),
            "__c_748" => self.vm.globals_i32.get(752usize).copied(),
            "__c_749" => self.vm.globals_i32.get(753usize).copied(),
            "__c_750" => self.vm.globals_i32.get(754usize).copied(),
            "__c_751" => self.vm.globals_i32.get(755usize).copied(),
            "__c_752" => self.vm.globals_i32.get(756usize).copied(),
            "__c_753" => self.vm.globals_i32.get(757usize).copied(),
            "__c_754" => self.vm.globals_i32.get(758usize).copied(),
            "__c_755" => self.vm.globals_i32.get(759usize).copied(),
            "__c_756" => self.vm.globals_i32.get(760usize).copied(),
            "__c_757" => self.vm.globals_i32.get(761usize).copied(),
            "__c_758" => self.vm.globals_i32.get(762usize).copied(),
            "__c_759" => self.vm.globals_i32.get(763usize).copied(),
            "__c_760" => self.vm.globals_i32.get(764usize).copied(),
            "__c_761" => self.vm.globals_i32.get(765usize).copied(),
            "__c_762" => self.vm.globals_i32.get(766usize).copied(),
            "__c_763" => self.vm.globals_i32.get(767usize).copied(),
            "__c_764" => self.vm.globals_i32.get(768usize).copied(),
            "__c_765" => self.vm.globals_i32.get(769usize).copied(),
            "__c_766" => self.vm.globals_i32.get(770usize).copied(),
            "__c_767" => self.vm.globals_i32.get(771usize).copied(),
            "__c_768" => self.vm.globals_i32.get(772usize).copied(),
            "__c_769" => self.vm.globals_i32.get(773usize).copied(),
            "__c_770" => self.vm.globals_i32.get(774usize).copied(),
            "__c_771" => self.vm.globals_i32.get(775usize).copied(),
            "__c_772" => self.vm.globals_i32.get(776usize).copied(),
            "__c_773" => self.vm.globals_i32.get(777usize).copied(),
            "__c_774" => self.vm.globals_i32.get(778usize).copied(),
            "__c_775" => self.vm.globals_i32.get(779usize).copied(),
            "__c_776" => self.vm.globals_i32.get(780usize).copied(),
            "__c_777" => self.vm.globals_i32.get(781usize).copied(),
            "__c_778" => self.vm.globals_i32.get(782usize).copied(),
            "__c_779" => self.vm.globals_i32.get(783usize).copied(),
            "__c_780" => self.vm.globals_i32.get(784usize).copied(),
            "__c_781" => self.vm.globals_i32.get(785usize).copied(),
            "__c_782" => self.vm.globals_i32.get(786usize).copied(),
            "__c_783" => self.vm.globals_i32.get(787usize).copied(),
            "__c_784" => self.vm.globals_i32.get(788usize).copied(),
            "__c_785" => self.vm.globals_i32.get(789usize).copied(),
            "__c_786" => self.vm.globals_i32.get(790usize).copied(),
            "__c_787" => self.vm.globals_i32.get(791usize).copied(),
            "__c_788" => self.vm.globals_i32.get(792usize).copied(),
            "__c_789" => self.vm.globals_i32.get(793usize).copied(),
            "__c_790" => self.vm.globals_i32.get(794usize).copied(),
            "__c_791" => self.vm.globals_i32.get(795usize).copied(),
            "__c_792" => self.vm.globals_i32.get(796usize).copied(),
            "__c_793" => self.vm.globals_i32.get(797usize).copied(),
            "__c_794" => self.vm.globals_i32.get(798usize).copied(),
            "__c_795" => self.vm.globals_i32.get(799usize).copied(),
            "__c_796" => self.vm.globals_i32.get(800usize).copied(),
            "__c_797" => self.vm.globals_i32.get(801usize).copied(),
            "__c_798" => self.vm.globals_i32.get(802usize).copied(),
            "__c_799" => self.vm.globals_i32.get(803usize).copied(),
            "__c_800" => self.vm.globals_i32.get(804usize).copied(),
            "__c_801" => self.vm.globals_i32.get(805usize).copied(),
            "__c_802" => self.vm.globals_i32.get(806usize).copied(),
            "__c_803" => self.vm.globals_i32.get(807usize).copied(),
            "__c_804" => self.vm.globals_i32.get(808usize).copied(),
            "__c_805" => self.vm.globals_i32.get(809usize).copied(),
            "__c_806" => self.vm.globals_i32.get(810usize).copied(),
            "__c_807" => self.vm.globals_i32.get(811usize).copied(),
            "__c_808" => self.vm.globals_i32.get(812usize).copied(),
            "__c_809" => self.vm.globals_i32.get(813usize).copied(),
            "__c_810" => self.vm.globals_i32.get(814usize).copied(),
            "__c_811" => self.vm.globals_i32.get(815usize).copied(),
            "__c_812" => self.vm.globals_i32.get(816usize).copied(),
            "__c_813" => self.vm.globals_i32.get(817usize).copied(),
            "__c_814" => self.vm.globals_i32.get(818usize).copied(),
            "__c_815" => self.vm.globals_i32.get(819usize).copied(),
            "__c_816" => self.vm.globals_i32.get(820usize).copied(),
            "__c_817" => self.vm.globals_i32.get(821usize).copied(),
            "__c_818" => self.vm.globals_i32.get(822usize).copied(),
            "__c_819" => self.vm.globals_i32.get(823usize).copied(),
            "__c_820" => self.vm.globals_i32.get(824usize).copied(),
            "__c_821" => self.vm.globals_i32.get(825usize).copied(),
            "__c_822" => self.vm.globals_i32.get(826usize).copied(),
            "__c_823" => self.vm.globals_i32.get(827usize).copied(),
            "__c_824" => self.vm.globals_i32.get(828usize).copied(),
            "__c_825" => self.vm.globals_i32.get(829usize).copied(),
            "__c_826" => self.vm.globals_i32.get(830usize).copied(),
            "__c_827" => self.vm.globals_i32.get(831usize).copied(),
            "__c_828" => self.vm.globals_i32.get(832usize).copied(),
            "__c_829" => self.vm.globals_i32.get(833usize).copied(),
            "__c_830" => self.vm.globals_i32.get(834usize).copied(),
            "__c_831" => self.vm.globals_i32.get(835usize).copied(),
            "__c_832" => self.vm.globals_i32.get(836usize).copied(),
            "__c_833" => self.vm.globals_i32.get(837usize).copied(),
            "__c_834" => self.vm.globals_i32.get(838usize).copied(),
            "__c_835" => self.vm.globals_i32.get(839usize).copied(),
            "__c_836" => self.vm.globals_i32.get(840usize).copied(),
            "__c_837" => self.vm.globals_i32.get(841usize).copied(),
            "__c_838" => self.vm.globals_i32.get(842usize).copied(),
            "__c_839" => self.vm.globals_i32.get(843usize).copied(),
            "__c_840" => self.vm.globals_i32.get(844usize).copied(),
            "__c_841" => self.vm.globals_i32.get(845usize).copied(),
            "__c_842" => self.vm.globals_i32.get(846usize).copied(),
            "__c_843" => self.vm.globals_i32.get(847usize).copied(),
            "__c_844" => self.vm.globals_i32.get(848usize).copied(),
            "__c_845" => self.vm.globals_i32.get(849usize).copied(),
            "__c_846" => self.vm.globals_i32.get(850usize).copied(),
            "__c_847" => self.vm.globals_i32.get(851usize).copied(),
            "__c_848" => self.vm.globals_i32.get(852usize).copied(),
            "__c_849" => self.vm.globals_i32.get(853usize).copied(),
            "__c_850" => self.vm.globals_i32.get(854usize).copied(),
            "__c_851" => self.vm.globals_i32.get(855usize).copied(),
            "__c_852" => self.vm.globals_i32.get(856usize).copied(),
            "__c_853" => self.vm.globals_i32.get(857usize).copied(),
            "__c_854" => self.vm.globals_i32.get(858usize).copied(),
            "__c_855" => self.vm.globals_i32.get(859usize).copied(),
            "__c_856" => self.vm.globals_i32.get(860usize).copied(),
            "__c_857" => self.vm.globals_i32.get(861usize).copied(),
            "__c_858" => self.vm.globals_i32.get(862usize).copied(),
            "__c_859" => self.vm.globals_i32.get(863usize).copied(),
            "__c_860" => self.vm.globals_i32.get(864usize).copied(),
            "__c_861" => self.vm.globals_i32.get(865usize).copied(),
            "__c_862" => self.vm.globals_i32.get(866usize).copied(),
            "__c_863" => self.vm.globals_i32.get(867usize).copied(),
            "__c_864" => self.vm.globals_i32.get(868usize).copied(),
            "__c_865" => self.vm.globals_i32.get(869usize).copied(),
            "__c_866" => self.vm.globals_i32.get(870usize).copied(),
            "__c_867" => self.vm.globals_i32.get(871usize).copied(),
            "__c_868" => self.vm.globals_i32.get(872usize).copied(),
            "__c_869" => self.vm.globals_i32.get(873usize).copied(),
            "__c_870" => self.vm.globals_i32.get(874usize).copied(),
            "__c_871" => self.vm.globals_i32.get(875usize).copied(),
            "__c_872" => self.vm.globals_i32.get(876usize).copied(),
            "__c_873" => self.vm.globals_i32.get(877usize).copied(),
            "__c_874" => self.vm.globals_i32.get(878usize).copied(),
            "__c_875" => self.vm.globals_i32.get(879usize).copied(),
            "__c_876" => self.vm.globals_i32.get(880usize).copied(),
            "__c_877" => self.vm.globals_i32.get(881usize).copied(),
            "__c_878" => self.vm.globals_i32.get(882usize).copied(),
            "__c_879" => self.vm.globals_i32.get(883usize).copied(),
            "__c_880" => self.vm.globals_i32.get(884usize).copied(),
            "__c_881" => self.vm.globals_i32.get(885usize).copied(),
            "__c_882" => self.vm.globals_i32.get(886usize).copied(),
            "__c_883" => self.vm.globals_i32.get(887usize).copied(),
            "__c_884" => self.vm.globals_i32.get(888usize).copied(),
            "__c_885" => self.vm.globals_i32.get(889usize).copied(),
            "__c_886" => self.vm.globals_i32.get(890usize).copied(),
            "__c_887" => self.vm.globals_i32.get(891usize).copied(),
            "__c_888" => self.vm.globals_i32.get(892usize).copied(),
            "__c_889" => self.vm.globals_i32.get(893usize).copied(),
            "__c_890" => self.vm.globals_i32.get(894usize).copied(),
            "__c_891" => self.vm.globals_i32.get(895usize).copied(),
            "__c_892" => self.vm.globals_i32.get(896usize).copied(),
            "__c_893" => self.vm.globals_i32.get(897usize).copied(),
            "__c_894" => self.vm.globals_i32.get(898usize).copied(),
            "__c_895" => self.vm.globals_i32.get(899usize).copied(),
            "__c_896" => self.vm.globals_i32.get(900usize).copied(),
            "__c_897" => self.vm.globals_i32.get(901usize).copied(),
            "__c_898" => self.vm.globals_i32.get(902usize).copied(),
            "__c_899" => self.vm.globals_i32.get(903usize).copied(),
            "__c_900" => self.vm.globals_i32.get(904usize).copied(),
            "__c_901" => self.vm.globals_i32.get(905usize).copied(),
            "__c_902" => self.vm.globals_i32.get(906usize).copied(),
            "__c_903" => self.vm.globals_i32.get(907usize).copied(),
            "__c_904" => self.vm.globals_i32.get(908usize).copied(),
            "__c_905" => self.vm.globals_i32.get(909usize).copied(),
            "__c_906" => self.vm.globals_i32.get(910usize).copied(),
            "__c_907" => self.vm.globals_i32.get(911usize).copied(),
            "__c_908" => self.vm.globals_i32.get(912usize).copied(),
            "__c_909" => self.vm.globals_i32.get(913usize).copied(),
            "__c_910" => self.vm.globals_i32.get(914usize).copied(),
            "__c_911" => self.vm.globals_i32.get(915usize).copied(),
            "__c_912" => self.vm.globals_i32.get(916usize).copied(),
            "__c_913" => self.vm.globals_i32.get(917usize).copied(),
            "__c_914" => self.vm.globals_i32.get(918usize).copied(),
            "__c_915" => self.vm.globals_i32.get(919usize).copied(),
            "__c_916" => self.vm.globals_i32.get(920usize).copied(),
            "__c_917" => self.vm.globals_i32.get(921usize).copied(),
            "__c_918" => self.vm.globals_i32.get(922usize).copied(),
            "__c_919" => self.vm.globals_i32.get(923usize).copied(),
            "__c_920" => self.vm.globals_i32.get(924usize).copied(),
            "__c_921" => self.vm.globals_i32.get(925usize).copied(),
            "__c_922" => self.vm.globals_i32.get(926usize).copied(),
            "__c_923" => self.vm.globals_i32.get(927usize).copied(),
            "__c_924" => self.vm.globals_i32.get(928usize).copied(),
            "__c_925" => self.vm.globals_i32.get(929usize).copied(),
            "__c_926" => self.vm.globals_i32.get(930usize).copied(),
            "__c_927" => self.vm.globals_i32.get(931usize).copied(),
            "__c_928" => self.vm.globals_i32.get(932usize).copied(),
            "__c_929" => self.vm.globals_i32.get(933usize).copied(),
            "__c_930" => self.vm.globals_i32.get(934usize).copied(),
            "__c_931" => self.vm.globals_i32.get(935usize).copied(),
            "__c_932" => self.vm.globals_i32.get(936usize).copied(),
            "__c_933" => self.vm.globals_i32.get(937usize).copied(),
            "__c_934" => self.vm.globals_i32.get(938usize).copied(),
            "__c_935" => self.vm.globals_i32.get(939usize).copied(),
            "__c_936" => self.vm.globals_i32.get(940usize).copied(),
            "__c_937" => self.vm.globals_i32.get(941usize).copied(),
            "__c_938" => self.vm.globals_i32.get(942usize).copied(),
            "__c_939" => self.vm.globals_i32.get(943usize).copied(),
            "__c_940" => self.vm.globals_i32.get(944usize).copied(),
            "__c_941" => self.vm.globals_i32.get(945usize).copied(),
            "__c_942" => self.vm.globals_i32.get(946usize).copied(),
            "__c_943" => self.vm.globals_i32.get(947usize).copied(),
            "__c_944" => self.vm.globals_i32.get(948usize).copied(),
            "__c_945" => self.vm.globals_i32.get(949usize).copied(),
            "__c_946" => self.vm.globals_i32.get(950usize).copied(),
            "__c_947" => self.vm.globals_i32.get(951usize).copied(),
            "__c_948" => self.vm.globals_i32.get(952usize).copied(),
            "__c_949" => self.vm.globals_i32.get(953usize).copied(),
            "__c_950" => self.vm.globals_i32.get(954usize).copied(),
            "__c_951" => self.vm.globals_i32.get(955usize).copied(),
            "__c_952" => self.vm.globals_i32.get(956usize).copied(),
            "__c_953" => self.vm.globals_i32.get(957usize).copied(),
            "__c_954" => self.vm.globals_i32.get(958usize).copied(),
            "__c_955" => self.vm.globals_i32.get(959usize).copied(),
            "__c_956" => self.vm.globals_i32.get(960usize).copied(),
            "__c_957" => self.vm.globals_i32.get(961usize).copied(),
            "__c_958" => self.vm.globals_i32.get(962usize).copied(),
            "__c_959" => self.vm.globals_i32.get(963usize).copied(),
            "__c_960" => self.vm.globals_i32.get(964usize).copied(),
            "__c_961" => self.vm.globals_i32.get(965usize).copied(),
            "__c_962" => self.vm.globals_i32.get(966usize).copied(),
            "__c_963" => self.vm.globals_i32.get(967usize).copied(),
            "__c_964" => self.vm.globals_i32.get(968usize).copied(),
            "__c_965" => self.vm.globals_i32.get(969usize).copied(),
            "__c_966" => self.vm.globals_i32.get(970usize).copied(),
            "__c_967" => self.vm.globals_i32.get(971usize).copied(),
            "__c_968" => self.vm.globals_i32.get(972usize).copied(),
            "__c_969" => self.vm.globals_i32.get(973usize).copied(),
            "__c_970" => self.vm.globals_i32.get(974usize).copied(),
            "__c_971" => self.vm.globals_i32.get(975usize).copied(),
            "__c_972" => self.vm.globals_i32.get(976usize).copied(),
            "__c_973" => self.vm.globals_i32.get(977usize).copied(),
            "__c_974" => self.vm.globals_i32.get(978usize).copied(),
            "__c_975" => self.vm.globals_i32.get(979usize).copied(),
            "__c_976" => self.vm.globals_i32.get(980usize).copied(),
            "__c_977" => self.vm.globals_i32.get(981usize).copied(),
            "__c_978" => self.vm.globals_i32.get(982usize).copied(),
            "__c_979" => self.vm.globals_i32.get(983usize).copied(),
            "__c_980" => self.vm.globals_i32.get(984usize).copied(),
            "__c_981" => self.vm.globals_i32.get(985usize).copied(),
            "__c_982" => self.vm.globals_i32.get(986usize).copied(),
            "__c_983" => self.vm.globals_i32.get(987usize).copied(),
            "__c_984" => self.vm.globals_i32.get(988usize).copied(),
            "__c_985" => self.vm.globals_i32.get(989usize).copied(),
            "__c_986" => self.vm.globals_i32.get(990usize).copied(),
            "__c_987" => self.vm.globals_i32.get(991usize).copied(),
            "__c_988" => self.vm.globals_i32.get(992usize).copied(),
            "__c_989" => self.vm.globals_i32.get(993usize).copied(),
            "__c_990" => self.vm.globals_i32.get(994usize).copied(),
            "__c_991" => self.vm.globals_i32.get(995usize).copied(),
            "__c_992" => self.vm.globals_i32.get(996usize).copied(),
            "__c_993" => self.vm.globals_i32.get(997usize).copied(),
            "__c_994" => self.vm.globals_i32.get(998usize).copied(),
            "__c_995" => self.vm.globals_i32.get(999usize).copied(),
            "__c_996" => self.vm.globals_i32.get(1000usize).copied(),
            "__c_997" => self.vm.globals_i32.get(1001usize).copied(),
            "__c_998" => self.vm.globals_i32.get(1002usize).copied(),
            "__c_999" => self.vm.globals_i32.get(1003usize).copied(),
            "__c_1000" => self.vm.globals_i32.get(1004usize).copied(),
            "__c_1001" => self.vm.globals_i32.get(1005usize).copied(),
            "__c_1002" => self.vm.globals_i32.get(1006usize).copied(),
            "__c_1003" => self.vm.globals_i32.get(1007usize).copied(),
            "__c_1004" => self.vm.globals_i32.get(1008usize).copied(),
            "__c_1005" => self.vm.globals_i32.get(1009usize).copied(),
            "__c_1006" => self.vm.globals_i32.get(1010usize).copied(),
            "__c_1007" => self.vm.globals_i32.get(1011usize).copied(),
            "__c_1008" => self.vm.globals_i32.get(1012usize).copied(),
            "__c_1009" => self.vm.globals_i32.get(1013usize).copied(),
            "__c_1010" => self.vm.globals_i32.get(1014usize).copied(),
            "__c_1011" => self.vm.globals_i32.get(1015usize).copied(),
            "__c_1012" => self.vm.globals_i32.get(1016usize).copied(),
            "__c_1013" => self.vm.globals_i32.get(1017usize).copied(),
            "__c_1014" => self.vm.globals_i32.get(1018usize).copied(),
            "__c_1015" => self.vm.globals_i32.get(1019usize).copied(),
            "__c_1016" => self.vm.globals_i32.get(1020usize).copied(),
            "__c_1017" => self.vm.globals_i32.get(1021usize).copied(),
            "__c_1018" => self.vm.globals_i32.get(1022usize).copied(),
            "__c_1019" => self.vm.globals_i32.get(1023usize).copied(),
            "__c_1020" => self.vm.globals_i32.get(1024usize).copied(),
            "__c_1021" => self.vm.globals_i32.get(1025usize).copied(),
            "__c_1022" => self.vm.globals_i32.get(1026usize).copied(),
            "__c_1023" => self.vm.globals_i32.get(1027usize).copied(),
            "__c_1024" => self.vm.globals_i32.get(1028usize).copied(),
            "__c_1025" => self.vm.globals_i32.get(1029usize).copied(),
            "__c_1026" => self.vm.globals_i32.get(1030usize).copied(),
            "__c_1027" => self.vm.globals_i32.get(1031usize).copied(),
            "__c_1028" => self.vm.globals_i32.get(1032usize).copied(),
            "__c_1029" => self.vm.globals_i32.get(1033usize).copied(),
            "__c_1030" => self.vm.globals_i32.get(1034usize).copied(),
            "__c_1031" => self.vm.globals_i32.get(1035usize).copied(),
            "__c_1032" => self.vm.globals_i32.get(1036usize).copied(),
            "__c_1033" => self.vm.globals_i32.get(1037usize).copied(),
            "__c_1034" => self.vm.globals_i32.get(1038usize).copied(),
            "__c_1035" => self.vm.globals_i32.get(1039usize).copied(),
            "__c_1036" => self.vm.globals_i32.get(1040usize).copied(),
            "__c_1037" => self.vm.globals_i32.get(1041usize).copied(),
            "__c_1038" => self.vm.globals_i32.get(1042usize).copied(),
            "__c_1039" => self.vm.globals_i32.get(1043usize).copied(),
            "__c_1040" => self.vm.globals_i32.get(1044usize).copied(),
            "__c_1041" => self.vm.globals_i32.get(1045usize).copied(),
            "__c_1042" => self.vm.globals_i32.get(1046usize).copied(),
            "__c_1043" => self.vm.globals_i32.get(1047usize).copied(),
            "__c_1044" => self.vm.globals_i32.get(1048usize).copied(),
            "__c_1045" => self.vm.globals_i32.get(1049usize).copied(),
            "__c_1046" => self.vm.globals_i32.get(1050usize).copied(),
            "__c_1047" => self.vm.globals_i32.get(1051usize).copied(),
            "__c_1048" => self.vm.globals_i32.get(1052usize).copied(),
            "__c_1049" => self.vm.globals_i32.get(1053usize).copied(),
            "__c_1050" => self.vm.globals_i32.get(1054usize).copied(),
            "__c_1051" => self.vm.globals_i32.get(1055usize).copied(),
            "__c_1052" => self.vm.globals_i32.get(1056usize).copied(),
            "__c_1053" => self.vm.globals_i32.get(1057usize).copied(),
            "__c_1054" => self.vm.globals_i32.get(1058usize).copied(),
            "__c_1055" => self.vm.globals_i32.get(1059usize).copied(),
            "__c_1056" => self.vm.globals_i32.get(1060usize).copied(),
            "__c_1057" => self.vm.globals_i32.get(1061usize).copied(),
            "__c_1058" => self.vm.globals_i32.get(1062usize).copied(),
            "__c_1059" => self.vm.globals_i32.get(1063usize).copied(),
            "__c_1060" => self.vm.globals_i32.get(1064usize).copied(),
            "__c_1061" => self.vm.globals_i32.get(1065usize).copied(),
            "__c_1062" => self.vm.globals_i32.get(1066usize).copied(),
            "__c_1063" => self.vm.globals_i32.get(1067usize).copied(),
            "__c_1064" => self.vm.globals_i32.get(1068usize).copied(),
            "__c_1065" => self.vm.globals_i32.get(1069usize).copied(),
            "__c_1066" => self.vm.globals_i32.get(1070usize).copied(),
            "__c_1067" => self.vm.globals_i32.get(1071usize).copied(),
            "__c_1068" => self.vm.globals_i32.get(1072usize).copied(),
            "__c_1069" => self.vm.globals_i32.get(1073usize).copied(),
            "__c_1070" => self.vm.globals_i32.get(1074usize).copied(),
            "__c_1071" => self.vm.globals_i32.get(1075usize).copied(),
            "__c_1072" => self.vm.globals_i32.get(1076usize).copied(),
            "__c_1073" => self.vm.globals_i32.get(1077usize).copied(),
            "__c_1074" => self.vm.globals_i32.get(1078usize).copied(),
            "__c_1075" => self.vm.globals_i32.get(1079usize).copied(),
            "__c_1076" => self.vm.globals_i32.get(1080usize).copied(),
            "__c_1077" => self.vm.globals_i32.get(1081usize).copied(),
            "__c_1078" => self.vm.globals_i32.get(1082usize).copied(),
            "__c_1079" => self.vm.globals_i32.get(1083usize).copied(),
            "__c_1080" => self.vm.globals_i32.get(1084usize).copied(),
            "__c_1081" => self.vm.globals_i32.get(1085usize).copied(),
            "__c_1082" => self.vm.globals_i32.get(1086usize).copied(),
            "__c_1083" => self.vm.globals_i32.get(1087usize).copied(),
            "__c_1084" => self.vm.globals_i32.get(1088usize).copied(),
            "__c_1085" => self.vm.globals_i32.get(1089usize).copied(),
            "__c_1086" => self.vm.globals_i32.get(1090usize).copied(),
            "__c_1087" => self.vm.globals_i32.get(1091usize).copied(),
            "__c_1088" => self.vm.globals_i32.get(1092usize).copied(),
            "__c_1089" => self.vm.globals_i32.get(1093usize).copied(),
            "__c_1090" => self.vm.globals_i32.get(1094usize).copied(),
            "__c_1091" => self.vm.globals_i32.get(1095usize).copied(),
            "__c_1092" => self.vm.globals_i32.get(1096usize).copied(),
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

const FN_0_GLOBALS: &[usize] = &[0usize, 2usize, 1usize];
const FN_0_CALLEES: &[usize] = &[183usize];
const FN_1_GLOBALS: &[usize] = &[3usize, 2usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 49usize, 50usize, 51usize, 52usize, 53usize, 54usize, 55usize, 56usize, 57usize, 58usize, 59usize, 60usize, 61usize, 62usize, 63usize, 64usize, 65usize, 66usize, 67usize, 68usize, 69usize, 70usize, 71usize, 72usize, 73usize, 74usize, 75usize, 76usize, 77usize, 78usize, 79usize, 80usize, 81usize, 82usize, 83usize, 84usize, 85usize, 86usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 93usize, 94usize, 95usize, 96usize, 97usize, 98usize, 99usize, 100usize, 101usize, 102usize, 103usize, 104usize, 105usize, 106usize, 107usize, 108usize, 109usize, 110usize, 111usize, 112usize, 113usize, 114usize, 115usize, 116usize, 117usize, 118usize, 119usize, 120usize, 121usize, 122usize, 123usize, 124usize, 125usize, 126usize, 127usize, 128usize, 129usize, 130usize, 131usize, 132usize, 133usize, 134usize, 135usize, 136usize, 137usize, 138usize, 139usize, 140usize, 141usize, 142usize, 143usize, 144usize, 145usize, 146usize, 147usize, 148usize, 149usize, 150usize, 151usize, 152usize, 153usize, 154usize, 155usize, 156usize, 157usize, 158usize, 159usize, 160usize, 161usize, 162usize, 163usize, 164usize, 165usize, 166usize, 167usize, 168usize, 169usize, 170usize, 171usize, 172usize, 173usize, 174usize, 175usize, 176usize, 177usize, 178usize, 179usize, 180usize, 181usize, 182usize, 183usize, 184usize, 185usize, 186usize, 187usize, 188usize, 189usize, 190usize, 191usize, 192usize, 193usize, 194usize, 195usize, 196usize, 197usize, 198usize, 199usize, 200usize, 201usize, 202usize, 203usize, 204usize, 205usize, 206usize, 207usize, 208usize, 209usize, 210usize, 211usize, 212usize, 213usize, 214usize, 215usize, 216usize, 217usize, 218usize, 219usize, 220usize, 221usize, 222usize, 223usize, 224usize, 225usize, 226usize, 227usize, 228usize, 229usize, 230usize, 231usize, 232usize, 233usize, 234usize, 235usize, 236usize, 237usize, 238usize, 239usize, 240usize, 241usize, 242usize, 243usize, 244usize, 245usize, 246usize, 247usize, 248usize, 249usize, 250usize, 251usize, 252usize, 253usize, 254usize, 255usize, 256usize, 257usize, 258usize, 259usize, 260usize, 261usize, 262usize, 263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 269usize, 270usize, 271usize, 272usize, 273usize, 274usize, 275usize, 276usize, 277usize, 278usize, 279usize, 280usize, 281usize, 282usize, 283usize, 284usize, 285usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 292usize, 293usize, 294usize, 295usize, 296usize, 297usize, 298usize, 299usize, 300usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 311usize, 312usize, 313usize, 314usize, 315usize, 316usize, 317usize, 318usize, 319usize, 320usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 327usize, 328usize, 329usize, 330usize, 331usize, 332usize, 333usize, 334usize, 335usize, 336usize, 337usize, 338usize, 339usize, 340usize, 341usize, 342usize, 343usize, 344usize, 345usize, 346usize, 347usize, 348usize, 349usize, 350usize, 351usize, 352usize, 353usize, 354usize, 355usize, 356usize, 357usize, 358usize, 359usize, 360usize, 361usize, 362usize, 363usize, 364usize, 365usize, 366usize, 367usize, 368usize, 369usize, 370usize, 371usize, 372usize, 373usize, 374usize, 375usize, 376usize, 377usize, 378usize, 379usize, 380usize, 381usize, 382usize, 383usize, 384usize, 385usize, 386usize, 387usize, 388usize, 389usize, 390usize, 391usize, 392usize, 393usize, 394usize, 395usize, 396usize, 397usize, 398usize, 399usize, 400usize, 401usize, 402usize, 403usize, 404usize, 405usize, 406usize, 407usize, 408usize, 409usize, 410usize, 411usize, 412usize, 413usize, 414usize, 415usize, 416usize, 417usize, 418usize, 419usize, 420usize, 421usize, 422usize, 423usize, 424usize, 425usize, 426usize, 427usize, 428usize, 429usize, 430usize, 431usize, 432usize, 433usize, 434usize, 435usize, 436usize, 437usize, 438usize, 439usize, 440usize, 441usize, 442usize, 443usize, 444usize, 445usize, 446usize, 447usize, 448usize, 449usize, 450usize, 451usize, 452usize, 453usize, 454usize, 455usize, 456usize, 457usize, 458usize, 459usize, 460usize, 461usize, 462usize, 463usize, 464usize, 465usize, 466usize, 467usize, 468usize, 469usize, 470usize, 471usize, 472usize, 473usize, 474usize, 475usize, 476usize, 477usize, 478usize, 479usize, 480usize, 481usize, 482usize, 483usize, 484usize, 485usize, 486usize, 487usize, 488usize, 489usize, 490usize, 491usize, 492usize, 493usize, 494usize, 495usize, 496usize, 497usize, 498usize, 499usize, 500usize, 501usize, 502usize, 503usize, 504usize, 505usize, 506usize, 507usize, 508usize, 509usize, 510usize, 511usize, 512usize, 513usize, 514usize, 515usize, 516usize, 517usize, 518usize, 519usize, 520usize, 521usize, 522usize, 523usize, 524usize, 525usize, 526usize, 527usize, 528usize, 529usize, 530usize, 531usize, 532usize, 533usize, 534usize, 535usize, 536usize, 537usize, 538usize, 539usize, 540usize, 541usize, 542usize, 543usize, 544usize, 545usize, 546usize, 547usize, 548usize, 549usize, 550usize, 551usize, 552usize, 553usize, 554usize, 555usize, 556usize, 557usize, 558usize, 559usize, 560usize, 561usize, 562usize, 563usize, 564usize, 565usize, 566usize, 567usize, 568usize, 569usize, 570usize, 571usize, 572usize, 573usize, 574usize, 575usize, 576usize, 577usize, 578usize, 579usize, 580usize, 581usize, 582usize, 583usize, 584usize, 585usize, 586usize, 587usize, 588usize, 589usize, 590usize, 591usize, 592usize, 593usize, 594usize, 595usize, 596usize, 597usize, 598usize, 599usize, 600usize, 601usize, 602usize, 603usize, 604usize, 605usize, 606usize, 607usize, 608usize, 609usize, 610usize, 611usize, 612usize, 613usize, 614usize, 615usize, 616usize, 617usize, 618usize, 619usize, 620usize, 621usize, 622usize, 623usize, 624usize, 625usize, 626usize, 627usize, 628usize, 629usize, 630usize, 631usize, 632usize, 633usize, 634usize, 635usize, 636usize, 637usize, 638usize, 639usize, 640usize, 641usize, 642usize, 643usize, 644usize, 645usize, 646usize, 647usize, 648usize, 649usize, 650usize, 651usize, 652usize, 653usize, 654usize, 655usize, 656usize, 657usize, 658usize, 659usize, 660usize, 661usize, 662usize, 663usize, 664usize, 665usize, 666usize, 667usize, 668usize, 669usize, 670usize, 671usize, 672usize, 673usize, 674usize, 675usize, 676usize, 677usize, 678usize, 679usize, 680usize, 681usize, 682usize, 683usize, 684usize, 685usize, 686usize, 687usize, 688usize, 689usize, 690usize, 691usize, 692usize, 693usize, 694usize, 695usize, 696usize, 697usize, 698usize, 699usize, 700usize, 701usize, 702usize, 703usize, 704usize, 705usize, 706usize, 707usize, 708usize, 709usize, 710usize, 711usize, 712usize, 713usize, 714usize, 715usize, 716usize, 717usize, 718usize, 719usize, 720usize, 721usize, 722usize, 723usize, 724usize, 725usize, 726usize, 727usize, 728usize, 729usize, 730usize, 731usize, 732usize, 733usize, 734usize, 735usize, 736usize, 737usize, 738usize, 739usize, 740usize, 741usize, 742usize, 743usize, 744usize, 745usize, 746usize, 747usize, 748usize, 749usize, 750usize, 751usize, 752usize, 753usize, 754usize, 755usize, 756usize, 757usize, 758usize, 759usize, 760usize, 761usize, 762usize, 763usize, 764usize, 765usize, 766usize, 767usize, 768usize, 769usize, 770usize, 771usize, 772usize, 773usize, 774usize, 775usize, 776usize, 777usize, 778usize, 779usize, 780usize, 781usize, 782usize, 783usize, 784usize, 785usize, 786usize, 787usize, 788usize, 789usize, 790usize, 791usize, 792usize, 793usize, 794usize, 795usize, 796usize, 797usize, 798usize, 799usize, 800usize, 801usize, 802usize, 803usize, 804usize, 805usize, 806usize, 807usize, 808usize, 809usize, 810usize, 811usize, 812usize, 813usize, 814usize, 815usize, 816usize, 817usize, 818usize, 819usize, 820usize, 821usize, 822usize, 823usize, 824usize, 825usize, 826usize, 827usize, 828usize, 829usize, 830usize, 831usize, 832usize, 833usize, 834usize, 835usize, 836usize, 837usize, 838usize, 839usize, 840usize, 841usize, 842usize, 843usize, 844usize, 845usize, 846usize, 847usize, 848usize, 849usize, 850usize, 851usize, 852usize, 853usize, 854usize, 855usize, 856usize, 857usize, 858usize, 859usize, 860usize, 861usize, 862usize, 863usize, 864usize, 865usize, 866usize, 867usize, 868usize, 869usize, 870usize, 871usize, 872usize, 873usize, 874usize, 875usize, 876usize, 877usize, 878usize, 879usize, 880usize, 881usize, 882usize, 883usize, 884usize, 885usize, 886usize, 887usize, 888usize, 889usize, 890usize, 891usize, 892usize, 893usize, 894usize, 895usize, 896usize, 897usize, 898usize, 899usize, 900usize, 901usize, 902usize, 903usize, 904usize, 905usize, 906usize, 907usize, 908usize, 909usize, 910usize, 911usize, 912usize, 913usize, 914usize, 915usize, 916usize, 917usize, 918usize, 919usize, 920usize, 921usize, 922usize, 923usize, 924usize, 925usize, 926usize, 927usize, 928usize, 929usize, 930usize, 931usize, 932usize, 933usize, 934usize, 935usize, 936usize, 937usize, 938usize, 939usize, 940usize, 941usize, 942usize, 943usize, 944usize, 945usize, 946usize, 947usize, 948usize, 949usize, 950usize, 951usize, 952usize, 953usize, 954usize, 955usize, 956usize, 957usize, 958usize, 959usize, 960usize, 961usize, 962usize, 963usize, 964usize, 965usize, 966usize, 967usize, 968usize, 969usize, 970usize, 971usize, 972usize, 973usize, 974usize, 975usize, 976usize, 977usize, 978usize, 979usize, 980usize, 981usize, 982usize, 983usize, 984usize, 985usize, 986usize, 987usize, 988usize, 989usize, 990usize, 991usize, 992usize, 993usize, 994usize, 995usize, 996usize, 997usize, 998usize, 999usize, 1000usize, 1001usize, 1002usize, 1003usize, 1004usize, 1005usize, 1006usize, 1007usize, 1008usize, 1009usize, 1010usize, 1011usize, 1012usize, 1013usize, 1014usize, 1015usize, 1016usize, 1017usize, 1018usize, 1019usize, 1020usize, 1021usize, 1022usize, 1023usize, 1024usize, 1025usize, 1026usize, 1027usize, 1028usize, 1029usize, 1030usize, 1031usize, 1032usize, 1033usize, 1034usize, 1035usize, 1036usize, 1037usize, 1038usize, 1039usize, 1040usize, 1041usize, 1042usize, 1043usize, 1044usize, 1045usize, 1046usize, 1047usize, 1048usize, 1049usize, 1050usize, 1051usize, 1052usize, 1053usize, 1054usize, 1055usize, 1056usize, 1057usize, 1058usize, 1059usize, 1060usize, 1061usize, 1062usize, 1063usize, 1064usize, 1065usize, 1066usize, 1067usize, 1068usize, 1069usize, 1070usize, 1071usize, 1072usize, 1073usize, 1074usize, 1075usize, 1076usize, 1077usize, 1078usize, 1079usize, 1080usize, 1081usize, 1082usize, 1083usize, 1084usize, 1085usize, 1086usize, 1087usize, 1088usize, 1089usize, 1090usize, 1091usize, 1092usize, 1093usize, 1094usize, 1095usize, 1096usize];
const FN_1_CALLEES: &[usize] = &[183usize];
const FN_2_GLOBALS: &[usize] = &[2usize];
const FN_2_CALLEES: &[usize] = &[0usize, 183usize];
const FN_3_GLOBALS: &[usize] = &[2usize];
const FN_3_CALLEES: &[usize] = &[0usize, 183usize];
const FN_4_GLOBALS: &[usize] = &[2usize];
const FN_4_CALLEES: &[usize] = &[0usize, 183usize];
const FN_5_GLOBALS: &[usize] = &[2usize];
const FN_5_CALLEES: &[usize] = &[0usize, 183usize];
const FN_6_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_6_CALLEES: &[usize] = &[0usize, 183usize];
const FN_7_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_7_CALLEES: &[usize] = &[0usize, 8usize, 183usize];
const FN_8_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_8_CALLEES: &[usize] = &[0usize, 9usize, 183usize];
const FN_9_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_9_CALLEES: &[usize] = &[0usize, 0usize, 183usize];
const FN_10_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_10_CALLEES: &[usize] = &[0usize, 10usize, 183usize];
const FN_11_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_11_CALLEES: &[usize] = &[0usize, 1usize, 183usize];
const FN_12_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_12_CALLEES: &[usize] = &[0usize, 5usize, 183usize];
const FN_13_GLOBALS: &[usize] = &[2usize];
const FN_13_CALLEES: &[usize] = &[0usize, 165usize];
const FN_14_GLOBALS: &[usize] = &[2usize];
const FN_14_CALLEES: &[usize] = &[0usize, 165usize];
const FN_15_GLOBALS: &[usize] = &[2usize];
const FN_15_CALLEES: &[usize] = &[0usize];
const FN_16_GLOBALS: &[usize] = &[2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_GLOBALS: &[usize] = &[2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_GLOBALS: &[usize] = &[2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 2usize];
const FN_19_GLOBALS: &[usize] = &[2usize];
const FN_19_CALLEES: &[usize] = &[0usize, 183usize];
const FN_20_GLOBALS: &[usize] = &[2usize];
const FN_20_CALLEES: &[usize] = &[0usize, 183usize];
const FN_21_GLOBALS: &[usize] = &[2usize];
const FN_21_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 183usize];
const FN_22_GLOBALS: &[usize] = &[2usize];
const FN_22_CALLEES: &[usize] = &[0usize, 1usize, 183usize];
const FN_23_GLOBALS: &[usize] = &[2usize];
const FN_23_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_24_GLOBALS: &[usize] = &[2usize];
const FN_24_CALLEES: &[usize] = &[0usize, 5usize];
const FN_25_GLOBALS: &[usize] = &[2usize];
const FN_25_CALLEES: &[usize] = &[0usize, 1usize];
const FN_26_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_26_CALLEES: &[usize] = &[0usize, 165usize];
const FN_27_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_27_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 183usize];
const FN_28_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_28_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 183usize];
const FN_29_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_29_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 183usize];
const FN_30_GLOBALS: &[usize] = &[2usize];
const FN_30_CALLEES: &[usize] = &[0usize, 183usize];
const FN_31_GLOBALS: &[usize] = &[2usize];
const FN_31_CALLEES: &[usize] = &[0usize, 183usize];
const FN_32_GLOBALS: &[usize] = &[2usize];
const FN_32_CALLEES: &[usize] = &[0usize, 183usize];
const FN_33_GLOBALS: &[usize] = &[2usize];
const FN_33_CALLEES: &[usize] = &[0usize, 183usize];
const FN_34_GLOBALS: &[usize] = &[2usize];
const FN_34_CALLEES: &[usize] = &[0usize, 1usize, 166usize, 0usize, 183usize];
const FN_35_GLOBALS: &[usize] = &[2usize];
const FN_35_CALLEES: &[usize] = &[0usize, 0usize, 166usize, 1usize, 183usize];
const FN_36_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_36_CALLEES: &[usize] = &[0usize, 183usize, 19usize];
const FN_37_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_37_CALLEES: &[usize] = &[0usize, 183usize, 20usize];
const FN_38_GLOBALS: &[usize] = &[2usize];
const FN_38_CALLEES: &[usize] = &[0usize, 19usize, 166usize, 20usize, 17usize];
const FN_39_GLOBALS: &[usize] = &[2usize];
const FN_39_CALLEES: &[usize] = &[0usize, 20usize, 166usize, 19usize, 17usize];
const FN_40_GLOBALS: &[usize] = &[2usize];
const FN_40_CALLEES: &[usize] = &[0usize, 167usize];
const FN_41_GLOBALS: &[usize] = &[2usize];
const FN_41_CALLEES: &[usize] = &[0usize, 167usize];
const FN_42_GLOBALS: &[usize] = &[2usize];
const FN_42_CALLEES: &[usize] = &[0usize, 167usize];
const FN_43_GLOBALS: &[usize] = &[2usize];
const FN_43_CALLEES: &[usize] = &[0usize, 0usize, 166usize];
const FN_44_GLOBALS: &[usize] = &[2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 1usize, 183usize, 166usize];
const FN_45_GLOBALS: &[usize] = &[2usize, 11usize, 5usize];
const FN_45_CALLEES: &[usize] = &[0usize, 165usize, 183usize, 2usize, 184usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 168usize];
const FN_46_GLOBALS: &[usize] = &[2usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 183usize];
const FN_47_GLOBALS: &[usize] = &[2usize];
const FN_47_CALLEES: &[usize] = &[0usize, 26usize, 183usize];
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
const FN_58_CALLEES: &[usize] = &[0usize, 183usize];
const FN_59_GLOBALS: &[usize] = &[2usize];
const FN_59_CALLEES: &[usize] = &[0usize, 183usize];
const FN_60_GLOBALS: &[usize] = &[2usize];
const FN_60_CALLEES: &[usize] = &[0usize, 0usize];
const FN_61_GLOBALS: &[usize] = &[2usize];
const FN_61_CALLEES: &[usize] = &[0usize];
const FN_62_GLOBALS: &[usize] = &[2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 183usize];
const FN_63_GLOBALS: &[usize] = &[2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 2usize];
const FN_64_GLOBALS: &[usize] = &[2usize];
const FN_64_CALLEES: &[usize] = &[0usize, 183usize];
const FN_65_GLOBALS: &[usize] = &[2usize];
const FN_65_CALLEES: &[usize] = &[0usize, 183usize];
const FN_66_GLOBALS: &[usize] = &[2usize];
const FN_66_CALLEES: &[usize] = &[0usize, 183usize];
const FN_67_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_67_CALLEES: &[usize] = &[0usize, 13usize, 183usize];
const FN_68_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 15usize, 183usize, 14usize];
const FN_69_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_69_CALLEES: &[usize] = &[0usize, 183usize];
const FN_70_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_70_CALLEES: &[usize] = &[0usize, 21usize, 183usize, 11usize];
const FN_71_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_71_CALLEES: &[usize] = &[0usize, 183usize];
const FN_72_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_72_CALLEES: &[usize] = &[0usize, 8usize, 183usize];
const FN_73_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_73_CALLEES: &[usize] = &[0usize, 9usize, 183usize];
const FN_74_GLOBALS: &[usize] = &[2usize];
const FN_74_CALLEES: &[usize] = &[0usize, 169usize];
const FN_75_GLOBALS: &[usize] = &[2usize];
const FN_75_CALLEES: &[usize] = &[0usize, 169usize];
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
const FN_85_CALLEES: &[usize] = &[0usize, 169usize, 183usize, 26usize];
const FN_86_GLOBALS: &[usize] = &[2usize];
const FN_86_CALLEES: &[usize] = &[0usize, 44usize];
const FN_87_GLOBALS: &[usize] = &[2usize];
const FN_87_CALLEES: &[usize] = &[0usize, 45usize];
const FN_88_GLOBALS: &[usize] = &[2usize, 18usize];
const FN_88_CALLEES: &[usize] = &[0usize, 169usize, 27usize, 11usize, 8usize, 15usize, 0usize, 3usize];
const FN_89_GLOBALS: &[usize] = &[2usize, 18usize, 21usize, 20usize];
const FN_89_CALLEES: &[usize] = &[0usize, 169usize];
const FN_90_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_90_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 183usize];
const FN_91_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_91_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 183usize];
const FN_92_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_92_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 183usize];
const FN_93_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize, 4usize];
const FN_93_CALLEES: &[usize] = &[0usize, 169usize, 183usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_94_GLOBALS: &[usize] = &[2usize, 18usize, 5usize, 21usize, 20usize];
const FN_94_CALLEES: &[usize] = &[0usize, 169usize, 183usize, 27usize, 26usize, 13usize, 15usize, 26usize];
const FN_95_GLOBALS: &[usize] = &[2usize];
const FN_95_CALLEES: &[usize] = &[0usize, 55usize, 15usize, 183usize, 44usize, 45usize];
const FN_96_GLOBALS: &[usize] = &[2usize];
const FN_96_CALLEES: &[usize] = &[0usize, 183usize];
const FN_97_GLOBALS: &[usize] = &[2usize];
const FN_97_CALLEES: &[usize] = &[0usize, 183usize];
const FN_98_GLOBALS: &[usize] = &[2usize];
const FN_98_CALLEES: &[usize] = &[0usize, 183usize];
const FN_99_GLOBALS: &[usize] = &[2usize];
const FN_99_CALLEES: &[usize] = &[0usize, 183usize];
const FN_100_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_100_CALLEES: &[usize] = &[0usize, 183usize, 14usize, 19usize, 13usize];
const FN_101_GLOBALS: &[usize] = &[2usize, 18usize, 4usize];
const FN_101_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 166usize, 1usize, 2usize];
const FN_102_GLOBALS: &[usize] = &[2usize];
const FN_102_CALLEES: &[usize] = &[0usize, 14usize, 10usize];
const FN_103_GLOBALS: &[usize] = &[2usize];
const FN_103_CALLEES: &[usize] = &[0usize, 14usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[2usize];
const FN_104_CALLEES: &[usize] = &[0usize, 14usize, 12usize];
const FN_105_GLOBALS: &[usize] = &[2usize, 21usize];
const FN_105_CALLEES: &[usize] = &[0usize, 169usize];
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
const FN_117_CALLEES: &[usize] = &[0usize, 35usize, 183usize];
const FN_118_GLOBALS: &[usize] = &[2usize];
const FN_118_CALLEES: &[usize] = &[0usize];
const FN_119_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_119_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 183usize];
const FN_120_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_120_CALLEES: &[usize] = &[0usize, 183usize];
const FN_121_GLOBALS: &[usize] = &[2usize];
const FN_121_CALLEES: &[usize] = &[0usize, 37usize];
const FN_122_GLOBALS: &[usize] = &[2usize];
const FN_122_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 183usize, 71usize];
const FN_123_GLOBALS: &[usize] = &[2usize];
const FN_123_CALLEES: &[usize] = &[0usize, 27usize, 39usize, 15usize, 71usize];
const FN_124_GLOBALS: &[usize] = &[2usize];
const FN_124_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_125_GLOBALS: &[usize] = &[2usize];
const FN_125_CALLEES: &[usize] = &[0usize, 5usize];
const FN_126_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_126_CALLEES: &[usize] = &[0usize, 183usize, 23usize, 1usize, 0usize];
const FN_127_GLOBALS: &[usize] = &[2usize, 11usize, 4usize];
const FN_127_CALLEES: &[usize] = &[0usize, 183usize, 42usize];
const FN_128_GLOBALS: &[usize] = &[2usize, 18usize, 4usize, 21usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 183usize, 0usize, 165usize, 19usize, 28usize];
const FN_129_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_129_CALLEES: &[usize] = &[0usize, 43usize, 183usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_130_CALLEES: &[usize] = &[0usize, 43usize, 183usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 183usize, 5usize];
const FN_132_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_132_CALLEES: &[usize] = &[0usize, 44usize, 183usize, 21usize];
const FN_133_GLOBALS: &[usize] = &[2usize, 4usize];
const FN_133_CALLEES: &[usize] = &[0usize, 44usize, 183usize, 22usize];
const FN_134_GLOBALS: &[usize] = &[2usize];
const FN_134_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 24usize, 1usize, 8usize, 0usize, 0usize, 1usize, 185usize, 71usize];
const FN_135_GLOBALS: &[usize] = &[2usize];
const FN_135_CALLEES: &[usize] = &[0usize, 2usize, 23usize];
const FN_136_GLOBALS: &[usize] = &[2usize];
const FN_136_CALLEES: &[usize] = &[0usize, 73usize, 186usize];
const FN_137_GLOBALS: &[usize] = &[2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 170usize];
const FN_138_GLOBALS: &[usize] = &[2usize];
const FN_138_CALLEES: &[usize] = &[0usize, 170usize];
const FN_139_GLOBALS: &[usize] = &[2usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_GLOBALS: &[usize] = &[2usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_GLOBALS: &[usize] = &[2usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[2usize];
const FN_142_CALLEES: &[usize] = &[0usize, 74usize];
const FN_143_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_143_CALLEES: &[usize] = &[0usize, 36usize, 183usize];
const FN_144_GLOBALS: &[usize] = &[2usize];
const FN_144_CALLEES: &[usize] = &[0usize, 183usize];
const FN_145_GLOBALS: &[usize] = &[2usize];
const FN_145_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 8usize, 1usize, 0usize, 185usize];
const FN_146_GLOBALS: &[usize] = &[2usize];
const FN_146_CALLEES: &[usize] = &[0usize, 12usize, 23usize, 1usize, 2usize, 8usize, 1usize, 185usize, 35usize];
const FN_147_GLOBALS: &[usize] = &[2usize];
const FN_147_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 25usize, 23usize, 24usize, 0usize, 8usize, 0usize, 0usize, 185usize, 35usize];
const FN_148_GLOBALS: &[usize] = &[2usize, 23usize];
const FN_148_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_149_GLOBALS: &[usize] = &[2usize];
const FN_149_CALLEES: &[usize] = &[0usize, 50usize, 84usize];
const FN_150_GLOBALS: &[usize] = &[2usize];
const FN_150_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_151_GLOBALS: &[usize] = &[2usize];
const FN_151_CALLEES: &[usize] = &[0usize, 24usize, 2usize, 23usize];
const FN_152_GLOBALS: &[usize] = &[2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 73usize, 183usize, 23usize, 25usize, 2usize, 1usize, 8usize, 0usize, 185usize, 35usize, 1usize, 166usize, 0usize, 0usize, 172usize, 24usize, 173usize, 87usize];
const FN_153_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_153_CALLEES: &[usize] = &[0usize, 36usize, 183usize, 88usize, 71usize];
const FN_154_GLOBALS: &[usize] = &[2usize, 23usize, 5usize];
const FN_154_CALLEES: &[usize] = &[0usize, 36usize, 183usize, 88usize, 71usize];
const FN_155_GLOBALS: &[usize] = &[2usize];
const FN_155_CALLEES: &[usize] = &[0usize, 90usize, 51usize, 84usize, 183usize];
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
const FN_166_CALLEES: &[usize] = &[0usize, 183usize];
const FN_167_GLOBALS: &[usize] = &[2usize];
const FN_167_CALLEES: &[usize] = &[0usize, 183usize];
const FN_168_GLOBALS: &[usize] = &[2usize];
const FN_168_CALLEES: &[usize] = &[0usize, 0usize];
const FN_169_GLOBALS: &[usize] = &[2usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 183usize];
const FN_170_GLOBALS: &[usize] = &[2usize];
const FN_170_CALLEES: &[usize] = &[0usize, 1usize, 183usize];
const FN_171_GLOBALS: &[usize] = &[2usize];
const FN_171_CALLEES: &[usize] = &[0usize, 183usize];
const FN_172_GLOBALS: &[usize] = &[2usize, 100usize, 101usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[2usize];
const FN_173_CALLEES: &[usize] = &[0usize];
const FN_174_GLOBALS: &[usize] = &[2usize, 1084usize];
const FN_174_CALLEES: &[usize] = &[0usize, 59usize, 2usize, 8usize];
const FN_175_GLOBALS: &[usize] = &[2usize];
const FN_175_CALLEES: &[usize] = &[0usize];
const FN_176_GLOBALS: &[usize] = &[2usize, 1084usize];
const FN_176_CALLEES: &[usize] = &[0usize, 61usize, 2usize, 8usize];
const FN_177_GLOBALS: &[usize] = &[2usize];
const FN_177_CALLEES: &[usize] = &[0usize, 54usize, 10usize, 166usize, 167usize, 1usize];
const FN_178_GLOBALS: &[usize] = &[2usize];
const FN_178_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 174usize, 0usize, 166usize, 167usize, 54usize, 10usize, 20usize, 187usize, 175usize];
const FN_179_GLOBALS: &[usize] = &[2usize];
const FN_179_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 185usize];
const FN_180_GLOBALS: &[usize] = &[2usize];
const FN_180_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 185usize];
const FN_181_GLOBALS: &[usize] = &[2usize];
const FN_181_CALLEES: &[usize] = &[0usize, 3usize, 183usize, 26usize, 176usize, 1usize, 177usize, 178usize, 179usize, 0usize, 19usize, 17usize, 174usize, 167usize, 2usize, 53usize, 1usize];
const FN_182_GLOBALS: &[usize] = &[2usize];
const FN_182_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 176usize, 183usize, 3usize, 180usize, 181usize, 178usize, 1usize, 0usize, 185usize];
const FN_183_GLOBALS: &[usize] = &[2usize, 36usize, 48usize, 177usize, 269usize];
const FN_183_CALLEES: &[usize] = &[0usize, 60usize, 183usize];
const FN_184_GLOBALS: &[usize] = &[2usize, 82usize];
const FN_184_CALLEES: &[usize] = &[0usize, 66usize, 183usize];
const FN_185_GLOBALS: &[usize] = &[2usize, 59usize, 48usize, 60usize, 54usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 3usize, 26usize, 57usize, 60usize, 61usize, 185usize];
const FN_186_GLOBALS: &[usize] = &[2usize, 52usize, 54usize, 55usize, 53usize, 48usize, 269usize];
const FN_186_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 3usize, 60usize, 185usize];
const FN_187_GLOBALS: &[usize] = &[2usize, 11usize, 27usize, 31usize, 28usize, 30usize];
const FN_187_CALLEES: &[usize] = &[0usize, 165usize, 56usize, 183usize, 13usize, 3usize, 12usize, 8usize, 60usize, 167usize, 1usize, 20usize, 2usize, 24usize, 55usize, 185usize];
const FN_188_GLOBALS: &[usize] = &[2usize, 601usize];
const FN_188_CALLEES: &[usize] = &[0usize, 62usize, 0usize, 0usize];
const FN_189_GLOBALS: &[usize] = &[2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_190_GLOBALS: &[usize] = &[2usize, 31usize, 36usize, 35usize, 37usize];
const FN_190_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 60usize, 3usize, 6usize, 4usize, 26usize, 179usize, 167usize, 55usize, 175usize, 2usize, 185usize];
const FN_191_GLOBALS: &[usize] = &[2usize, 42usize, 43usize, 45usize, 46usize];
const FN_191_CALLEES: &[usize] = &[0usize, 60usize];
const FN_192_GLOBALS: &[usize] = &[2usize, 42usize, 43usize, 44usize, 47usize, 48usize];
const FN_192_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize];
const FN_193_GLOBALS: &[usize] = &[2usize];
const FN_193_CALLEES: &[usize] = &[0usize, 27usize, 69usize, 0usize];
const FN_194_GLOBALS: &[usize] = &[2usize, 269usize, 48usize];
const FN_194_CALLEES: &[usize] = &[0usize, 3usize, 183usize, 27usize, 60usize, 1usize];
const FN_195_GLOBALS: &[usize] = &[2usize, 59usize, 60usize, 269usize, 48usize];
const FN_195_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 183usize, 7usize, 1usize, 185usize, 9usize, 2usize];
const FN_196_GLOBALS: &[usize] = &[2usize, 52usize, 54usize, 55usize, 53usize, 269usize, 48usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 183usize, 27usize, 60usize, 13usize, 185usize, 3usize];
const FN_197_GLOBALS: &[usize] = &[2usize, 27usize, 30usize, 31usize, 32usize, 28usize];
const FN_197_CALLEES: &[usize] = &[0usize, 1usize, 183usize, 27usize, 60usize, 61usize, 62usize, 7usize, 185usize, 166usize, 187usize, 2usize];
const FN_198_GLOBALS: &[usize] = &[2usize, 11usize];
const FN_198_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 183usize, 19usize, 0usize, 17usize];
const FN_199_GLOBALS: &[usize] = &[2usize, 36usize, 601usize, 31usize, 32usize, 35usize, 37usize];
const FN_199_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 183usize, 1usize, 5usize, 62usize, 70usize, 7usize, 185usize, 166usize, 187usize, 175usize, 179usize, 2usize];
const FN_200_GLOBALS: &[usize] = &[2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 26usize, 176usize, 177usize, 178usize, 179usize];
const FN_201_GLOBALS: &[usize] = &[2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 183usize, 12usize, 182usize, 183usize, 7usize, 26usize, 5usize, 0usize, 185usize];
const FN_202_GLOBALS: &[usize] = &[2usize];
const FN_202_CALLEES: &[usize] = &[0usize, 54usize];
const FN_203_GLOBALS: &[usize] = &[2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 3usize];
const FN_204_GLOBALS: &[usize] = &[2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 13usize, 183usize];
const FN_205_GLOBALS: &[usize] = &[2usize];
const FN_205_CALLEES: &[usize] = &[0usize, 183usize, 13usize, 27usize, 3usize, 1usize, 185usize, 2usize, 13usize, 184usize];
const FN_206_GLOBALS: &[usize] = &[2usize];
const FN_206_CALLEES: &[usize] = &[0usize, 183usize, 2usize, 0usize, 1usize, 13usize, 4usize, 27usize, 185usize];
const FN_207_GLOBALS: &[usize] = &[2usize];
const FN_207_CALLEES: &[usize] = &[0usize, 53usize];
const FN_208_GLOBALS: &[usize] = &[2usize, 208usize, 214usize, 49usize, 52usize, 55usize, 57usize, 62usize, 63usize, 65usize, 66usize, 378usize, 76usize, 78usize, 82usize, 97usize, 98usize, 104usize, 105usize, 123usize, 124usize, 126usize, 145usize, 146usize, 171usize, 177usize, 199usize, 269usize];
const FN_208_CALLEES: &[usize] = &[0usize, 60usize];
const FN_209_GLOBALS: &[usize] = &[2usize, 601usize, 605usize, 609usize, 614usize, 616usize, 617usize, 1076usize, 1077usize, 1078usize];
const FN_209_CALLEES: &[usize] = &[0usize, 62usize];
const FN_210_GLOBALS: &[usize] = &[2usize, 145usize, 147usize, 171usize, 207usize];
const FN_210_CALLEES: &[usize] = &[0usize, 60usize];
const FN_211_GLOBALS: &[usize] = &[2usize, 285usize, 319usize, 350usize, 355usize, 364usize];
const FN_211_CALLEES: &[usize] = &[0usize, 60usize];
const FN_212_GLOBALS: &[usize] = &[2usize, 251usize, 268usize, 281usize, 284usize, 322usize, 345usize, 357usize, 363usize, 367usize, 372usize, 56usize, 61usize, 201usize, 52usize];
const FN_212_CALLEES: &[usize] = &[0usize, 60usize];
const FN_213_GLOBALS: &[usize] = &[2usize, 613usize, 614usize, 747usize, 886usize, 601usize];
const FN_213_CALLEES: &[usize] = &[0usize, 62usize];
const FN_214_GLOBALS: &[usize] = &[2usize];
const FN_214_CALLEES: &[usize] = &[0usize, 180usize, 181usize, 177usize];
const FN_215_GLOBALS: &[usize] = &[2usize, 35usize, 31usize, 32usize];
const FN_215_CALLEES: &[usize] = &[0usize, 60usize];
const FN_216_GLOBALS: &[usize] = &[2usize, 37usize];
const FN_216_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 1usize, 27usize, 60usize];
const FN_217_GLOBALS: &[usize] = &[2usize, 48usize, 36usize];
const FN_217_CALLEES: &[usize] = &[0usize, 27usize, 60usize, 1usize, 1usize, 8usize];
const FN_218_GLOBALS: &[usize] = &[2usize, 48usize, 8usize, 36usize, 37usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 183usize, 3usize, 2usize, 13usize, 4usize, 185usize];
const FN_219_GLOBALS: &[usize] = &[2usize, 48usize, 36usize, 37usize];
const FN_219_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 3usize, 2usize, 13usize, 4usize, 185usize];
const FN_220_GLOBALS: &[usize] = &[2usize, 48usize, 36usize];
const FN_220_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 60usize, 1usize, 13usize, 3usize, 8usize, 183usize, 185usize];
const FN_221_GLOBALS: &[usize] = &[2usize];
const FN_221_CALLEES: &[usize] = &[0usize, 27usize, 1usize, 13usize, 4usize, 185usize];
const FN_222_GLOBALS: &[usize] = &[2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 81usize, 13usize, 2usize, 1usize, 3usize, 185usize, 1usize, 13usize, 186usize, 183usize];
const FN_223_GLOBALS: &[usize] = &[2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 104usize];
const FN_224_GLOBALS: &[usize] = &[2usize];
const FN_224_CALLEES: &[usize] = &[0usize];
const FN_225_GLOBALS: &[usize] = &[2usize, 8usize];
const FN_225_CALLEES: &[usize] = &[0usize, 64usize, 188usize, 65usize, 183usize, 79usize];
const FN_226_GLOBALS: &[usize] = &[2usize];
const FN_226_CALLEES: &[usize] = &[0usize, 188usize];
const FN_227_GLOBALS: &[usize] = &[2usize, 37usize, 48usize, 36usize, 35usize];
const FN_227_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 27usize, 60usize, 1usize, 78usize, 0usize, 0usize, 2usize];
const FN_228_GLOBALS: &[usize] = &[2usize];
const FN_228_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 3usize, 4usize, 7usize];
const FN_229_GLOBALS: &[usize] = &[2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 3usize];
const FN_230_GLOBALS: &[usize] = &[2usize];
const FN_230_CALLEES: &[usize] = &[0usize, 85usize, 183usize];
const FN_231_GLOBALS: &[usize] = &[2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 85usize, 183usize];
const FN_232_GLOBALS: &[usize] = &[2usize];
const FN_232_CALLEES: &[usize] = &[0usize, 85usize, 183usize];
const FN_233_GLOBALS: &[usize] = &[2usize];
const FN_233_CALLEES: &[usize] = &[0usize, 85usize, 183usize];
const FN_234_GLOBALS: &[usize] = &[2usize];
const FN_234_CALLEES: &[usize] = &[0usize, 43usize, 73usize, 183usize];
const FN_235_GLOBALS: &[usize] = &[2usize];
const FN_235_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 73usize];
const FN_236_GLOBALS: &[usize] = &[2usize];
const FN_236_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 13usize, 73usize];
const FN_237_GLOBALS: &[usize] = &[2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 6usize, 73usize];
const FN_238_GLOBALS: &[usize] = &[2usize];
const FN_238_CALLEES: &[usize] = &[0usize, 183usize, 7usize, 72usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_239_GLOBALS: &[usize] = &[2usize];
const FN_239_CALLEES: &[usize] = &[0usize, 183usize, 7usize, 72usize, 5usize, 3usize, 7usize, 4usize, 0usize, 8usize];
const FN_240_GLOBALS: &[usize] = &[2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 183usize, 3usize, 185usize];
const FN_241_GLOBALS: &[usize] = &[2usize];
const FN_241_CALLEES: &[usize] = &[0usize, 183usize, 165usize, 73usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 185usize, 95usize];
const FN_242_GLOBALS: &[usize] = &[2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 183usize, 73usize, 13usize, 1usize, 3usize, 185usize, 95usize];
const FN_243_GLOBALS: &[usize] = &[2usize];
const FN_243_CALLEES: &[usize] = &[0usize, 7usize, 183usize, 72usize, 165usize, 9usize, 4usize, 4usize];
const FN_244_GLOBALS: &[usize] = &[2usize];
const FN_244_CALLEES: &[usize] = &[0usize, 82usize, 98usize];
const FN_245_GLOBALS: &[usize] = &[2usize];
const FN_245_CALLEES: &[usize] = &[0usize, 183usize, 1usize, 96usize, 187usize, 80usize];
const FN_246_GLOBALS: &[usize] = &[2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 183usize, 72usize, 165usize, 9usize, 4usize, 13usize, 73usize, 10usize, 1usize];
const FN_247_GLOBALS: &[usize] = &[2usize];
const FN_247_CALLEES: &[usize] = &[0usize, 82usize, 101usize];
const FN_248_GLOBALS: &[usize] = &[2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 85usize, 183usize, 97usize, 187usize, 1usize, 96usize, 80usize];
const FN_249_GLOBALS: &[usize] = &[2usize];
const FN_249_CALLEES: &[usize] = &[0usize, 183usize];
const FN_250_GLOBALS: &[usize] = &[2usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_GLOBALS: &[usize] = &[2usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_GLOBALS: &[usize] = &[2usize];
const FN_252_CALLEES: &[usize] = &[0usize, 64usize];
const FN_253_GLOBALS: &[usize] = &[2usize];
const FN_253_CALLEES: &[usize] = &[0usize, 65usize, 183usize];
const FN_254_GLOBALS: &[usize] = &[2usize];
const FN_254_CALLEES: &[usize] = &[0usize, 183usize, 109usize];
const FN_255_GLOBALS: &[usize] = &[2usize];
const FN_255_CALLEES: &[usize] = &[0usize, 183usize, 104usize];
const FN_256_GLOBALS: &[usize] = &[2usize];
const FN_256_CALLEES: &[usize] = &[0usize, 183usize, 7usize, 5usize, 27usize, 1usize, 185usize];
const FN_257_GLOBALS: &[usize] = &[2usize];
const FN_257_CALLEES: &[usize] = &[0usize, 27usize, 183usize];
const FN_258_GLOBALS: &[usize] = &[2usize];
const FN_258_CALLEES: &[usize] = &[0usize, 26usize, 183usize];
const FN_259_GLOBALS: &[usize] = &[2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 13usize, 92usize, 3usize, 185usize];
const FN_260_GLOBALS: &[usize] = &[2usize];
const FN_260_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize];
const FN_261_GLOBALS: &[usize] = &[2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 178usize];
const FN_262_GLOBALS: &[usize] = &[2usize];
const FN_262_CALLEES: &[usize] = &[0usize, 165usize];
const FN_263_GLOBALS: &[usize] = &[2usize];
const FN_263_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 4usize, 3usize, 185usize];
const FN_264_GLOBALS: &[usize] = &[2usize];
const FN_264_CALLEES: &[usize] = &[0usize, 185usize];
const FN_265_GLOBALS: &[usize] = &[2usize];
const FN_265_CALLEES: &[usize] = &[0usize, 111usize];
const FN_266_GLOBALS: &[usize] = &[2usize, 1087usize, 1088usize];
const FN_266_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_267_GLOBALS: &[usize] = &[2usize];
const FN_267_CALLEES: &[usize] = &[0usize, 183usize, 165usize, 7usize, 4usize, 28usize, 5usize, 2usize, 27usize, 185usize, 1usize];
const FN_268_GLOBALS: &[usize] = &[2usize];
const FN_268_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 5usize, 7usize, 2usize, 114usize, 5usize, 185usize, 7usize];
const FN_269_GLOBALS: &[usize] = &[2usize];
const FN_269_CALLEES: &[usize] = &[0usize, 72usize, 0usize];
const FN_270_GLOBALS: &[usize] = &[2usize];
const FN_270_CALLEES: &[usize] = &[0usize, 0usize];
const FN_271_GLOBALS: &[usize] = &[2usize];
const FN_271_CALLEES: &[usize] = &[0usize, 183usize, 13usize, 3usize, 185usize];
const FN_272_GLOBALS: &[usize] = &[2usize];
const FN_272_CALLEES: &[usize] = &[0usize, 4usize, 27usize, 183usize, 112usize];
const FN_273_GLOBALS: &[usize] = &[2usize];
const FN_273_CALLEES: &[usize] = &[0usize, 4usize, 27usize, 183usize, 112usize, 13usize, 4usize, 3usize, 185usize, 1usize];
const FN_274_GLOBALS: &[usize] = &[2usize];
const FN_274_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 4usize, 3usize, 185usize];
const FN_275_GLOBALS: &[usize] = &[2usize, 1085usize];
const FN_275_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 113usize];
const FN_276_GLOBALS: &[usize] = &[2usize, 1087usize, 1088usize];
const FN_276_CALLEES: &[usize] = &[0usize, 72usize, 5usize, 3usize];
const FN_277_GLOBALS: &[usize] = &[2usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 180usize, 181usize, 177usize];
const FN_278_GLOBALS: &[usize] = &[2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 183usize, 4usize, 5usize, 2usize, 185usize];
const FN_279_GLOBALS: &[usize] = &[2usize, 116usize, 48usize, 117usize];
const FN_279_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 3usize, 185usize, 185usize];
const FN_280_GLOBALS: &[usize] = &[2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 183usize, 120usize];
const FN_281_GLOBALS: &[usize] = &[2usize, 116usize];
const FN_281_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize];
const FN_282_GLOBALS: &[usize] = &[2usize, 42usize, 43usize];
const FN_282_CALLEES: &[usize] = &[0usize, 60usize];
const FN_283_GLOBALS: &[usize] = &[2usize, 45usize, 46usize];
const FN_283_CALLEES: &[usize] = &[0usize, 60usize];
const FN_284_GLOBALS: &[usize] = &[2usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 269usize];
const FN_284_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_285_GLOBALS: &[usize] = &[2usize];
const FN_285_CALLEES: &[usize] = &[0usize, 2usize, 13usize, 183usize];
const FN_286_GLOBALS: &[usize] = &[2usize];
const FN_286_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 183usize, 4usize, 5usize, 2usize, 185usize, 1usize, 177usize, 12usize, 111usize, 107usize];
const FN_287_GLOBALS: &[usize] = &[2usize, 52usize, 54usize, 56usize, 53usize, 269usize, 48usize];
const FN_287_CALLEES: &[usize] = &[0usize, 183usize, 182usize, 120usize, 0usize, 185usize, 4usize, 13usize, 3usize, 185usize];
const FN_288_GLOBALS: &[usize] = &[2usize, 52usize, 48usize, 53usize];
const FN_288_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_289_GLOBALS: &[usize] = &[2usize, 1085usize, 1090usize];
const FN_289_CALLEES: &[usize] = &[0usize, 60usize, 62usize, 72usize, 5usize];
const FN_290_GLOBALS: &[usize] = &[2usize, 52usize, 54usize, 66usize, 48usize, 53usize];
const FN_290_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_291_GLOBALS: &[usize] = &[2usize];
const FN_291_CALLEES: &[usize] = &[0usize, 4usize, 74usize];
const FN_292_GLOBALS: &[usize] = &[2usize, 1085usize];
const FN_292_CALLEES: &[usize] = &[0usize, 60usize, 77usize];
const FN_293_GLOBALS: &[usize] = &[2usize, 202usize, 48usize, 269usize, 36usize, 177usize];
const FN_293_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 182usize, 120usize, 72usize, 113usize];
const FN_294_GLOBALS: &[usize] = &[2usize, 213usize];
const FN_294_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 129usize];
const FN_295_GLOBALS: &[usize] = &[2usize, 222usize, 251usize, 233usize, 270usize, 247usize, 253usize, 254usize, 260usize, 229usize, 230usize];
const FN_295_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 0usize, 60usize];
const FN_296_GLOBALS: &[usize] = &[2usize, 1085usize, 208usize, 214usize];
const FN_296_CALLEES: &[usize] = &[0usize, 60usize];
const FN_297_GLOBALS: &[usize] = &[2usize, 1085usize, 52usize, 59usize, 48usize, 269usize, 36usize, 37usize, 42usize, 43usize, 45usize, 46usize, 53usize, 60usize];
const FN_297_CALLEES: &[usize] = &[0usize, 60usize, 0usize, 183usize, 0usize, 2usize, 185usize];
const FN_298_GLOBALS: &[usize] = &[2usize];
const FN_298_CALLEES: &[usize] = &[0usize, 4usize, 75usize];
const FN_299_GLOBALS: &[usize] = &[2usize, 213usize, 123usize, 124usize, 214usize];
const FN_299_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_300_GLOBALS: &[usize] = &[2usize, 1085usize];
const FN_300_CALLEES: &[usize] = &[0usize, 60usize, 76usize];
const FN_301_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 42usize, 43usize, 45usize, 46usize, 36usize, 37usize, 59usize, 60usize, 52usize, 53usize, 1085usize, 27usize];
const FN_301_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 2usize, 0usize, 105usize, 62usize, 106usize];
const FN_302_GLOBALS: &[usize] = &[2usize];
const FN_302_CALLEES: &[usize] = &[0usize, 12usize, 183usize, 188usize];
const FN_303_GLOBALS: &[usize] = &[2usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize];
const FN_303_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_304_GLOBALS: &[usize] = &[2usize, 59usize, 48usize, 60usize];
const FN_304_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_305_GLOBALS: &[usize] = &[2usize, 56usize];
const FN_305_CALLEES: &[usize] = &[0usize, 4usize, 185usize, 7usize, 72usize, 183usize, 4usize, 2usize, 5usize, 2usize, 185usize];
const FN_306_GLOBALS: &[usize] = &[2usize, 48usize, 36usize, 37usize];
const FN_306_CALLEES: &[usize] = &[0usize, 13usize, 60usize, 3usize, 185usize];
const FN_307_GLOBALS: &[usize] = &[2usize, 59usize, 54usize, 48usize, 55usize, 1085usize, 60usize, 269usize];
const FN_307_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 120usize, 182usize, 62usize, 13usize, 3usize, 185usize];
const FN_308_GLOBALS: &[usize] = &[2usize, 48usize, 269usize];
const FN_308_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_309_GLOBALS: &[usize] = &[2usize, 1094usize, 1095usize, 1096usize];
const FN_309_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_310_GLOBALS: &[usize] = &[2usize];
const FN_310_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 144usize, 2usize, 4usize, 146usize, 119usize, 185usize];
const FN_311_GLOBALS: &[usize] = &[2usize];
const FN_311_CALLEES: &[usize] = &[0usize, 187usize, 183usize];
const FN_312_GLOBALS: &[usize] = &[2usize];
const FN_312_CALLEES: &[usize] = &[0usize, 183usize, 172usize];
const FN_313_GLOBALS: &[usize] = &[2usize, 1086usize];
const FN_313_CALLEES: &[usize] = &[0usize, 183usize, 13usize, 3usize, 185usize];
const FN_314_GLOBALS: &[usize] = &[2usize, 36usize, 48usize, 177usize, 269usize, 161usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 185usize, 3usize, 185usize];
const FN_315_GLOBALS: &[usize] = &[2usize, 48usize, 269usize];
const FN_315_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize];
const FN_316_GLOBALS: &[usize] = &[2usize];
const FN_316_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 110usize];
const FN_317_GLOBALS: &[usize] = &[2usize];
const FN_317_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 13usize, 4usize, 3usize, 185usize, 1usize];
const FN_318_GLOBALS: &[usize] = &[2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 183usize, 64usize, 84usize, 188usize, 120usize, 65usize, 122usize, 0usize];
const FN_319_GLOBALS: &[usize] = &[2usize, 218usize, 202usize, 161usize, 82usize];
const FN_319_CALLEES: &[usize] = &[0usize, 183usize, 120usize, 0usize, 185usize, 120usize, 72usize];
const FN_320_GLOBALS: &[usize] = &[2usize, 218usize, 178usize, 36usize, 48usize, 177usize, 161usize, 179usize, 82usize, 56usize];
const FN_320_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 73usize, 185usize, 185usize, 120usize, 183usize, 0usize, 4usize, 120usize];
const FN_321_GLOBALS: &[usize] = &[2usize, 1085usize, 48usize, 269usize, 60usize, 53usize, 177usize, 201usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 59usize, 52usize, 54usize, 66usize, 76usize, 55usize];
const FN_321_CALLEES: &[usize] = &[0usize, 117usize, 183usize, 13usize, 0usize, 60usize, 3usize, 116usize, 0usize, 177usize, 4usize, 3usize, 13usize, 4usize, 1usize, 185usize];
const FN_322_GLOBALS: &[usize] = &[2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 121usize, 178usize, 183usize, 2usize];
const FN_323_GLOBALS: &[usize] = &[2usize, 218usize, 178usize, 161usize, 179usize, 76usize, 77usize, 78usize];
const FN_323_CALLEES: &[usize] = &[0usize, 183usize, 13usize, 3usize, 4usize, 185usize, 120usize, 0usize, 185usize, 182usize, 120usize, 72usize];
const FN_324_GLOBALS: &[usize] = &[2usize, 218usize, 161usize, 76usize, 77usize, 178usize, 179usize, 78usize];
const FN_324_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 1usize, 4usize, 185usize, 120usize, 0usize, 185usize, 120usize, 72usize, 182usize, 14usize];
const FN_325_GLOBALS: &[usize] = &[2usize, 207usize];
const FN_325_CALLEES: &[usize] = &[0usize, 73usize, 183usize, 0usize];
const FN_326_GLOBALS: &[usize] = &[2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 183usize];
const FN_327_GLOBALS: &[usize] = &[2usize, 145usize, 171usize];
const FN_327_CALLEES: &[usize] = &[0usize, 0usize, 183usize, 13usize, 73usize, 3usize, 185usize];
const FN_328_GLOBALS: &[usize] = &[2usize, 147usize, 176usize];
const FN_328_CALLEES: &[usize] = &[0usize, 113usize, 121usize, 177usize, 183usize, 0usize, 185usize, 73usize, 0usize, 0usize];
const FN_329_GLOBALS: &[usize] = &[2usize];
const FN_329_CALLEES: &[usize] = &[0usize, 185usize, 183usize, 72usize, 13usize, 3usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_330_GLOBALS: &[usize] = &[2usize, 1086usize];
const FN_330_CALLEES: &[usize] = &[0usize, 13usize, 72usize, 3usize, 183usize, 28usize, 73usize, 2usize, 112usize, 113usize, 3usize, 2usize];
const FN_331_GLOBALS: &[usize] = &[2usize, 172usize, 132usize, 175usize, 270usize];
const FN_331_CALLEES: &[usize] = &[0usize, 183usize, 3usize, 124usize, 72usize, 113usize, 121usize, 177usize, 138usize, 2usize, 133usize, 125usize, 0usize, 60usize];
const FN_332_GLOBALS: &[usize] = &[2usize, 172usize, 132usize, 175usize];
const FN_332_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 183usize, 113usize, 3usize, 124usize, 113usize, 15usize, 177usize];
const FN_333_GLOBALS: &[usize] = &[2usize];
const FN_333_CALLEES: &[usize] = &[0usize, 183usize, 6usize];
const FN_334_GLOBALS: &[usize] = &[2usize, 213usize, 214usize];
const FN_334_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 13usize];
const FN_335_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 36usize, 27usize, 37usize, 28usize, 59usize, 60usize, 1085usize, 213usize, 52usize, 214usize, 53usize, 1092usize, 1087usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 60usize, 3usize, 74usize, 72usize, 0usize, 177usize, 4usize, 62usize, 75usize, 113usize, 1usize, 5usize, 2usize, 185usize];
const FN_336_GLOBALS: &[usize] = &[2usize];
const FN_336_CALLEES: &[usize] = &[0usize, 148usize, 183usize, 0usize];
const FN_337_GLOBALS: &[usize] = &[2usize];
const FN_337_CALLEES: &[usize] = &[0usize, 10usize, 150usize];
const FN_338_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 36usize, 37usize, 27usize, 28usize, 59usize, 60usize, 1085usize, 1092usize, 1087usize];
const FN_338_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 74usize, 62usize, 75usize, 72usize, 113usize, 5usize, 2usize];
const FN_339_GLOBALS: &[usize] = &[2usize, 218usize, 178usize, 36usize, 48usize, 177usize, 161usize, 179usize];
const FN_339_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 73usize, 185usize, 185usize, 137usize, 64usize, 84usize, 183usize, 188usize, 120usize, 12usize, 65usize, 182usize, 71usize];
const FN_340_GLOBALS: &[usize] = &[2usize];
const FN_340_CALLEES: &[usize] = &[0usize, 178usize, 183usize, 65usize, 120usize];
const FN_341_GLOBALS: &[usize] = &[2usize];
const FN_341_CALLEES: &[usize] = &[0usize, 130usize, 150usize];
const FN_342_GLOBALS: &[usize] = &[2usize];
const FN_342_CALLEES: &[usize] = &[0usize, 9usize, 150usize];
const FN_343_GLOBALS: &[usize] = &[2usize];
const FN_343_CALLEES: &[usize] = &[0usize, 84usize, 183usize, 188usize, 120usize, 12usize, 65usize, 182usize, 71usize];
const FN_344_GLOBALS: &[usize] = &[2usize];
const FN_344_CALLEES: &[usize] = &[0usize, 183usize, 65usize, 120usize];
const FN_345_GLOBALS: &[usize] = &[2usize, 56usize, 217usize, 202usize, 36usize, 48usize, 177usize, 269usize];
const FN_345_CALLEES: &[usize] = &[0usize, 102usize, 64usize, 183usize, 73usize, 13usize, 3usize, 185usize, 185usize, 7usize, 5usize, 130usize];
const FN_346_GLOBALS: &[usize] = &[2usize];
const FN_346_CALLEES: &[usize] = &[0usize, 136usize, 127usize, 183usize, 64usize, 9usize];
const FN_347_GLOBALS: &[usize] = &[2usize, 171usize];
const FN_347_CALLEES: &[usize] = &[0usize, 73usize, 183usize, 0usize, 72usize, 113usize, 122usize, 177usize, 142usize, 118usize];
const FN_348_GLOBALS: &[usize] = &[2usize, 135usize];
const FN_348_CALLEES: &[usize] = &[0usize, 3usize, 183usize, 72usize, 113usize, 122usize, 177usize, 142usize, 118usize];
const FN_349_GLOBALS: &[usize] = &[2usize, 133usize];
const FN_349_CALLEES: &[usize] = &[0usize, 73usize, 3usize, 183usize, 72usize, 113usize, 122usize, 177usize, 119usize, 111usize];
const FN_350_GLOBALS: &[usize] = &[2usize, 147usize];
const FN_350_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 72usize, 113usize, 11usize];
const FN_351_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 1085usize, 52usize, 53usize];
const FN_351_CALLEES: &[usize] = &[0usize, 117usize, 183usize, 13usize, 0usize, 60usize, 3usize, 116usize, 72usize, 112usize, 2usize, 177usize, 11usize, 4usize, 185usize];
const FN_352_GLOBALS: &[usize] = &[2usize, 269usize, 48usize, 1085usize, 54usize];
const FN_352_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 60usize, 3usize, 62usize, 185usize];
const FN_353_GLOBALS: &[usize] = &[2usize, 145usize, 154usize, 171usize, 188usize, 199usize, 206usize, 207usize, 222usize, 251usize, 233usize, 270usize, 236usize, 247usize, 253usize, 254usize, 260usize, 229usize, 230usize];
const FN_353_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 183usize, 121usize, 178usize, 0usize, 60usize, 132usize, 127usize, 140usize, 141usize, 113usize, 13usize, 177usize, 14usize];
const FN_354_GLOBALS: &[usize] = &[2usize, 48usize];
const FN_354_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_355_GLOBALS: &[usize] = &[2usize, 48usize, 54usize, 55usize];
const FN_355_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_356_GLOBALS: &[usize] = &[2usize, 60usize, 1085usize, 54usize, 55usize];
const FN_356_CALLEES: &[usize] = &[0usize, 60usize, 0usize, 183usize, 0usize, 62usize, 0usize];
const FN_357_GLOBALS: &[usize] = &[2usize, 53usize];
const FN_357_CALLEES: &[usize] = &[0usize, 60usize, 0usize, 183usize, 0usize];
const FN_358_GLOBALS: &[usize] = &[2usize, 177usize];
const FN_358_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 60usize, 76usize, 183usize, 121usize, 178usize, 127usize, 140usize, 141usize, 128usize, 113usize, 2usize];
const FN_359_GLOBALS: &[usize] = &[2usize, 146usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 72usize, 165usize, 3usize, 185usize];
const FN_360_GLOBALS: &[usize] = &[2usize, 172usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 124usize, 72usize, 113usize, 122usize, 177usize, 0usize, 165usize, 3usize, 185usize];
const FN_361_GLOBALS: &[usize] = &[2usize, 171usize, 145usize, 172usize];
const FN_361_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 123usize, 113usize, 113usize, 73usize, 0usize, 72usize, 122usize, 177usize, 0usize, 185usize, 124usize, 165usize, 3usize, 185usize];
const FN_362_GLOBALS: &[usize] = &[2usize, 52usize];
const FN_362_CALLEES: &[usize] = &[0usize, 128usize, 177usize, 183usize, 178usize, 139usize, 65usize, 120usize, 136usize, 2usize, 133usize, 132usize, 134usize, 0usize, 185usize, 6usize];
const FN_363_GLOBALS: &[usize] = &[2usize];
const FN_363_CALLEES: &[usize] = &[0usize, 112usize, 183usize, 120usize, 126usize, 149usize, 178usize, 113usize, 15usize, 0usize];
const FN_364_GLOBALS: &[usize] = &[2usize, 147usize, 176usize];
const FN_364_CALLEES: &[usize] = &[0usize, 112usize, 183usize, 120usize, 121usize, 177usize, 178usize, 0usize, 60usize, 113usize, 182usize, 126usize, 149usize, 2usize, 15usize, 0usize];
const FN_365_GLOBALS: &[usize] = &[2usize, 356usize, 50usize, 51usize, 145usize, 154usize, 171usize, 188usize, 199usize, 206usize, 207usize];
const FN_365_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 120usize, 0usize, 4usize, 182usize, 185usize, 116usize, 72usize, 122usize, 177usize, 127usize, 11usize, 121usize, 60usize, 132usize, 117usize, 2usize];
const FN_366_GLOBALS: &[usize] = &[2usize, 202usize];
const FN_366_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 182usize, 120usize, 0usize, 185usize, 72usize, 2usize, 4usize, 13usize, 3usize, 13usize, 4usize, 185usize, 12usize, 138usize];
const FN_367_GLOBALS: &[usize] = &[2usize, 1095usize, 1096usize];
const FN_367_CALLEES: &[usize] = &[0usize, 183usize, 3usize, 5usize, 165usize, 0usize];
const FN_368_GLOBALS: &[usize] = &[2usize];
const FN_368_CALLEES: &[usize] = &[0usize, 1usize, 177usize];
const FN_369_GLOBALS: &[usize] = &[2usize, 135usize];
const FN_369_CALLEES: &[usize] = &[0usize, 73usize, 3usize, 183usize, 72usize, 113usize, 122usize, 177usize, 142usize, 152usize];
const FN_370_GLOBALS: &[usize] = &[2usize, 1094usize, 147usize, 144usize, 169usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 183usize, 5usize, 151usize, 0usize, 113usize, 1usize, 124usize, 135usize];
const FN_371_GLOBALS: &[usize] = &[2usize, 217usize, 202usize, 36usize, 48usize, 177usize, 269usize];
const FN_371_CALLEES: &[usize] = &[0usize, 73usize, 13usize, 3usize, 185usize, 4usize, 185usize];
const FN_372_GLOBALS: &[usize] = &[2usize];
const FN_372_CALLEES: &[usize] = &[0usize, 113usize, 183usize, 182usize, 120usize, 147usize, 27usize, 4usize, 165usize];
const FN_373_GLOBALS: &[usize] = &[2usize];
const FN_373_CALLEES: &[usize] = &[0usize, 183usize];
const FN_374_GLOBALS: &[usize] = &[2usize];
const FN_374_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 27usize, 183usize, 5usize, 185usize];
const FN_375_GLOBALS: &[usize] = &[2usize];
const FN_375_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 177usize, 12usize, 183usize, 3usize, 185usize];
const FN_376_GLOBALS: &[usize] = &[2usize, 94usize, 631usize, 76usize, 99usize, 630usize, 96usize, 77usize, 56usize, 95usize];
const FN_376_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 185usize, 13usize, 4usize, 7usize, 72usize, 5usize, 2usize, 185usize, 3usize];
const FN_377_GLOBALS: &[usize] = &[2usize, 94usize, 631usize, 76usize, 99usize, 630usize, 96usize, 52usize, 54usize, 56usize, 55usize, 53usize, 95usize, 77usize];
const FN_377_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 176usize, 177usize, 27usize, 183usize, 4usize, 73usize, 112usize, 102usize, 4usize, 185usize];
const FN_378_GLOBALS: &[usize] = &[2usize, 56usize];
const FN_378_CALLEES: &[usize] = &[0usize, 13usize, 112usize, 102usize, 123usize, 3usize, 185usize, 189usize, 183usize, 4usize, 113usize];
const FN_379_GLOBALS: &[usize] = &[2usize, 48usize, 269usize];
const FN_379_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 72usize];
const FN_380_GLOBALS: &[usize] = &[2usize, 82usize];
const FN_380_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 17usize];
const FN_381_GLOBALS: &[usize] = &[2usize, 346usize, 347usize, 367usize, 368usize, 54usize, 55usize, 365usize, 76usize, 77usize, 366usize, 372usize, 59usize];
const FN_381_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 0usize, 3usize, 17usize];
const FN_382_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 42usize, 43usize, 45usize, 46usize, 36usize, 37usize, 59usize, 60usize, 52usize, 53usize, 241usize, 270usize, 272usize, 160usize, 366usize, 372usize, 249usize, 257usize, 263usize, 227usize, 232usize, 82usize];
const FN_382_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 60usize, 1usize, 2usize, 0usize, 17usize, 72usize, 165usize, 3usize, 3usize, 4usize, 185usize];
const FN_383_GLOBALS: &[usize] = &[2usize, 229usize, 230usize, 82usize, 59usize, 233usize, 247usize, 253usize, 254usize, 260usize, 100usize];
const FN_383_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 185usize, 18usize, 3usize, 3usize];
const FN_384_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 42usize, 43usize, 45usize, 46usize, 59usize, 60usize, 52usize, 53usize, 36usize, 37usize, 233usize, 61usize, 235usize, 234usize, 270usize, 271usize, 229usize, 230usize, 253usize, 247usize, 248usize, 254usize, 255usize, 260usize, 261usize];
const FN_384_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 1usize, 0usize, 18usize, 3usize, 8usize, 3usize];
const FN_385_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 42usize, 43usize, 45usize, 46usize, 36usize, 37usize, 59usize, 60usize, 52usize, 53usize, 1085usize, 229usize, 230usize, 82usize, 233usize, 247usize, 254usize, 260usize, 253usize, 27usize];
const FN_385_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 60usize, 1usize, 2usize, 0usize, 105usize, 17usize, 3usize, 62usize, 106usize, 185usize];
const FN_386_GLOBALS: &[usize] = &[2usize, 233usize, 59usize, 61usize, 235usize, 236usize, 237usize];
const FN_386_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 18usize, 3usize, 3usize, 2usize, 0usize, 13usize, 13usize, 4usize, 185usize];
const FN_387_GLOBALS: &[usize] = &[2usize, 223usize, 251usize, 252usize, 222usize, 82usize, 224usize, 225usize, 226usize, 227usize, 59usize];
const FN_387_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 185usize, 0usize, 13usize, 16usize, 153usize, 13usize, 3usize, 3usize, 17usize, 7usize, 5usize, 6usize, 185usize];
const FN_388_GLOBALS: &[usize] = &[2usize];
const FN_388_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 183usize, 3usize, 185usize];
const FN_389_GLOBALS: &[usize] = &[2usize, 222usize, 251usize, 82usize, 224usize, 225usize, 226usize];
const FN_389_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 0usize, 185usize, 1usize, 2usize, 16usize, 0usize, 13usize, 163usize, 19usize, 7usize, 112usize, 113usize, 155usize, 6usize, 5usize];
const FN_390_GLOBALS: &[usize] = &[2usize, 229usize, 230usize, 101usize, 233usize, 247usize, 253usize, 254usize, 260usize, 100usize];
const FN_390_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 13usize, 3usize, 13usize, 4usize, 185usize];
const FN_391_GLOBALS: &[usize] = &[2usize, 251usize, 222usize, 224usize, 82usize, 252usize, 223usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 4usize, 4usize, 185usize];
const FN_392_GLOBALS: &[usize] = &[2usize];
const FN_392_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 183usize, 176usize, 177usize, 2usize, 1usize, 185usize];
const FN_393_GLOBALS: &[usize] = &[2usize, 225usize, 226usize];
const FN_393_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 183usize, 0usize, 185usize, 0usize, 13usize, 16usize, 153usize, 111usize, 28usize, 110usize, 3usize, 4usize, 185usize];
const FN_394_GLOBALS: &[usize] = &[2usize, 207usize, 145usize, 135usize, 270usize];
const FN_394_CALLEES: &[usize] = &[0usize, 153usize, 140usize, 183usize, 13usize, 29usize, 73usize, 0usize, 72usize, 113usize, 121usize, 177usize, 178usize, 0usize, 185usize, 5usize, 125usize, 60usize, 131usize, 5usize, 3usize, 4usize, 28usize, 112usize, 4usize, 3usize, 185usize, 1usize, 158usize, 118usize, 141usize];
const FN_395_GLOBALS: &[usize] = &[2usize, 135usize, 207usize];
const FN_395_CALLEES: &[usize] = &[0usize, 3usize, 183usize, 73usize, 0usize, 72usize, 113usize, 122usize, 177usize, 16usize];
const FN_396_GLOBALS: &[usize] = &[2usize];
const FN_396_CALLEES: &[usize] = &[0usize, 112usize];
const FN_397_GLOBALS: &[usize] = &[2usize];
const FN_397_CALLEES: &[usize] = &[0usize, 156usize, 183usize, 18usize, 164usize, 19usize, 162usize, 20usize];
const FN_398_GLOBALS: &[usize] = &[2usize, 350usize, 1085usize, 308usize, 309usize, 123usize, 62usize, 172usize, 132usize, 175usize, 207usize, 213usize, 214usize, 97usize, 76usize, 78usize, 77usize, 98usize, 124usize];
const FN_398_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 30usize, 2usize, 183usize, 60usize, 77usize, 31usize, 185usize, 3usize, 72usize, 113usize, 73usize, 0usize, 122usize, 177usize, 178usize, 132usize, 134usize, 0usize, 185usize, 4usize, 121usize, 28usize, 110usize];
const FN_399_GLOBALS: &[usize] = &[2usize, 222usize, 82usize, 233usize, 101usize, 346usize, 605usize, 59usize, 60usize, 235usize, 241usize, 232usize, 242usize, 234usize, 223usize];
const FN_399_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 112usize, 4usize, 66usize, 185usize];
const FN_400_GLOBALS: &[usize] = &[2usize];
const FN_400_CALLEES: &[usize] = &[0usize, 111usize];
const FN_401_GLOBALS: &[usize] = &[2usize];
const FN_401_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 3usize, 27usize, 4usize, 28usize, 4usize, 185usize, 1usize, 30usize, 14usize, 111usize, 115usize, 145usize, 31usize, 2usize, 0usize, 165usize];
const FN_402_GLOBALS: &[usize] = &[2usize];
const FN_402_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 118usize, 116usize, 3usize, 185usize, 183usize];
const FN_403_GLOBALS: &[usize] = &[2usize];
const FN_403_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 116usize, 157usize, 4usize, 185usize];
const FN_404_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 347usize, 42usize, 43usize, 45usize, 46usize, 59usize, 60usize, 52usize, 53usize, 36usize, 37usize];
const FN_404_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 1usize, 2usize, 0usize];
const FN_405_GLOBALS: &[usize] = &[2usize, 270usize, 271usize, 233usize, 100usize, 101usize, 234usize];
const FN_405_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 0usize, 60usize, 2usize, 3usize, 118usize, 7usize, 5usize, 115usize, 185usize, 13usize, 3usize, 66usize, 4usize, 13usize, 67usize];
const FN_406_GLOBALS: &[usize] = &[2usize, 270usize];
const FN_406_CALLEES: &[usize] = &[0usize, 116usize, 183usize, 73usize, 142usize, 153usize, 5usize, 177usize, 178usize, 125usize, 0usize, 60usize, 113usize, 121usize, 132usize, 5usize, 3usize, 13usize, 7usize, 5usize, 115usize, 185usize, 3usize];
const FN_407_GLOBALS: &[usize] = &[2usize];
const FN_407_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 115usize, 118usize, 3usize, 117usize, 116usize, 28usize, 154usize, 16usize, 111usize, 6usize, 185usize];
const FN_408_GLOBALS: &[usize] = &[2usize];
const FN_408_CALLEES: &[usize] = &[0usize, 30usize, 14usize, 116usize, 27usize, 183usize, 143usize, 31usize, 2usize, 0usize, 4usize, 185usize];
const FN_409_GLOBALS: &[usize] = &[2usize];
const FN_409_CALLEES: &[usize] = &[0usize, 30usize, 14usize, 27usize, 183usize, 31usize, 2usize, 0usize, 4usize, 185usize];
const FN_410_GLOBALS: &[usize] = &[2usize];
const FN_410_CALLEES: &[usize] = &[0usize, 160usize, 7usize, 4usize, 27usize, 183usize, 0usize, 4usize, 0usize, 30usize, 32usize, 2usize, 13usize, 31usize, 3usize, 185usize, 146usize];
const FN_411_GLOBALS: &[usize] = &[2usize];
const FN_411_CALLEES: &[usize] = &[0usize, 160usize, 13usize, 30usize, 2usize, 183usize, 14usize, 0usize, 4usize, 27usize, 31usize, 185usize, 3usize];
const FN_412_GLOBALS: &[usize] = &[2usize];
const FN_412_CALLEES: &[usize] = &[0usize, 161usize, 30usize, 13usize, 31usize, 183usize, 27usize, 14usize, 32usize, 2usize, 0usize, 185usize, 3usize, 118usize, 146usize];
const FN_413_GLOBALS: &[usize] = &[2usize];
const FN_413_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 112usize];
const FN_414_GLOBALS: &[usize] = &[2usize];
const FN_414_CALLEES: &[usize] = &[0usize, 0usize, 148usize, 13usize, 141usize, 147usize, 4usize, 183usize, 3usize, 185usize, 4usize, 21usize, 160usize, 30usize, 31usize, 27usize, 2usize];
const FN_415_GLOBALS: &[usize] = &[2usize, 269usize, 48usize];
const FN_415_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize];
const FN_416_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 36usize, 37usize, 42usize, 43usize, 45usize, 46usize, 52usize, 53usize, 59usize, 60usize, 233usize, 234usize];
const FN_416_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 0usize, 60usize, 1usize, 2usize, 0usize, 13usize, 4usize, 155usize, 185usize];
const FN_417_GLOBALS: &[usize] = &[2usize];
const FN_417_CALLEES: &[usize] = &[0usize, 158usize, 13usize, 183usize, 118usize, 4usize, 185usize, 141usize];
const FN_418_GLOBALS: &[usize] = &[2usize];
const FN_418_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 30usize, 13usize, 31usize, 183usize, 27usize, 3usize, 185usize, 111usize, 2usize, 4usize, 8usize];
const FN_419_GLOBALS: &[usize] = &[2usize];
const FN_419_CALLEES: &[usize] = &[0usize, 160usize, 27usize, 183usize, 13usize, 3usize, 30usize, 14usize, 0usize, 2usize, 0usize, 31usize, 111usize, 185usize];
const FN_420_GLOBALS: &[usize] = &[2usize];
const FN_420_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 111usize];
const FN_421_GLOBALS: &[usize] = &[2usize];
const FN_421_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 112usize, 111usize, 0usize];
const FN_422_GLOBALS: &[usize] = &[2usize, 251usize, 82usize, 233usize, 101usize, 346usize, 605usize, 235usize, 241usize, 232usize, 242usize, 234usize, 252usize];
const FN_422_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 67usize, 4usize, 66usize, 185usize];
const FN_423_GLOBALS: &[usize] = &[2usize, 251usize, 82usize, 225usize, 227usize, 226usize, 233usize, 101usize, 346usize, 605usize, 235usize, 281usize, 241usize, 232usize, 242usize, 283usize, 56usize, 369usize, 348usize, 349usize, 282usize, 234usize, 252usize];
const FN_423_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 183usize, 4usize, 4usize, 67usize, 66usize, 185usize];
const FN_424_GLOBALS: &[usize] = &[2usize, 207usize, 145usize, 135usize];
const FN_424_CALLEES: &[usize] = &[0usize, 183usize, 140usize, 73usize, 0usize, 72usize, 113usize, 121usize, 177usize, 178usize, 0usize, 185usize, 131usize, 111usize];
const FN_425_GLOBALS: &[usize] = &[2usize, 59usize];
const FN_425_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 3usize, 17usize];
const FN_426_GLOBALS: &[usize] = &[2usize, 346usize, 605usize];
const FN_426_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize];
const FN_427_GLOBALS: &[usize] = &[2usize, 56usize];
const FN_427_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize];
const FN_428_GLOBALS: &[usize] = &[2usize, 251usize];
const FN_428_CALLEES: &[usize] = &[0usize, 7usize, 183usize, 0usize, 13usize, 5usize, 116usize, 117usize, 3usize, 28usize, 73usize, 5usize, 177usize, 125usize, 0usize, 60usize];
const FN_429_GLOBALS: &[usize] = &[2usize, 1085usize, 270usize];
const FN_429_CALLEES: &[usize] = &[0usize, 72usize, 60usize, 62usize, 183usize, 142usize, 113usize, 121usize, 177usize, 125usize, 0usize];
const FN_430_GLOBALS: &[usize] = &[2usize];
const FN_430_CALLEES: &[usize] = &[0usize, 9usize, 10usize];
const FN_431_GLOBALS: &[usize] = &[2usize, 235usize, 61usize];
const FN_431_CALLEES: &[usize] = &[0usize, 150usize, 183usize, 3usize, 2usize, 0usize, 185usize, 20usize, 149usize, 0usize];
const FN_432_GLOBALS: &[usize] = &[2usize, 270usize, 251usize, 222usize, 224usize, 225usize, 226usize, 233usize, 234usize, 100usize, 82usize, 235usize, 61usize];
const FN_432_CALLEES: &[usize] = &[0usize, 5usize, 177usize, 183usize, 178usize, 125usize, 0usize, 185usize, 72usize, 2usize, 4usize, 22usize, 2usize, 16usize, 0usize, 13usize, 18usize, 165usize, 3usize, 20usize, 149usize, 0usize];
const FN_433_GLOBALS: &[usize] = &[2usize];
const FN_433_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 156usize];
const FN_434_GLOBALS: &[usize] = &[2usize];
const FN_434_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 120usize, 64usize, 1usize, 17usize];
const FN_435_GLOBALS: &[usize] = &[2usize];
const FN_435_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 120usize, 64usize, 1usize, 17usize, 144usize];
const FN_436_GLOBALS: &[usize] = &[2usize];
const FN_436_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 120usize, 64usize, 1usize, 149usize];
const FN_437_GLOBALS: &[usize] = &[2usize];
const FN_437_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 120usize, 64usize, 0usize, 1usize, 151usize];
const FN_438_GLOBALS: &[usize] = &[2usize];
const FN_438_CALLEES: &[usize] = &[0usize, 65usize, 183usize, 120usize, 64usize, 0usize, 1usize, 151usize, 177usize, 182usize, 178usize, 159usize, 165usize, 167usize, 166usize];
const FN_439_GLOBALS: &[usize] = &[2usize, 217usize, 202usize];
const FN_439_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 185usize, 13usize, 120usize, 17usize, 138usize];
const FN_440_GLOBALS: &[usize] = &[2usize];
const FN_440_CALLEES: &[usize] = &[0usize, 156usize, 183usize, 120usize, 149usize, 17usize];
const FN_441_GLOBALS: &[usize] = &[2usize];
const FN_441_CALLEES: &[usize] = &[0usize, 151usize, 177usize, 183usize, 182usize, 120usize, 178usize, 159usize, 17usize, 165usize, 167usize, 166usize];
const FN_442_GLOBALS: &[usize] = &[2usize];
const FN_442_CALLEES: &[usize] = &[0usize, 1usize, 106usize, 154usize, 183usize, 120usize, 17usize, 144usize];
const FN_443_GLOBALS: &[usize] = &[2usize, 100usize, 101usize];
const FN_443_CALLEES: &[usize] = &[0usize, 1usize, 106usize, 154usize, 183usize, 120usize, 0usize, 185usize, 2usize, 13usize, 17usize, 155usize];
const FN_444_GLOBALS: &[usize] = &[2usize, 222usize, 251usize, 346usize, 56usize];
const FN_444_CALLEES: &[usize] = &[0usize, 1usize, 106usize, 154usize, 183usize, 120usize, 0usize, 185usize, 155usize, 2usize, 17usize, 73usize, 23usize];
const FN_445_GLOBALS: &[usize] = &[2usize, 147usize, 133usize, 52usize];
const FN_445_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 2usize, 4usize, 0usize, 113usize, 122usize, 177usize, 126usize, 3usize, 0usize, 185usize, 11usize];
const FN_446_GLOBALS: &[usize] = &[2usize, 145usize, 131usize, 172usize, 132usize, 175usize];
const FN_446_CALLEES: &[usize] = &[0usize, 0usize, 183usize, 3usize, 158usize];
const FN_447_GLOBALS: &[usize] = &[2usize, 145usize, 131usize];
const FN_447_CALLEES: &[usize] = &[0usize, 73usize, 0usize];
const FN_448_GLOBALS: &[usize] = &[2usize];
const FN_448_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 28usize, 183usize, 2usize, 1usize, 185usize];
const FN_449_GLOBALS: &[usize] = &[2usize, 145usize, 156usize, 171usize, 72usize];
const FN_449_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 13usize, 72usize, 28usize, 165usize, 3usize, 73usize, 27usize, 113usize, 121usize, 177usize, 178usize, 0usize, 185usize, 185usize];
const FN_450_GLOBALS: &[usize] = &[2usize, 66usize];
const FN_450_CALLEES: &[usize] = &[0usize, 183usize, 125usize, 13usize, 14usize, 3usize, 0usize, 28usize, 165usize, 72usize, 185usize, 1usize, 156usize, 157usize, 175usize, 159usize, 177usize, 112usize, 4usize, 27usize];
const FN_451_GLOBALS: &[usize] = &[2usize];
const FN_451_CALLEES: &[usize] = &[0usize, 183usize, 126usize, 177usize, 5usize];
const FN_452_GLOBALS: &[usize] = &[2usize, 72usize, 171usize, 145usize, 156usize, 66usize];
const FN_452_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 0usize, 13usize, 73usize, 123usize, 116usize, 117usize, 0usize, 72usize, 113usize, 121usize, 177usize, 178usize, 0usize, 60usize, 1usize, 156usize, 3usize, 185usize, 157usize, 175usize, 159usize];
const FN_453_GLOBALS: &[usize] = &[2usize];
const FN_453_CALLEES: &[usize] = &[0usize, 11usize, 178usize, 177usize, 183usize, 182usize, 120usize, 8usize];
const FN_454_GLOBALS: &[usize] = &[2usize, 213usize, 222usize, 251usize];
const FN_454_CALLEES: &[usize] = &[0usize, 125usize, 183usize, 0usize, 60usize, 17usize, 144usize, 177usize, 8usize, 7usize, 5usize];
const FN_455_GLOBALS: &[usize] = &[2usize, 222usize, 213usize];
const FN_455_CALLEES: &[usize] = &[0usize, 177usize, 60usize, 183usize, 176usize, 126usize];
const FN_456_GLOBALS: &[usize] = &[2usize, 251usize, 222usize];
const FN_456_CALLEES: &[usize] = &[0usize, 126usize, 177usize, 183usize, 127usize, 64usize, 151usize, 159usize, 165usize, 167usize, 182usize, 120usize, 166usize, 72usize, 24usize, 176usize, 9usize, 10usize, 25usize, 17usize, 144usize, 9usize, 10usize];
const FN_457_GLOBALS: &[usize] = &[2usize, 213usize, 379usize, 214usize, 123usize, 56usize, 62usize, 97usize, 78usize, 98usize, 52usize, 54usize, 66usize, 610usize, 55usize, 381usize, 380usize, 53usize, 124usize];
const FN_457_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 183usize, 13usize, 3usize, 67usize, 4usize, 68usize, 6usize, 185usize];
const FN_458_GLOBALS: &[usize] = &[2usize, 251usize, 222usize];
const FN_458_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 24usize, 176usize, 9usize, 182usize, 120usize, 10usize];
const FN_459_GLOBALS: &[usize] = &[2usize, 222usize, 213usize, 214usize];
const FN_459_CALLEES: &[usize] = &[0usize, 72usize, 183usize, 24usize, 176usize, 9usize, 182usize, 120usize, 10usize, 0usize, 185usize, 129usize, 127usize];
const FN_460_GLOBALS: &[usize] = &[2usize, 1085usize, 222usize, 272usize, 245usize, 269usize, 273usize, 355usize, 357usize, 372usize];
const FN_460_CALLEES: &[usize] = &[0usize, 60usize];
const FN_461_GLOBALS: &[usize] = &[2usize, 1090usize, 1085usize];
const FN_461_CALLEES: &[usize] = &[0usize, 185usize, 183usize, 72usize, 2usize, 62usize, 4usize];
const FN_462_GLOBALS: &[usize] = &[2usize];
const FN_462_CALLEES: &[usize] = &[0usize, 27usize, 183usize, 110usize];
const FN_463_GLOBALS: &[usize] = &[2usize];
const FN_463_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 185usize];
const FN_464_GLOBALS: &[usize] = &[2usize, 100usize, 101usize, 36usize, 37usize, 52usize, 53usize, 27usize, 28usize, 76usize, 77usize, 123usize, 124usize, 245usize, 246usize, 94usize, 95usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 48usize, 269usize];
const FN_464_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 60usize, 120usize, 182usize];
const FN_465_GLOBALS: &[usize] = &[2usize, 50usize, 51usize];
const FN_465_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 120usize, 0usize, 28usize, 182usize, 1usize, 11usize, 4usize, 13usize, 4usize, 3usize, 185usize];
const FN_466_GLOBALS: &[usize] = &[2usize, 104usize, 63usize, 93usize, 125usize, 49usize, 56usize, 217usize, 356usize, 213usize, 214usize];
const FN_466_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 120usize, 0usize, 22usize, 13usize, 28usize, 0usize, 1usize, 0usize, 102usize, 2usize, 0usize, 60usize, 0usize, 7usize];
const FN_467_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 1090usize, 40usize, 41usize, 105usize, 106usize, 59usize, 57usize, 49usize, 52usize, 27usize, 36usize];
const FN_467_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 183usize, 0usize, 178usize, 182usize, 120usize, 1usize, 28usize, 60usize, 0usize, 4usize, 72usize, 2usize, 3usize, 162usize, 21usize, 0usize, 1usize, 0usize, 161usize, 1usize, 11usize, 22usize, 13usize, 185usize];
const FN_468_GLOBALS: &[usize] = &[2usize, 54usize, 48usize, 55usize, 1085usize];
const FN_468_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 22usize, 62usize, 13usize, 160usize, 182usize, 120usize];
const FN_469_GLOBALS: &[usize] = &[2usize, 76usize, 27usize, 54usize, 48usize, 55usize, 78usize];
const FN_469_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 182usize, 120usize, 22usize, 1usize, 11usize];
const FN_470_GLOBALS: &[usize] = &[2usize, 58usize];
const FN_470_CALLEES: &[usize] = &[0usize, 13usize, 183usize, 2usize, 0usize, 28usize, 1usize, 13usize, 4usize, 3usize, 185usize, 13usize];
const FN_471_GLOBALS: &[usize] = &[2usize, 50usize, 51usize];
const FN_471_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 0usize, 60usize, 13usize, 182usize, 120usize, 1usize, 13usize, 4usize, 3usize, 185usize];
const FN_472_GLOBALS: &[usize] = &[2usize];
const FN_472_CALLEES: &[usize] = &[0usize, 126usize, 177usize, 183usize, 0usize, 13usize, 8usize, 7usize];
const FN_473_GLOBALS: &[usize] = &[2usize, 104usize, 63usize, 93usize, 125usize, 217usize, 356usize];
const FN_473_CALLEES: &[usize] = &[0usize, 183usize, 28usize];
const FN_474_GLOBALS: &[usize] = &[2usize];
const FN_474_CALLEES: &[usize] = &[0usize, 183usize];
const FN_475_GLOBALS: &[usize] = &[2usize, 269usize, 48usize];
const FN_475_CALLEES: &[usize] = &[0usize, 183usize, 120usize, 1usize, 0usize, 60usize, 182usize];
const FN_476_GLOBALS: &[usize] = &[2usize, 41usize, 106usize];
const FN_476_CALLEES: &[usize] = &[0usize, 28usize, 183usize, 182usize, 120usize];
const FN_477_GLOBALS: &[usize] = &[2usize, 251usize, 82usize, 233usize, 101usize, 346usize, 605usize, 59usize, 60usize, 235usize, 234usize, 252usize];
const FN_477_CALLEES: &[usize] = &[0usize, 143usize, 64usize, 13usize, 3usize, 183usize, 112usize, 4usize, 68usize, 185usize];
const FN_478_GLOBALS: &[usize] = &[2usize, 251usize, 1090usize];
const FN_478_CALLEES: &[usize] = &[0usize, 72usize, 112usize, 183usize, 5usize, 24usize, 176usize, 9usize, 10usize, 0usize, 179usize];
const FN_479_GLOBALS: &[usize] = &[2usize, 202usize];
const FN_479_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 182usize, 120usize, 0usize, 28usize, 13usize, 3usize, 13usize, 4usize, 185usize, 12usize, 1usize];
const FN_480_GLOBALS: &[usize] = &[2usize, 50usize, 51usize];
const FN_480_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 2usize, 28usize, 1usize, 182usize, 120usize, 13usize, 3usize, 4usize, 185usize, 29usize, 133usize, 164usize];
const FN_481_GLOBALS: &[usize] = &[2usize, 48usize, 269usize, 36usize, 177usize];
const FN_481_CALLEES: &[usize] = &[0usize, 2usize, 183usize, 138usize, 139usize, 2usize, 182usize, 120usize, 1usize, 110usize, 0usize, 60usize, 0usize, 11usize, 177usize, 13usize, 8usize];
const FN_482_GLOBALS: &[usize] = &[2usize, 213usize, 222usize, 251usize, 1090usize, 214usize];
const FN_482_CALLEES: &[usize] = &[0usize, 183usize, 0usize, 185usize, 129usize, 127usize, 126usize, 149usize, 177usize, 125usize, 72usize, 112usize, 147usize, 182usize, 120usize, 27usize, 5usize, 24usize, 176usize, 9usize, 10usize, 26usize, 0usize, 177usize, 179usize];
const FN_483_GLOBALS: &[usize] = &[2usize];
const FN_483_CALLEES: &[usize] = &[0usize, 183usize];
const FN_484_GLOBALS: &[usize] = &[2usize, 356usize];
const FN_484_CALLEES: &[usize] = &[0usize, 183usize, 147usize, 27usize, 4usize, 5usize, 139usize, 5usize, 177usize, 11usize, 8usize, 2usize, 138usize];
const FN_485_GLOBALS: &[usize] = &[2usize, 356usize, 56usize, 217usize];
const FN_485_CALLEES: &[usize] = &[0usize, 134usize, 2usize, 13usize, 3usize, 102usize, 4usize, 185usize, 29usize, 183usize, 0usize, 28usize, 163usize, 2usize, 138usize, 139usize, 2usize, 182usize, 120usize, 13usize];
const FN_486_GLOBALS: &[usize] = &[2usize];
const FN_486_CALLEES: &[usize] = &[0usize, 106usize, 181usize, 105usize];
const FN_487_GLOBALS: &[usize] = &[2usize];
const FN_487_CALLEES: &[usize] = &[0usize, 1usize, 133usize, 183usize, 164usize];
const FN_488_GLOBALS: &[usize] = &[2usize];
const FN_488_CALLEES: &[usize] = &[0usize, 108usize, 180usize, 107usize, 183usize];
const FN_489_CALLEES: &[usize] = &[183usize];
const FN_511_CALLEES: &[usize] = &[183usize];
const FN_512_CALLEES: &[usize] = &[183usize];
const FN_515_CALLEES: &[usize] = &[183usize];
const FN_518_CALLEES: &[usize] = &[171usize];
const FN_520_CALLEES: &[usize] = &[183usize];
const FN_523_CALLEES: &[usize] = &[183usize];
const FN_532_CALLEES: &[usize] = &[183usize];
const FN_533_CALLEES: &[usize] = &[183usize];
const FN_536_CALLEES: &[usize] = &[183usize];
const FN_538_CALLEES: &[usize] = &[183usize];
const FN_539_CALLEES: &[usize] = &[183usize];
const FN_541_CALLEES: &[usize] = &[183usize];
const FN_542_CALLEES: &[usize] = &[183usize];
const FN_543_CALLEES: &[usize] = &[185usize];
const FN_545_CALLEES: &[usize] = &[184usize];
const FN_546_CALLEES: &[usize] = &[183usize];
const FN_548_CALLEES: &[usize] = &[183usize];
const FN_552_GLOBALS: &[usize] = &[2usize];
const FN_552_CALLEES: &[usize] = &[183usize, 13usize, 187usize, 3usize, 185usize];
const FN_553_CALLEES: &[usize] = &[183usize];
const FN_554_CALLEES: &[usize] = &[183usize];
const FN_557_CALLEES: &[usize] = &[183usize];
const FN_558_CALLEES: &[usize] = &[183usize];
const FN_560_CALLEES: &[usize] = &[183usize];
const FN_563_CALLEES: &[usize] = &[0usize, 183usize, 182usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_63d2ed3ccee7, step: None, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_48448ca42f48, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_41a4faf2a316, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_41a4faf2a316_step), globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_48356c50e979, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_5cd7d0c4e390, step: None, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_ffd12ec1d41f, step: None, globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_b9474a5d852f, step: None, globals: FN_453_GLOBALS, callees: FN_453_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_e05a86bbf03f, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_28799b53cbe8, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_28799b53cbe8_step), globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_e62ce41e226b, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_957e701fecf7, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3e7667067826, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_befd86f8944b, step: None, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_33b5628ae443, step: None, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_39784dba71e5, step: None, globals: FN_408_GLOBALS, callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_d5383ce4afb3, step: None, globals: FN_417_GLOBALS, callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_cc991a868f06, step: None, globals: FN_450_GLOBALS, callees: FN_450_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_e66187f0f2d5, step: None, globals: FN_454_GLOBALS, callees: FN_454_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_c78c6696756c, step: None, globals: FN_456_GLOBALS, callees: FN_456_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_5c8b780c6783, step: None, globals: FN_478_GLOBALS, callees: FN_478_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1695cb9053ec, step: None, globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_c7eee432aeaa, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_c7eee432aeaa_step), globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_737a7159c669, step: None, globals: FN_472_GLOBALS, callees: FN_472_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_7662f38394d0, step: Some(ctb_wasm_sub_85899_99792_20::ChunkFns::f_7662f38394d0_step), globals: FN_475_GLOBALS, callees: FN_475_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_15757f3a8c86, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_51215d395059, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_5b6292361445, step: None, globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_93f2f9ee3f07, step: None, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_23dc46f4c49c, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_57ea5f11930e, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_12ef0516ef57, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e_step), globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_035a7d10b82e_step), globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3dbfe9c82391, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_3dbfe9c82391_step), globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_fddc8cf60d63, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_fddc8cf60d63_step), globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_46abdabb4b7f, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_840697663657, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_f47761c861f5, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_953e167f6fd9, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3e091db512a5, step: None, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_2f2ed3532e4b, step: None, globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_4930d1b6b671, step: None, globals: FN_397_GLOBALS, callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_0e9906df573d, step: None, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_767728a05e18, step: None, globals: FN_410_GLOBALS, callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_c066d5d92269, step: None, globals: FN_414_GLOBALS, callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_8a62801780fc, step: None, globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_916a1e6ffa42, step: None, globals: FN_431_GLOBALS, callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_b26d9c9b897d, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_b26d9c9b897d_step), globals: FN_441_GLOBALS, callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_16513ea639b7, step: None, globals: FN_452_GLOBALS, callees: FN_452_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_abb1c5ab1112, step: None, globals: FN_455_GLOBALS, callees: FN_455_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_67e42804af5f, step: None, globals: FN_458_GLOBALS, callees: FN_458_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_30b0e72f81a7, step: None, globals: FN_459_GLOBALS, callees: FN_459_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_8089e4296f27, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_8089e4296f27_step), globals: FN_461_GLOBALS, callees: FN_461_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_324bbee3a1bd, step: None, globals: FN_484_GLOBALS, callees: FN_484_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_7aaab6f18ee3, step: Some(ctb_wasm_sub_85899_99792_20::ChunkFns::f_7aaab6f18ee3_step), globals: FN_467_GLOBALS, callees: FN_467_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_650e30216ba3, step: None, globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_9cf2fcd80b2e, step: Some(ctb_wasm_sub_85899_99792_19::ChunkFns::f_9cf2fcd80b2e_step), globals: FN_466_GLOBALS, callees: FN_466_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_9f13c30259fe, step: None, globals: FN_465_GLOBALS, callees: FN_465_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_5f823776b2e8, step: None, globals: FN_474_GLOBALS, callees: FN_474_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_e5967ecdb176, step: None, globals: FN_479_GLOBALS, callees: FN_479_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_628cedb0b9c6, step: None, globals: FN_468_GLOBALS, callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_f40792fe8b8b, step: None, globals: FN_469_GLOBALS, callees: FN_469_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_dc9fe24fc521, step: None, globals: FN_481_GLOBALS, callees: FN_481_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_c5ec6cc14731, step: None, globals: FN_480_GLOBALS, callees: FN_480_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_550138d781ae, step: None, globals: FN_470_GLOBALS, callees: FN_470_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_e0792ca4bf5c, step: None, globals: FN_471_GLOBALS, callees: FN_471_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_7a0bb1700b63, step: None, globals: FN_76_GLOBALS, callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_126fcf7d4bea, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d24a29c8e7ee, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_d24a29c8e7ee_step), globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_79_GLOBALS, callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9_step), globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9_step), globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_179eb61b2ea9_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b45fc4e4813f, step: None, globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ec22f1389054, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_033b7dcab0ae, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_033b7dcab0ae_step), globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_31c22d459270, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bf2fb48ee426, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3635f16485dc, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4d5ae129c8f0, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ca9846909cec, step: None, globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_5cd122db01d4, step: None, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_95a5585336de, step: None, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_6348be1f524a, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4fcb11c87883, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fdacc8c8597b, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_110_GLOBALS, callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_075d812c527c, step: None, globals: FN_111_GLOBALS, callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_112_GLOBALS, callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_113_GLOBALS, callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_67af27440d48, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_a5da11d16e5a, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_a5da11d16e5a_step), globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fd31424232ab, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f23483e9a19a, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4d394d56c3ac, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_451bc42d51ae, step: None, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c77d269a0534, step: None, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_12fe37f9b754, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_63317674d302, step: None, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8f1a9dd9742c, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e3d42f374098, step: None, globals: FN_145_GLOBALS, callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3bd03aaca2b7, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_3bd03aaca2b7_step), globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_863c3b5cc01b, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_863c3b5cc01b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8f0bc7227c55, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_8f0bc7227c55_step), globals: FN_148_GLOBALS, callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4bbcad764bb7, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_4bbcad764bb7_step), globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_5370dcb69599, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_5370dcb69599_step), globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_1b49964b581e, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3541d3f7f521, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b45a4dffbb10, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_17b3deb46881, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_358dc34d99d0, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f88786f70ec7, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_f88786f70ec7_step), globals: FN_156_GLOBALS, callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_49033e40bb0b, step: None, globals: FN_157_GLOBALS, callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_49033e40bb0b, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_49033e40bb0b, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b55aee4172f6, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ce98f037f97a, step: None, globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_64c60db71a4c, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_64c60db71a4c_step), globals: FN_184_GLOBALS, callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c07b2f82863c, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f93825ff42f2, step: None, globals: FN_205_GLOBALS, callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ae768b44b40e, step: None, globals: FN_206_GLOBALS, callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_d12b908a9b2d, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c20fc0db162b, step: None, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c8e4616dfc06, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_789a9f36787d, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_0840d20ef214_step), globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_eed5d39f6ecb, step: None, globals: FN_260_GLOBALS, callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ad234cae205c, step: None, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cd04fd23b282, step: None, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_db645786c741, step: None, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_be44db7a9a93, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_be44db7a9a93_step), globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_196f89d3dd73, step: None, globals: FN_273_GLOBALS, callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cd04fd23b282, step: None, globals: FN_274_GLOBALS, callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_723e0b27f8f5, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_e8d055c0121e, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_57207a815822, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ccb275b3bb84, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_ccb275b3bb84_step), globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1554ad3ca89f, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_85100e565779, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_80c729177f83, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_20b4cdc19f6f, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_20b4cdc19f6f_step), globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_c83ded29681a, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_c83ded29681a_step), globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a2017a5c5fb7, step: None, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_20f3c4af4e31, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_20f3c4af4e31_step), globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3895981f60b1, step: None, globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1d3724108190, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a4e2c2060e54, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_db47d4307cfd, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_986609c202b7, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_b60e117eea78, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_2573a552290a, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_fed7705fc428, step: None, globals: FN_371_GLOBALS, callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_43b52f547b0a, step: None, globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_c7ce7478b0d6, step: None, globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_7dc8332cc6f8, step: None, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_593499bb363d, step: None, globals: FN_393_GLOBALS, callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_2426c6d5a5e4, step: None, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_ab460377807f, step: Some(ctb_wasm_sub_85900_45292_3::ChunkFns::f_ab460377807f_step), globals: FN_396_GLOBALS, callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_e74f7f3d9d52, step: None, globals: FN_398_GLOBALS, callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_94ff7ac27c08, step: None, globals: FN_400_GLOBALS, callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_0dbfad11de06, step: None, globals: FN_402_GLOBALS, callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_aeba3fd55110, step: None, globals: FN_403_GLOBALS, callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_33b16f4c237f, step: None, globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_596d5afe3da8, step: None, globals: FN_428_GLOBALS, callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_6c6f1bce2029, step: None, globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_7ecd42fd9c64, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_7ecd42fd9c64_step), globals: FN_432_GLOBALS, callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_42d02082c55d, step: None, globals: FN_434_GLOBALS, callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_1dfd2d447d8d, step: None, globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_8bea8b51cb8f, step: None, globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_595cc7126a91, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_595cc7126a91_step), globals: FN_440_GLOBALS, callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_d07d096052e5, step: None, globals: FN_445_GLOBALS, callees: FN_445_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_0ec4f2485b17, step: None, globals: FN_446_GLOBALS, callees: FN_446_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_ba2c5fe48cac, step: Some(ctb_wasm_sub_85899_99792_19::ChunkFns::f_ba2c5fe48cac_step), globals: FN_447_GLOBALS, callees: FN_447_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_c27891288671, step: None, globals: FN_451_GLOBALS, callees: FN_451_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_f1839448b75b, step: None, globals: FN_462_GLOBALS, callees: FN_462_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_49913d791989, step: None, globals: FN_473_GLOBALS, callees: FN_473_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_70158aefedac, step: None, globals: FN_476_GLOBALS, callees: FN_476_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_a9ecdebc71f8, step: Some(ctb_wasm_sub_85899_99792_20::ChunkFns::f_a9ecdebc71f8_step), globals: FN_482_GLOBALS, callees: FN_482_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_20::ChunkFns::f_a574a8f2a425, step: Some(ctb_wasm_sub_85899_99792_20::ChunkFns::f_a574a8f2a425_step), globals: FN_485_GLOBALS, callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_518_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_539_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_543_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_545_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_548_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_494cd64e3194, step: None, globals: FN_552_GLOBALS, callees: FN_552_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_adf501fd7ced, step: None, globals: FN_43_GLOBALS, callees: FN_43_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9ebdc246b26f, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_515_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_523_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_533_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_536_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_541_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_3016506ff29e, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_c4e6272962c5, step: None, globals: FN_387_GLOBALS, callees: FN_387_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a2659f415753, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_a2659f415753_step), globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c80f0c9f4aff, step: None, globals: FN_257_GLOBALS, callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cfebf1ec7ebd, step: None, globals: FN_258_GLOBALS, callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_5ac996ab1fa8, step: None, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_680159fa23b5, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_4aefb03ad076, step: None, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_8be4e1075a4c, step: None, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_7a1f3fa8aa94, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_102ee4f69e71, step: None, globals: FN_430_GLOBALS, callees: FN_430_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a3499f2ce77e, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_531cb428cdfd, step: None, globals: FN_204_GLOBALS, callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9b294a19f372, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_adc042fd7a9b, step: None, globals: FN_227_GLOBALS, callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_1a00fb871cc2, step: None, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_95806ac8c541, step: None, globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_8774169239dc, step: None, globals: FN_382_GLOBALS, callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_531b77a780a4, step: None, globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_398668cfc875, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_8a0556910ed5, step: None, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_055a1de2956b, step: None, globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_5f9e7ecaad6a, step: None, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_511_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_538_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_542_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8339532bc289, step: None, globals: FN_200_GLOBALS, callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_ce78b5ebbb4d, step: None, globals: FN_415_GLOBALS, callees: FN_415_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7670c2866977, step: None, globals: FN_181_GLOBALS, callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_102946209b82, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_102946209b82_step), globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ec3bb393941c, step: None, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e25e2ffb3b90, step: None, globals: FN_195_GLOBALS, callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b392634b54c2, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_945503bfc797, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_62cc71966af2, step: None, globals: FN_199_GLOBALS, callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_0c8f0acb46f8, step: None, globals: FN_203_GLOBALS, callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_377b3c13c82c, step: None, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_619aebf7594c, step: None, globals: FN_238_GLOBALS, callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_06e18e3ee2ac, step: None, globals: FN_239_GLOBALS, callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_017d6f3795cb, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e1d508699f63, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7cbfb6bdd2ba, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_81d8dde14847, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_fad5457b19a7, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ce87a6d85163, step: None, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_19257c96bc35, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_349f57714ffe, step: Some(ctb_wasm_sub_85900_45292_2::ChunkFns::f_349f57714ffe_step), globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_469e3b111217, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_dc8a69634de6, step: None, globals: FN_425_GLOBALS, callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_110cd55eaa7a, step: None, globals: FN_463_GLOBALS, callees: FN_463_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_21::ChunkFns::f_00a7a53dd99a, step: None, globals: FN_464_GLOBALS, callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_520_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_553_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_45092_4::ChunkFns::f_f6b96251c404, step: None, globals: &[], callees: FN_554_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_fec5bc7a2a95, step: None, globals: FN_192_GLOBALS, callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_50f50d9023b5, step: None, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_fea776ca3b0d, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_d3e02b5e41f1, step: None, globals: FN_381_GLOBALS, callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_558_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d5a37d12018f, step: None, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544_step), globals: FN_60_GLOBALS, callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_38165b4e9977, step: None, globals: FN_61_GLOBALS, callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab_step), globals: FN_63_GLOBALS, callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_167e5e154f26, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b3cea375d804, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_765986c3ab42, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_1b7182ea67f6, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_dfa72274294b, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8719118dd87a, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f033f11b6e28, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_63812f0c342e, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8ebf0c7a31e0, step: None, globals: FN_73_GLOBALS, callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_fa8f8ae09d49, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_fa8f8ae09d49_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_46cd4afef186, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_46cd4afef186_step), globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2f0187f188b1, step: None, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d0ca6cbc8bc6, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_1d52d09412ed, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_6a7120350e86, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_bfebf3c39110, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_7a999835efd8, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_0f40370ab253, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2d37d0151a4b, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_2d37d0151a4b_step), globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_64f6ae16f379, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_64f6ae16f379_step), globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_8db473972ef2, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_8db473972ef2_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_60b4b51ee9ab_step), globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9f51cd0c4bd5, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f6747987ab99, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9eba63cf7ced, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_9eba63cf7ced_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b56c6eb9e6b2, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_b56c6eb9e6b2_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_9ab73b62d057_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_2cb37c98bd0e_step), globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c679114596bc, step: None, globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9ed4d037da3c, step: None, globals: FN_144_GLOBALS, callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ed3f91e23729, step: None, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d5a37d12018f, step: None, globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_d142b945f544_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3928a3ae449e, step: None, globals: FN_169_GLOBALS, callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_9389bb02341d, step: None, globals: FN_170_GLOBALS, callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_167e5e154f26, step: None, globals: FN_171_GLOBALS, callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f221c7f1fbd1, step: None, globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_3eeee9cae650, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_37e9724b6bc6, step: None, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_af6e6b4be306, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_755fd49ff3f8, step: None, globals: FN_176_GLOBALS, callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_acffd3f931d9, step: None, globals: FN_179_GLOBALS, callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_04c09b9e4e8d, step: None, globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e0dbb4c25749, step: None, globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ac402e1e40e9, step: None, globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a64c68dea688, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_76ccd768e6a4, step: None, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_11b79edcaba8, step: None, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b7d80c9b5096, step: None, globals: FN_198_GLOBALS, callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e3398a772713, step: None, globals: FN_201_GLOBALS, callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_202_GLOBALS, callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a522fb0a4946, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_66d5f181a7fb, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_1ddb1cd6581e, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_38cc5ece5d1a, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e0a265156abe, step: None, globals: FN_215_GLOBALS, callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_000ba57be2e5, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9a693e83c76f, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5392ce95bbc2, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dc0278cf9327, step: None, globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b628ba0d8a8a, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_b628ba0d8a8a_step), globals: FN_225_GLOBALS, callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f26a1a69752e, step: None, globals: FN_226_GLOBALS, callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9ff16aba9fb7, step: None, globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_05ca1b50312b, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_05ca1b50312b_step), globals: FN_229_GLOBALS, callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bfcb5566f397, step: None, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_110dbc0ca747, step: None, globals: FN_231_GLOBALS, callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_192b42f39b91, step: None, globals: FN_232_GLOBALS, callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_3951301054cf, step: None, globals: FN_233_GLOBALS, callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_57cef4532dcc, step: None, globals: FN_234_GLOBALS, callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_1edc2f5fef64, step: None, globals: FN_235_GLOBALS, callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_9d83e1a2f3b9, step: None, globals: FN_236_GLOBALS, callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f55db4d3b2ec, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_f55db4d3b2ec_step), globals: FN_237_GLOBALS, callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8ab902086435, step: None, globals: FN_240_GLOBALS, callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_ed57a825b057, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_ed57a825b057_step), globals: FN_241_GLOBALS, callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bed4f4528c3a, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_bed4f4528c3a_step), globals: FN_242_GLOBALS, callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_923b22a31195, step: None, globals: FN_243_GLOBALS, callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_244_GLOBALS, callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c6d7c5850211, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_c6d7c5850211_step), globals: FN_245_GLOBALS, callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a9f78c6a20d1, step: None, globals: FN_246_GLOBALS, callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_e8dfb5dceb95_step), globals: FN_247_GLOBALS, callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_134bec651ac3, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_134bec651ac3_step), globals: FN_248_GLOBALS, callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_587b8ce74919, step: None, globals: FN_249_GLOBALS, callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dc0278cf9327, step: None, globals: FN_250_GLOBALS, callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dc0278cf9327, step: None, globals: FN_251_GLOBALS, callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adb7b029ff8_step), globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_2045b80cdba1, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1_step), globals: FN_254_GLOBALS, callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_38881f8545a1_step), globals: FN_255_GLOBALS, callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_87ade5bad1e2, step: None, globals: FN_256_GLOBALS, callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b3696505904c, step: None, globals: FN_259_GLOBALS, callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e23bb380a6b7, step: None, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7a91a463d4c6, step: None, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_c1d1f3f34f9d, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_c1d1f3f34f9d_step), globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_96fd90c2bc60, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_96fd90c2bc60_step), globals: FN_275_GLOBALS, callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_e1088f2ddcca, step: None, globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_6678894ce4fa, step: None, globals: FN_277_GLOBALS, callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_73eb0b7207e9, step: None, globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_80b25052220f, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_862adaffa1c9, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_b1265c32abce, step: None, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_43dd4f85d9e8, step: None, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_43dd4f85d9e8, step: None, globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_653f8e493d5c, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_84700a2e8e7e, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_0e34c06ad983, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_4858055100c5, step: None, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_399385d8d0fa, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68_step), globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_0dc3c92ff30b, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_0dc3c92ff30b_step), globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_6e9059c74f72, step: None, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_cb53c4e13ed7, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_7bc0cb8e01be_step), globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_31c2cbc63095, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_bc99412dec68_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f35996dc8d69, step: None, globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_d9c9f8270b7d, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_7ccdac51fdbd, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_11babef33697, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8922d2ed74d2, step: None, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_5adaf81fef6c, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8fd9aa5e91eb, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_51b8db2f2f52, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_3706e44a46e0, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_b8c3f8cf5aeb, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_afc1854f69c7, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ddf1989c87d3, step: None, globals: FN_340_GLOBALS, callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_09ed45fe95a6, step: None, globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_b72fac9e6c53, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_7b7ae0943e02, step: None, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_bf21c54646c8, step: None, globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_a0eca323df9a, step: None, globals: FN_375_GLOBALS, callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_67ddf05de27f, step: None, globals: FN_386_GLOBALS, callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_573be3cb8ece, step: None, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_24eee3bd3033, step: None, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_2ba8964dd740, step: None, globals: FN_392_GLOBALS, callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_5cad587b1494, step: None, globals: FN_399_GLOBALS, callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_7adad165e250, step: None, globals: FN_401_GLOBALS, callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_13ecf901dd51, step: None, globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_e3a9a504bbe9, step: None, globals: FN_412_GLOBALS, callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_b51f009593b6, step: None, globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_db945305a864, step: None, globals: FN_418_GLOBALS, callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_71a779177ee5, step: None, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_74c4ec35a5be, step: None, globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_fa41448e046f, step: None, globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_ff5c78dfbcb4, step: None, globals: FN_433_GLOBALS, callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_cc20ba712f06, step: None, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_5e1fdf1672b9, step: None, globals: FN_436_GLOBALS, callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_ea8c01f38f2c, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_4fb247896a6d, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_4fb247896a6d_step), globals: FN_442_GLOBALS, callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_d3e512c8792b, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_d3e512c8792b_step), globals: FN_443_GLOBALS, callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_98dcca149274, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_98dcca149274_step), globals: FN_444_GLOBALS, callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_16::ChunkFns::f_c3eda34473ba, step: None, globals: FN_448_GLOBALS, callees: FN_448_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_87c198a9c8f7, step: None, globals: FN_449_GLOBALS, callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_21::ChunkFns::f_b0ec26476f24, step: None, globals: FN_457_GLOBALS, callees: FN_457_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_19::ChunkFns::f_4531f2a49365, step: None, globals: FN_460_GLOBALS, callees: FN_460_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_21::ChunkFns::f_edead982aa08, step: None, globals: FN_477_GLOBALS, callees: FN_477_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_17::ChunkFns::f_4484e7643202, step: Some(ctb_wasm_sub_85899_99792_17::ChunkFns::f_4484e7643202_step), globals: FN_486_GLOBALS, callees: FN_486_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_074b80a60f8b, step: None, globals: FN_487_GLOBALS, callees: FN_487_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_4::ChunkFns::f_0718394f7069, step: Some(ctb_wasm_sub_85900_45292_4::ChunkFns::f_0718394f7069_step), globals: FN_488_GLOBALS, callees: FN_488_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_546_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_75730cc396b6, step: None, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_ca43eec73f7b, step: None, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_8012871997f5, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_dada9c9b0c26, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_f610a02547cc, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45292_3::ChunkFns::f_0714c6d49273, step: None, globals: FN_409_GLOBALS, callees: FN_409_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_2_GLOBALS, callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_b114806432b8, step: None, globals: FN_21_GLOBALS, callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4493ee4a9aca, step: None, globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_560_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_3_GLOBALS, callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_f49caf54cdeb, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_89fe9b71c539, step: None, globals: FN_62_GLOBALS, callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_c9d167a3cc69, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_d8fbbc8ebc77, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292::ChunkFns::f_beebc4230884, step: Some(ctb_wasm_sub_85900_45292::ChunkFns::f_beebc4230884_step), globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_10e9bfddc6ea, step: Some(ctb_wasm_sub_85900_45292_1::ChunkFns::f_10e9bfddc6ea_step), globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_489_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_512_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_532_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_557_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45292_1::ChunkFns::f_a706929eb508, step: None, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45292_2::ChunkFns::f_ab4ad25cd8b8, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_86c19fc6619d, step: None, globals: FN_483_GLOBALS, callees: FN_483_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_563_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_45292::ChunkFns::f_4feb50368978, step: None, globals: FN_1_GLOBALS, callees: FN_1_CALLEES },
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
    (1116720u128, [0x35, 0x21, 0x25, 0xe5, 0x5c, 0x69, 0x1d, 0x4d, 0x7f, 0xa3, 0x12, 0xf0, 0x68, 0xd4, 0xf0, 0xdd, 0xe9, 0x4a, 0xe3, 0x42, 0xd1, 0x80, 0x8a, 0xaf, 0xe4, 0x08, 0x9c, 0x52, 0x01, 0x7f, 0xf4, 0xa7]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590046232",
    accounting_version: 2u32,
    wasm_sha256: [0x88, 0x2f, 0x10, 0xae, 0x4e, 0x13, 0xd3, 0x24, 0x14, 0x09, 0x7d, 0x09, 0x5f, 0xe3, 0xb2, 0xa5, 0xb5, 0x6b, 0xcb, 0x79, 0xae, 0x29, 0xa5, 0xdb, 0xc1, 0x60, 0xbc, 0x10, 0x0e, 0x62, 0x79, 0x9c],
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
    let g1097: i32 = 256i32;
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
    vm.heap_ptr = g1097;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39, g40, g41, g42, g43, g44, g45, g46, g47, g48, g49, g50, g51, g52, g53, g54, g55, g56, g57, g58, g59, g60, g61, g62, g63, g64, g65, g66, g67, g68, g69, g70, g71, g72, g73, g74, g75, g76, g77, g78, g79, g80, g81, g82, g83, g84, g85, g86, g87, g88, g89, g90, g91, g92, g93, g94, g95, g96, g97, g98, g99, g100, g101, g102, g103, g104, g105, g106, g107, g108, g109, g110, g111, g112, g113, g114, g115, g116, g117, g118, g119, g120, g121, g122, g123, g124, g125, g126, g127, g128, g129, g130, g131, g132, g133, g134, g135, g136, g137, g138, g139, g140, g141, g142, g143, g144, g145, g146, g147, g148, g149, g150, g151, g152, g153, g154, g155, g156, g157, g158, g159, g160, g161, g162, g163, g164, g165, g166, g167, g168, g169, g170, g171, g172, g173, g174, g175, g176, g177, g178, g179, g180, g181, g182, g183, g184, g185, g186, g187, g188, g189, g190, g191, g192, g193, g194, g195, g196, g197, g198, g199, g200, g201, g202, g203, g204, g205, g206, g207, g208, g209, g210, g211, g212, g213, g214, g215, g216, g217, g218, g219, g220, g221, g222, g223, g224, g225, g226, g227, g228, g229, g230, g231, g232, g233, g234, g235, g236, g237, g238, g239, g240, g241, g242, g243, g244, g245, g246, g247, g248, g249, g250, g251, g252, g253, g254, g255, g256, g257, g258, g259, g260, g261, g262, g263, g264, g265, g266, g267, g268, g269, g270, g271, g272, g273, g274, g275, g276, g277, g278, g279, g280, g281, g282, g283, g284, g285, g286, g287, g288, g289, g290, g291, g292, g293, g294, g295, g296, g297, g298, g299, g300, g301, g302, g303, g304, g305, g306, g307, g308, g309, g310, g311, g312, g313, g314, g315, g316, g317, g318, g319, g320, g321, g322, g323, g324, g325, g326, g327, g328, g329, g330, g331, g332, g333, g334, g335, g336, g337, g338, g339, g340, g341, g342, g343, g344, g345, g346, g347, g348, g349, g350, g351, g352, g353, g354, g355, g356, g357, g358, g359, g360, g361, g362, g363, g364, g365, g366, g367, g368, g369, g370, g371, g372, g373, g374, g375, g376, g377, g378, g379, g380, g381, g382, g383, g384, g385, g386, g387, g388, g389, g390, g391, g392, g393, g394, g395, g396, g397, g398, g399, g400, g401, g402, g403, g404, g405, g406, g407, g408, g409, g410, g411, g412, g413, g414, g415, g416, g417, g418, g419, g420, g421, g422, g423, g424, g425, g426, g427, g428, g429, g430, g431, g432, g433, g434, g435, g436, g437, g438, g439, g440, g441, g442, g443, g444, g445, g446, g447, g448, g449, g450, g451, g452, g453, g454, g455, g456, g457, g458, g459, g460, g461, g462, g463, g464, g465, g466, g467, g468, g469, g470, g471, g472, g473, g474, g475, g476, g477, g478, g479, g480, g481, g482, g483, g484, g485, g486, g487, g488, g489, g490, g491, g492, g493, g494, g495, g496, g497, g498, g499, g500, g501, g502, g503, g504, g505, g506, g507, g508, g509, g510, g511, g512, g513, g514, g515, g516, g517, g518, g519, g520, g521, g522, g523, g524, g525, g526, g527, g528, g529, g530, g531, g532, g533, g534, g535, g536, g537, g538, g539, g540, g541, g542, g543, g544, g545, g546, g547, g548, g549, g550, g551, g552, g553, g554, g555, g556, g557, g558, g559, g560, g561, g562, g563, g564, g565, g566, g567, g568, g569, g570, g571, g572, g573, g574, g575, g576, g577, g578, g579, g580, g581, g582, g583, g584, g585, g586, g587, g588, g589, g590, g591, g592, g593, g594, g595, g596, g597, g598, g599, g600, g601, g602, g603, g604, g605, g606, g607, g608, g609, g610, g611, g612, g613, g614, g615, g616, g617, g618, g619, g620, g621, g622, g623, g624, g625, g626, g627, g628, g629, g630, g631, g632, g633, g634, g635, g636, g637, g638, g639, g640, g641, g642, g643, g644, g645, g646, g647, g648, g649, g650, g651, g652, g653, g654, g655, g656, g657, g658, g659, g660, g661, g662, g663, g664, g665, g666, g667, g668, g669, g670, g671, g672, g673, g674, g675, g676, g677, g678, g679, g680, g681, g682, g683, g684, g685, g686, g687, g688, g689, g690, g691, g692, g693, g694, g695, g696, g697, g698, g699, g700, g701, g702, g703, g704, g705, g706, g707, g708, g709, g710, g711, g712, g713, g714, g715, g716, g717, g718, g719, g720, g721, g722, g723, g724, g725, g726, g727, g728, g729, g730, g731, g732, g733, g734, g735, g736, g737, g738, g739, g740, g741, g742, g743, g744, g745, g746, g747, g748, g749, g750, g751, g752, g753, g754, g755, g756, g757, g758, g759, g760, g761, g762, g763, g764, g765, g766, g767, g768, g769, g770, g771, g772, g773, g774, g775, g776, g777, g778, g779, g780, g781, g782, g783, g784, g785, g786, g787, g788, g789, g790, g791, g792, g793, g794, g795, g796, g797, g798, g799, g800, g801, g802, g803, g804, g805, g806, g807, g808, g809, g810, g811, g812, g813, g814, g815, g816, g817, g818, g819, g820, g821, g822, g823, g824, g825, g826, g827, g828, g829, g830, g831, g832, g833, g834, g835, g836, g837, g838, g839, g840, g841, g842, g843, g844, g845, g846, g847, g848, g849, g850, g851, g852, g853, g854, g855, g856, g857, g858, g859, g860, g861, g862, g863, g864, g865, g866, g867, g868, g869, g870, g871, g872, g873, g874, g875, g876, g877, g878, g879, g880, g881, g882, g883, g884, g885, g886, g887, g888, g889, g890, g891, g892, g893, g894, g895, g896, g897, g898, g899, g900, g901, g902, g903, g904, g905, g906, g907, g908, g909, g910, g911, g912, g913, g914, g915, g916, g917, g918, g919, g920, g921, g922, g923, g924, g925, g926, g927, g928, g929, g930, g931, g932, g933, g934, g935, g936, g937, g938, g939, g940, g941, g942, g943, g944, g945, g946, g947, g948, g949, g950, g951, g952, g953, g954, g955, g956, g957, g958, g959, g960, g961, g962, g963, g964, g965, g966, g967, g968, g969, g970, g971, g972, g973, g974, g975, g976, g977, g978, g979, g980, g981, g982, g983, g984, g985, g986, g987, g988, g989, g990, g991, g992, g993, g994, g995, g996, g997, g998, g999, g1000, g1001, g1002, g1003, g1004, g1005, g1006, g1007, g1008, g1009, g1010, g1011, g1012, g1013, g1014, g1015, g1016, g1017, g1018, g1019, g1020, g1021, g1022, g1023, g1024, g1025, g1026, g1027, g1028, g1029, g1030, g1031, g1032, g1033, g1034, g1035, g1036, g1037, g1038, g1039, g1040, g1041, g1042, g1043, g1044, g1045, g1046, g1047, g1048, g1049, g1050, g1051, g1052, g1053, g1054, g1055, g1056, g1057, g1058, g1059, g1060, g1061, g1062, g1063, g1064, g1065, g1066, g1067, g1068, g1069, g1070, g1071, g1072, g1073, g1074, g1075, g1076, g1077, g1078, g1079, g1080, g1081, g1082, g1083, g1084, g1085, g1086, g1087, g1088, g1089, g1090, g1091, g1092, g1093, g1094, g1095, g1096];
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
            "__c_393" => self.vm.globals_i32.get(397usize).copied(),
            "__c_394" => self.vm.globals_i32.get(398usize).copied(),
            "__c_395" => self.vm.globals_i32.get(399usize).copied(),
            "__c_396" => self.vm.globals_i32.get(400usize).copied(),
            "__c_397" => self.vm.globals_i32.get(401usize).copied(),
            "__c_398" => self.vm.globals_i32.get(402usize).copied(),
            "__c_399" => self.vm.globals_i32.get(403usize).copied(),
            "__c_400" => self.vm.globals_i32.get(404usize).copied(),
            "__c_401" => self.vm.globals_i32.get(405usize).copied(),
            "__c_402" => self.vm.globals_i32.get(406usize).copied(),
            "__c_403" => self.vm.globals_i32.get(407usize).copied(),
            "__c_404" => self.vm.globals_i32.get(408usize).copied(),
            "__c_405" => self.vm.globals_i32.get(409usize).copied(),
            "__c_406" => self.vm.globals_i32.get(410usize).copied(),
            "__c_407" => self.vm.globals_i32.get(411usize).copied(),
            "__c_408" => self.vm.globals_i32.get(412usize).copied(),
            "__c_409" => self.vm.globals_i32.get(413usize).copied(),
            "__c_410" => self.vm.globals_i32.get(414usize).copied(),
            "__c_411" => self.vm.globals_i32.get(415usize).copied(),
            "__c_412" => self.vm.globals_i32.get(416usize).copied(),
            "__c_413" => self.vm.globals_i32.get(417usize).copied(),
            "__c_414" => self.vm.globals_i32.get(418usize).copied(),
            "__c_415" => self.vm.globals_i32.get(419usize).copied(),
            "__c_416" => self.vm.globals_i32.get(420usize).copied(),
            "__c_417" => self.vm.globals_i32.get(421usize).copied(),
            "__c_418" => self.vm.globals_i32.get(422usize).copied(),
            "__c_419" => self.vm.globals_i32.get(423usize).copied(),
            "__c_420" => self.vm.globals_i32.get(424usize).copied(),
            "__c_421" => self.vm.globals_i32.get(425usize).copied(),
            "__c_422" => self.vm.globals_i32.get(426usize).copied(),
            "__c_423" => self.vm.globals_i32.get(427usize).copied(),
            "__c_424" => self.vm.globals_i32.get(428usize).copied(),
            "__c_425" => self.vm.globals_i32.get(429usize).copied(),
            "__c_426" => self.vm.globals_i32.get(430usize).copied(),
            "__c_427" => self.vm.globals_i32.get(431usize).copied(),
            "__c_428" => self.vm.globals_i32.get(432usize).copied(),
            "__c_429" => self.vm.globals_i32.get(433usize).copied(),
            "__c_430" => self.vm.globals_i32.get(434usize).copied(),
            "__c_431" => self.vm.globals_i32.get(435usize).copied(),
            "__c_432" => self.vm.globals_i32.get(436usize).copied(),
            "__c_433" => self.vm.globals_i32.get(437usize).copied(),
            "__c_434" => self.vm.globals_i32.get(438usize).copied(),
            "__c_435" => self.vm.globals_i32.get(439usize).copied(),
            "__c_436" => self.vm.globals_i32.get(440usize).copied(),
            "__c_437" => self.vm.globals_i32.get(441usize).copied(),
            "__c_438" => self.vm.globals_i32.get(442usize).copied(),
            "__c_439" => self.vm.globals_i32.get(443usize).copied(),
            "__c_440" => self.vm.globals_i32.get(444usize).copied(),
            "__c_441" => self.vm.globals_i32.get(445usize).copied(),
            "__c_442" => self.vm.globals_i32.get(446usize).copied(),
            "__c_443" => self.vm.globals_i32.get(447usize).copied(),
            "__c_444" => self.vm.globals_i32.get(448usize).copied(),
            "__c_445" => self.vm.globals_i32.get(449usize).copied(),
            "__c_446" => self.vm.globals_i32.get(450usize).copied(),
            "__c_447" => self.vm.globals_i32.get(451usize).copied(),
            "__c_448" => self.vm.globals_i32.get(452usize).copied(),
            "__c_449" => self.vm.globals_i32.get(453usize).copied(),
            "__c_450" => self.vm.globals_i32.get(454usize).copied(),
            "__c_451" => self.vm.globals_i32.get(455usize).copied(),
            "__c_452" => self.vm.globals_i32.get(456usize).copied(),
            "__c_453" => self.vm.globals_i32.get(457usize).copied(),
            "__c_454" => self.vm.globals_i32.get(458usize).copied(),
            "__c_455" => self.vm.globals_i32.get(459usize).copied(),
            "__c_456" => self.vm.globals_i32.get(460usize).copied(),
            "__c_457" => self.vm.globals_i32.get(461usize).copied(),
            "__c_458" => self.vm.globals_i32.get(462usize).copied(),
            "__c_459" => self.vm.globals_i32.get(463usize).copied(),
            "__c_460" => self.vm.globals_i32.get(464usize).copied(),
            "__c_461" => self.vm.globals_i32.get(465usize).copied(),
            "__c_462" => self.vm.globals_i32.get(466usize).copied(),
            "__c_463" => self.vm.globals_i32.get(467usize).copied(),
            "__c_464" => self.vm.globals_i32.get(468usize).copied(),
            "__c_465" => self.vm.globals_i32.get(469usize).copied(),
            "__c_466" => self.vm.globals_i32.get(470usize).copied(),
            "__c_467" => self.vm.globals_i32.get(471usize).copied(),
            "__c_468" => self.vm.globals_i32.get(472usize).copied(),
            "__c_469" => self.vm.globals_i32.get(473usize).copied(),
            "__c_470" => self.vm.globals_i32.get(474usize).copied(),
            "__c_471" => self.vm.globals_i32.get(475usize).copied(),
            "__c_472" => self.vm.globals_i32.get(476usize).copied(),
            "__c_473" => self.vm.globals_i32.get(477usize).copied(),
            "__c_474" => self.vm.globals_i32.get(478usize).copied(),
            "__c_475" => self.vm.globals_i32.get(479usize).copied(),
            "__c_476" => self.vm.globals_i32.get(480usize).copied(),
            "__c_477" => self.vm.globals_i32.get(481usize).copied(),
            "__c_478" => self.vm.globals_i32.get(482usize).copied(),
            "__c_479" => self.vm.globals_i32.get(483usize).copied(),
            "__c_480" => self.vm.globals_i32.get(484usize).copied(),
            "__c_481" => self.vm.globals_i32.get(485usize).copied(),
            "__c_482" => self.vm.globals_i32.get(486usize).copied(),
            "__c_483" => self.vm.globals_i32.get(487usize).copied(),
            "__c_484" => self.vm.globals_i32.get(488usize).copied(),
            "__c_485" => self.vm.globals_i32.get(489usize).copied(),
            "__c_486" => self.vm.globals_i32.get(490usize).copied(),
            "__c_487" => self.vm.globals_i32.get(491usize).copied(),
            "__c_488" => self.vm.globals_i32.get(492usize).copied(),
            "__c_489" => self.vm.globals_i32.get(493usize).copied(),
            "__c_490" => self.vm.globals_i32.get(494usize).copied(),
            "__c_491" => self.vm.globals_i32.get(495usize).copied(),
            "__c_492" => self.vm.globals_i32.get(496usize).copied(),
            "__c_493" => self.vm.globals_i32.get(497usize).copied(),
            "__c_494" => self.vm.globals_i32.get(498usize).copied(),
            "__c_495" => self.vm.globals_i32.get(499usize).copied(),
            "__c_496" => self.vm.globals_i32.get(500usize).copied(),
            "__c_497" => self.vm.globals_i32.get(501usize).copied(),
            "__c_498" => self.vm.globals_i32.get(502usize).copied(),
            "__c_499" => self.vm.globals_i32.get(503usize).copied(),
            "__c_500" => self.vm.globals_i32.get(504usize).copied(),
            "__c_501" => self.vm.globals_i32.get(505usize).copied(),
            "__c_502" => self.vm.globals_i32.get(506usize).copied(),
            "__c_503" => self.vm.globals_i32.get(507usize).copied(),
            "__c_504" => self.vm.globals_i32.get(508usize).copied(),
            "__c_505" => self.vm.globals_i32.get(509usize).copied(),
            "__c_506" => self.vm.globals_i32.get(510usize).copied(),
            "__c_507" => self.vm.globals_i32.get(511usize).copied(),
            "__c_508" => self.vm.globals_i32.get(512usize).copied(),
            "__c_509" => self.vm.globals_i32.get(513usize).copied(),
            "__c_510" => self.vm.globals_i32.get(514usize).copied(),
            "__c_511" => self.vm.globals_i32.get(515usize).copied(),
            "__c_512" => self.vm.globals_i32.get(516usize).copied(),
            "__c_513" => self.vm.globals_i32.get(517usize).copied(),
            "__c_514" => self.vm.globals_i32.get(518usize).copied(),
            "__c_515" => self.vm.globals_i32.get(519usize).copied(),
            "__c_516" => self.vm.globals_i32.get(520usize).copied(),
            "__c_517" => self.vm.globals_i32.get(521usize).copied(),
            "__c_518" => self.vm.globals_i32.get(522usize).copied(),
            "__c_519" => self.vm.globals_i32.get(523usize).copied(),
            "__c_520" => self.vm.globals_i32.get(524usize).copied(),
            "__c_521" => self.vm.globals_i32.get(525usize).copied(),
            "__c_522" => self.vm.globals_i32.get(526usize).copied(),
            "__c_523" => self.vm.globals_i32.get(527usize).copied(),
            "__c_524" => self.vm.globals_i32.get(528usize).copied(),
            "__c_525" => self.vm.globals_i32.get(529usize).copied(),
            "__c_526" => self.vm.globals_i32.get(530usize).copied(),
            "__c_527" => self.vm.globals_i32.get(531usize).copied(),
            "__c_528" => self.vm.globals_i32.get(532usize).copied(),
            "__c_529" => self.vm.globals_i32.get(533usize).copied(),
            "__c_530" => self.vm.globals_i32.get(534usize).copied(),
            "__c_531" => self.vm.globals_i32.get(535usize).copied(),
            "__c_532" => self.vm.globals_i32.get(536usize).copied(),
            "__c_533" => self.vm.globals_i32.get(537usize).copied(),
            "__c_534" => self.vm.globals_i32.get(538usize).copied(),
            "__c_535" => self.vm.globals_i32.get(539usize).copied(),
            "__c_536" => self.vm.globals_i32.get(540usize).copied(),
            "__c_537" => self.vm.globals_i32.get(541usize).copied(),
            "__c_538" => self.vm.globals_i32.get(542usize).copied(),
            "__c_539" => self.vm.globals_i32.get(543usize).copied(),
            "__c_540" => self.vm.globals_i32.get(544usize).copied(),
            "__c_541" => self.vm.globals_i32.get(545usize).copied(),
            "__c_542" => self.vm.globals_i32.get(546usize).copied(),
            "__c_543" => self.vm.globals_i32.get(547usize).copied(),
            "__c_544" => self.vm.globals_i32.get(548usize).copied(),
            "__c_545" => self.vm.globals_i32.get(549usize).copied(),
            "__c_546" => self.vm.globals_i32.get(550usize).copied(),
            "__c_547" => self.vm.globals_i32.get(551usize).copied(),
            "__c_548" => self.vm.globals_i32.get(552usize).copied(),
            "__c_549" => self.vm.globals_i32.get(553usize).copied(),
            "__c_550" => self.vm.globals_i32.get(554usize).copied(),
            "__c_551" => self.vm.globals_i32.get(555usize).copied(),
            "__c_552" => self.vm.globals_i32.get(556usize).copied(),
            "__c_553" => self.vm.globals_i32.get(557usize).copied(),
            "__c_554" => self.vm.globals_i32.get(558usize).copied(),
            "__c_555" => self.vm.globals_i32.get(559usize).copied(),
            "__c_556" => self.vm.globals_i32.get(560usize).copied(),
            "__c_557" => self.vm.globals_i32.get(561usize).copied(),
            "__c_558" => self.vm.globals_i32.get(562usize).copied(),
            "__c_559" => self.vm.globals_i32.get(563usize).copied(),
            "__c_560" => self.vm.globals_i32.get(564usize).copied(),
            "__c_561" => self.vm.globals_i32.get(565usize).copied(),
            "__c_562" => self.vm.globals_i32.get(566usize).copied(),
            "__c_563" => self.vm.globals_i32.get(567usize).copied(),
            "__c_564" => self.vm.globals_i32.get(568usize).copied(),
            "__c_565" => self.vm.globals_i32.get(569usize).copied(),
            "__c_566" => self.vm.globals_i32.get(570usize).copied(),
            "__c_567" => self.vm.globals_i32.get(571usize).copied(),
            "__c_568" => self.vm.globals_i32.get(572usize).copied(),
            "__c_569" => self.vm.globals_i32.get(573usize).copied(),
            "__c_570" => self.vm.globals_i32.get(574usize).copied(),
            "__c_571" => self.vm.globals_i32.get(575usize).copied(),
            "__c_572" => self.vm.globals_i32.get(576usize).copied(),
            "__c_573" => self.vm.globals_i32.get(577usize).copied(),
            "__c_574" => self.vm.globals_i32.get(578usize).copied(),
            "__c_575" => self.vm.globals_i32.get(579usize).copied(),
            "__c_576" => self.vm.globals_i32.get(580usize).copied(),
            "__c_577" => self.vm.globals_i32.get(581usize).copied(),
            "__c_578" => self.vm.globals_i32.get(582usize).copied(),
            "__c_579" => self.vm.globals_i32.get(583usize).copied(),
            "__c_580" => self.vm.globals_i32.get(584usize).copied(),
            "__c_581" => self.vm.globals_i32.get(585usize).copied(),
            "__c_582" => self.vm.globals_i32.get(586usize).copied(),
            "__c_583" => self.vm.globals_i32.get(587usize).copied(),
            "__c_584" => self.vm.globals_i32.get(588usize).copied(),
            "__c_585" => self.vm.globals_i32.get(589usize).copied(),
            "__c_586" => self.vm.globals_i32.get(590usize).copied(),
            "__c_587" => self.vm.globals_i32.get(591usize).copied(),
            "__c_588" => self.vm.globals_i32.get(592usize).copied(),
            "__c_589" => self.vm.globals_i32.get(593usize).copied(),
            "__c_590" => self.vm.globals_i32.get(594usize).copied(),
            "__c_591" => self.vm.globals_i32.get(595usize).copied(),
            "__c_592" => self.vm.globals_i32.get(596usize).copied(),
            "__c_593" => self.vm.globals_i32.get(597usize).copied(),
            "__c_594" => self.vm.globals_i32.get(598usize).copied(),
            "__c_595" => self.vm.globals_i32.get(599usize).copied(),
            "__c_596" => self.vm.globals_i32.get(600usize).copied(),
            "__c_597" => self.vm.globals_i32.get(601usize).copied(),
            "__c_598" => self.vm.globals_i32.get(602usize).copied(),
            "__c_599" => self.vm.globals_i32.get(603usize).copied(),
            "__c_600" => self.vm.globals_i32.get(604usize).copied(),
            "__c_601" => self.vm.globals_i32.get(605usize).copied(),
            "__c_602" => self.vm.globals_i32.get(606usize).copied(),
            "__c_603" => self.vm.globals_i32.get(607usize).copied(),
            "__c_604" => self.vm.globals_i32.get(608usize).copied(),
            "__c_605" => self.vm.globals_i32.get(609usize).copied(),
            "__c_606" => self.vm.globals_i32.get(610usize).copied(),
            "__c_607" => self.vm.globals_i32.get(611usize).copied(),
            "__c_608" => self.vm.globals_i32.get(612usize).copied(),
            "__c_609" => self.vm.globals_i32.get(613usize).copied(),
            "__c_610" => self.vm.globals_i32.get(614usize).copied(),
            "__c_611" => self.vm.globals_i32.get(615usize).copied(),
            "__c_612" => self.vm.globals_i32.get(616usize).copied(),
            "__c_613" => self.vm.globals_i32.get(617usize).copied(),
            "__c_614" => self.vm.globals_i32.get(618usize).copied(),
            "__c_615" => self.vm.globals_i32.get(619usize).copied(),
            "__c_616" => self.vm.globals_i32.get(620usize).copied(),
            "__c_617" => self.vm.globals_i32.get(621usize).copied(),
            "__c_618" => self.vm.globals_i32.get(622usize).copied(),
            "__c_619" => self.vm.globals_i32.get(623usize).copied(),
            "__c_620" => self.vm.globals_i32.get(624usize).copied(),
            "__c_621" => self.vm.globals_i32.get(625usize).copied(),
            "__c_622" => self.vm.globals_i32.get(626usize).copied(),
            "__c_623" => self.vm.globals_i32.get(627usize).copied(),
            "__c_624" => self.vm.globals_i32.get(628usize).copied(),
            "__c_625" => self.vm.globals_i32.get(629usize).copied(),
            "__c_626" => self.vm.globals_i32.get(630usize).copied(),
            "__c_627" => self.vm.globals_i32.get(631usize).copied(),
            "__c_628" => self.vm.globals_i32.get(632usize).copied(),
            "__c_629" => self.vm.globals_i32.get(633usize).copied(),
            "__c_630" => self.vm.globals_i32.get(634usize).copied(),
            "__c_631" => self.vm.globals_i32.get(635usize).copied(),
            "__c_632" => self.vm.globals_i32.get(636usize).copied(),
            "__c_633" => self.vm.globals_i32.get(637usize).copied(),
            "__c_634" => self.vm.globals_i32.get(638usize).copied(),
            "__c_635" => self.vm.globals_i32.get(639usize).copied(),
            "__c_636" => self.vm.globals_i32.get(640usize).copied(),
            "__c_637" => self.vm.globals_i32.get(641usize).copied(),
            "__c_638" => self.vm.globals_i32.get(642usize).copied(),
            "__c_639" => self.vm.globals_i32.get(643usize).copied(),
            "__c_640" => self.vm.globals_i32.get(644usize).copied(),
            "__c_641" => self.vm.globals_i32.get(645usize).copied(),
            "__c_642" => self.vm.globals_i32.get(646usize).copied(),
            "__c_643" => self.vm.globals_i32.get(647usize).copied(),
            "__c_644" => self.vm.globals_i32.get(648usize).copied(),
            "__c_645" => self.vm.globals_i32.get(649usize).copied(),
            "__c_646" => self.vm.globals_i32.get(650usize).copied(),
            "__c_647" => self.vm.globals_i32.get(651usize).copied(),
            "__c_648" => self.vm.globals_i32.get(652usize).copied(),
            "__c_649" => self.vm.globals_i32.get(653usize).copied(),
            "__c_650" => self.vm.globals_i32.get(654usize).copied(),
            "__c_651" => self.vm.globals_i32.get(655usize).copied(),
            "__c_652" => self.vm.globals_i32.get(656usize).copied(),
            "__c_653" => self.vm.globals_i32.get(657usize).copied(),
            "__c_654" => self.vm.globals_i32.get(658usize).copied(),
            "__c_655" => self.vm.globals_i32.get(659usize).copied(),
            "__c_656" => self.vm.globals_i32.get(660usize).copied(),
            "__c_657" => self.vm.globals_i32.get(661usize).copied(),
            "__c_658" => self.vm.globals_i32.get(662usize).copied(),
            "__c_659" => self.vm.globals_i32.get(663usize).copied(),
            "__c_660" => self.vm.globals_i32.get(664usize).copied(),
            "__c_661" => self.vm.globals_i32.get(665usize).copied(),
            "__c_662" => self.vm.globals_i32.get(666usize).copied(),
            "__c_663" => self.vm.globals_i32.get(667usize).copied(),
            "__c_664" => self.vm.globals_i32.get(668usize).copied(),
            "__c_665" => self.vm.globals_i32.get(669usize).copied(),
            "__c_666" => self.vm.globals_i32.get(670usize).copied(),
            "__c_667" => self.vm.globals_i32.get(671usize).copied(),
            "__c_668" => self.vm.globals_i32.get(672usize).copied(),
            "__c_669" => self.vm.globals_i32.get(673usize).copied(),
            "__c_670" => self.vm.globals_i32.get(674usize).copied(),
            "__c_671" => self.vm.globals_i32.get(675usize).copied(),
            "__c_672" => self.vm.globals_i32.get(676usize).copied(),
            "__c_673" => self.vm.globals_i32.get(677usize).copied(),
            "__c_674" => self.vm.globals_i32.get(678usize).copied(),
            "__c_675" => self.vm.globals_i32.get(679usize).copied(),
            "__c_676" => self.vm.globals_i32.get(680usize).copied(),
            "__c_677" => self.vm.globals_i32.get(681usize).copied(),
            "__c_678" => self.vm.globals_i32.get(682usize).copied(),
            "__c_679" => self.vm.globals_i32.get(683usize).copied(),
            "__c_680" => self.vm.globals_i32.get(684usize).copied(),
            "__c_681" => self.vm.globals_i32.get(685usize).copied(),
            "__c_682" => self.vm.globals_i32.get(686usize).copied(),
            "__c_683" => self.vm.globals_i32.get(687usize).copied(),
            "__c_684" => self.vm.globals_i32.get(688usize).copied(),
            "__c_685" => self.vm.globals_i32.get(689usize).copied(),
            "__c_686" => self.vm.globals_i32.get(690usize).copied(),
            "__c_687" => self.vm.globals_i32.get(691usize).copied(),
            "__c_688" => self.vm.globals_i32.get(692usize).copied(),
            "__c_689" => self.vm.globals_i32.get(693usize).copied(),
            "__c_690" => self.vm.globals_i32.get(694usize).copied(),
            "__c_691" => self.vm.globals_i32.get(695usize).copied(),
            "__c_692" => self.vm.globals_i32.get(696usize).copied(),
            "__c_693" => self.vm.globals_i32.get(697usize).copied(),
            "__c_694" => self.vm.globals_i32.get(698usize).copied(),
            "__c_695" => self.vm.globals_i32.get(699usize).copied(),
            "__c_696" => self.vm.globals_i32.get(700usize).copied(),
            "__c_697" => self.vm.globals_i32.get(701usize).copied(),
            "__c_698" => self.vm.globals_i32.get(702usize).copied(),
            "__c_699" => self.vm.globals_i32.get(703usize).copied(),
            "__c_700" => self.vm.globals_i32.get(704usize).copied(),
            "__c_701" => self.vm.globals_i32.get(705usize).copied(),
            "__c_702" => self.vm.globals_i32.get(706usize).copied(),
            "__c_703" => self.vm.globals_i32.get(707usize).copied(),
            "__c_704" => self.vm.globals_i32.get(708usize).copied(),
            "__c_705" => self.vm.globals_i32.get(709usize).copied(),
            "__c_706" => self.vm.globals_i32.get(710usize).copied(),
            "__c_707" => self.vm.globals_i32.get(711usize).copied(),
            "__c_708" => self.vm.globals_i32.get(712usize).copied(),
            "__c_709" => self.vm.globals_i32.get(713usize).copied(),
            "__c_710" => self.vm.globals_i32.get(714usize).copied(),
            "__c_711" => self.vm.globals_i32.get(715usize).copied(),
            "__c_712" => self.vm.globals_i32.get(716usize).copied(),
            "__c_713" => self.vm.globals_i32.get(717usize).copied(),
            "__c_714" => self.vm.globals_i32.get(718usize).copied(),
            "__c_715" => self.vm.globals_i32.get(719usize).copied(),
            "__c_716" => self.vm.globals_i32.get(720usize).copied(),
            "__c_717" => self.vm.globals_i32.get(721usize).copied(),
            "__c_718" => self.vm.globals_i32.get(722usize).copied(),
            "__c_719" => self.vm.globals_i32.get(723usize).copied(),
            "__c_720" => self.vm.globals_i32.get(724usize).copied(),
            "__c_721" => self.vm.globals_i32.get(725usize).copied(),
            "__c_722" => self.vm.globals_i32.get(726usize).copied(),
            "__c_723" => self.vm.globals_i32.get(727usize).copied(),
            "__c_724" => self.vm.globals_i32.get(728usize).copied(),
            "__c_725" => self.vm.globals_i32.get(729usize).copied(),
            "__c_726" => self.vm.globals_i32.get(730usize).copied(),
            "__c_727" => self.vm.globals_i32.get(731usize).copied(),
            "__c_728" => self.vm.globals_i32.get(732usize).copied(),
            "__c_729" => self.vm.globals_i32.get(733usize).copied(),
            "__c_730" => self.vm.globals_i32.get(734usize).copied(),
            "__c_731" => self.vm.globals_i32.get(735usize).copied(),
            "__c_732" => self.vm.globals_i32.get(736usize).copied(),
            "__c_733" => self.vm.globals_i32.get(737usize).copied(),
            "__c_734" => self.vm.globals_i32.get(738usize).copied(),
            "__c_735" => self.vm.globals_i32.get(739usize).copied(),
            "__c_736" => self.vm.globals_i32.get(740usize).copied(),
            "__c_737" => self.vm.globals_i32.get(741usize).copied(),
            "__c_738" => self.vm.globals_i32.get(742usize).copied(),
            "__c_739" => self.vm.globals_i32.get(743usize).copied(),
            "__c_740" => self.vm.globals_i32.get(744usize).copied(),
            "__c_741" => self.vm.globals_i32.get(745usize).copied(),
            "__c_742" => self.vm.globals_i32.get(746usize).copied(),
            "__c_743" => self.vm.globals_i32.get(747usize).copied(),
            "__c_744" => self.vm.globals_i32.get(748usize).copied(),
            "__c_745" => self.vm.globals_i32.get(749usize).copied(),
            "__c_746" => self.vm.globals_i32.get(750usize).copied(),
            "__c_747" => self.vm.globals_i32.get(751usize).copied(),
            "__c_748" => self.vm.globals_i32.get(752usize).copied(),
            "__c_749" => self.vm.globals_i32.get(753usize).copied(),
            "__c_750" => self.vm.globals_i32.get(754usize).copied(),
            "__c_751" => self.vm.globals_i32.get(755usize).copied(),
            "__c_752" => self.vm.globals_i32.get(756usize).copied(),
            "__c_753" => self.vm.globals_i32.get(757usize).copied(),
            "__c_754" => self.vm.globals_i32.get(758usize).copied(),
            "__c_755" => self.vm.globals_i32.get(759usize).copied(),
            "__c_756" => self.vm.globals_i32.get(760usize).copied(),
            "__c_757" => self.vm.globals_i32.get(761usize).copied(),
            "__c_758" => self.vm.globals_i32.get(762usize).copied(),
            "__c_759" => self.vm.globals_i32.get(763usize).copied(),
            "__c_760" => self.vm.globals_i32.get(764usize).copied(),
            "__c_761" => self.vm.globals_i32.get(765usize).copied(),
            "__c_762" => self.vm.globals_i32.get(766usize).copied(),
            "__c_763" => self.vm.globals_i32.get(767usize).copied(),
            "__c_764" => self.vm.globals_i32.get(768usize).copied(),
            "__c_765" => self.vm.globals_i32.get(769usize).copied(),
            "__c_766" => self.vm.globals_i32.get(770usize).copied(),
            "__c_767" => self.vm.globals_i32.get(771usize).copied(),
            "__c_768" => self.vm.globals_i32.get(772usize).copied(),
            "__c_769" => self.vm.globals_i32.get(773usize).copied(),
            "__c_770" => self.vm.globals_i32.get(774usize).copied(),
            "__c_771" => self.vm.globals_i32.get(775usize).copied(),
            "__c_772" => self.vm.globals_i32.get(776usize).copied(),
            "__c_773" => self.vm.globals_i32.get(777usize).copied(),
            "__c_774" => self.vm.globals_i32.get(778usize).copied(),
            "__c_775" => self.vm.globals_i32.get(779usize).copied(),
            "__c_776" => self.vm.globals_i32.get(780usize).copied(),
            "__c_777" => self.vm.globals_i32.get(781usize).copied(),
            "__c_778" => self.vm.globals_i32.get(782usize).copied(),
            "__c_779" => self.vm.globals_i32.get(783usize).copied(),
            "__c_780" => self.vm.globals_i32.get(784usize).copied(),
            "__c_781" => self.vm.globals_i32.get(785usize).copied(),
            "__c_782" => self.vm.globals_i32.get(786usize).copied(),
            "__c_783" => self.vm.globals_i32.get(787usize).copied(),
            "__c_784" => self.vm.globals_i32.get(788usize).copied(),
            "__c_785" => self.vm.globals_i32.get(789usize).copied(),
            "__c_786" => self.vm.globals_i32.get(790usize).copied(),
            "__c_787" => self.vm.globals_i32.get(791usize).copied(),
            "__c_788" => self.vm.globals_i32.get(792usize).copied(),
            "__c_789" => self.vm.globals_i32.get(793usize).copied(),
            "__c_790" => self.vm.globals_i32.get(794usize).copied(),
            "__c_791" => self.vm.globals_i32.get(795usize).copied(),
            "__c_792" => self.vm.globals_i32.get(796usize).copied(),
            "__c_793" => self.vm.globals_i32.get(797usize).copied(),
            "__c_794" => self.vm.globals_i32.get(798usize).copied(),
            "__c_795" => self.vm.globals_i32.get(799usize).copied(),
            "__c_796" => self.vm.globals_i32.get(800usize).copied(),
            "__c_797" => self.vm.globals_i32.get(801usize).copied(),
            "__c_798" => self.vm.globals_i32.get(802usize).copied(),
            "__c_799" => self.vm.globals_i32.get(803usize).copied(),
            "__c_800" => self.vm.globals_i32.get(804usize).copied(),
            "__c_801" => self.vm.globals_i32.get(805usize).copied(),
            "__c_802" => self.vm.globals_i32.get(806usize).copied(),
            "__c_803" => self.vm.globals_i32.get(807usize).copied(),
            "__c_804" => self.vm.globals_i32.get(808usize).copied(),
            "__c_805" => self.vm.globals_i32.get(809usize).copied(),
            "__c_806" => self.vm.globals_i32.get(810usize).copied(),
            "__c_807" => self.vm.globals_i32.get(811usize).copied(),
            "__c_808" => self.vm.globals_i32.get(812usize).copied(),
            "__c_809" => self.vm.globals_i32.get(813usize).copied(),
            "__c_810" => self.vm.globals_i32.get(814usize).copied(),
            "__c_811" => self.vm.globals_i32.get(815usize).copied(),
            "__c_812" => self.vm.globals_i32.get(816usize).copied(),
            "__c_813" => self.vm.globals_i32.get(817usize).copied(),
            "__c_814" => self.vm.globals_i32.get(818usize).copied(),
            "__c_815" => self.vm.globals_i32.get(819usize).copied(),
            "__c_816" => self.vm.globals_i32.get(820usize).copied(),
            "__c_817" => self.vm.globals_i32.get(821usize).copied(),
            "__c_818" => self.vm.globals_i32.get(822usize).copied(),
            "__c_819" => self.vm.globals_i32.get(823usize).copied(),
            "__c_820" => self.vm.globals_i32.get(824usize).copied(),
            "__c_821" => self.vm.globals_i32.get(825usize).copied(),
            "__c_822" => self.vm.globals_i32.get(826usize).copied(),
            "__c_823" => self.vm.globals_i32.get(827usize).copied(),
            "__c_824" => self.vm.globals_i32.get(828usize).copied(),
            "__c_825" => self.vm.globals_i32.get(829usize).copied(),
            "__c_826" => self.vm.globals_i32.get(830usize).copied(),
            "__c_827" => self.vm.globals_i32.get(831usize).copied(),
            "__c_828" => self.vm.globals_i32.get(832usize).copied(),
            "__c_829" => self.vm.globals_i32.get(833usize).copied(),
            "__c_830" => self.vm.globals_i32.get(834usize).copied(),
            "__c_831" => self.vm.globals_i32.get(835usize).copied(),
            "__c_832" => self.vm.globals_i32.get(836usize).copied(),
            "__c_833" => self.vm.globals_i32.get(837usize).copied(),
            "__c_834" => self.vm.globals_i32.get(838usize).copied(),
            "__c_835" => self.vm.globals_i32.get(839usize).copied(),
            "__c_836" => self.vm.globals_i32.get(840usize).copied(),
            "__c_837" => self.vm.globals_i32.get(841usize).copied(),
            "__c_838" => self.vm.globals_i32.get(842usize).copied(),
            "__c_839" => self.vm.globals_i32.get(843usize).copied(),
            "__c_840" => self.vm.globals_i32.get(844usize).copied(),
            "__c_841" => self.vm.globals_i32.get(845usize).copied(),
            "__c_842" => self.vm.globals_i32.get(846usize).copied(),
            "__c_843" => self.vm.globals_i32.get(847usize).copied(),
            "__c_844" => self.vm.globals_i32.get(848usize).copied(),
            "__c_845" => self.vm.globals_i32.get(849usize).copied(),
            "__c_846" => self.vm.globals_i32.get(850usize).copied(),
            "__c_847" => self.vm.globals_i32.get(851usize).copied(),
            "__c_848" => self.vm.globals_i32.get(852usize).copied(),
            "__c_849" => self.vm.globals_i32.get(853usize).copied(),
            "__c_850" => self.vm.globals_i32.get(854usize).copied(),
            "__c_851" => self.vm.globals_i32.get(855usize).copied(),
            "__c_852" => self.vm.globals_i32.get(856usize).copied(),
            "__c_853" => self.vm.globals_i32.get(857usize).copied(),
            "__c_854" => self.vm.globals_i32.get(858usize).copied(),
            "__c_855" => self.vm.globals_i32.get(859usize).copied(),
            "__c_856" => self.vm.globals_i32.get(860usize).copied(),
            "__c_857" => self.vm.globals_i32.get(861usize).copied(),
            "__c_858" => self.vm.globals_i32.get(862usize).copied(),
            "__c_859" => self.vm.globals_i32.get(863usize).copied(),
            "__c_860" => self.vm.globals_i32.get(864usize).copied(),
            "__c_861" => self.vm.globals_i32.get(865usize).copied(),
            "__c_862" => self.vm.globals_i32.get(866usize).copied(),
            "__c_863" => self.vm.globals_i32.get(867usize).copied(),
            "__c_864" => self.vm.globals_i32.get(868usize).copied(),
            "__c_865" => self.vm.globals_i32.get(869usize).copied(),
            "__c_866" => self.vm.globals_i32.get(870usize).copied(),
            "__c_867" => self.vm.globals_i32.get(871usize).copied(),
            "__c_868" => self.vm.globals_i32.get(872usize).copied(),
            "__c_869" => self.vm.globals_i32.get(873usize).copied(),
            "__c_870" => self.vm.globals_i32.get(874usize).copied(),
            "__c_871" => self.vm.globals_i32.get(875usize).copied(),
            "__c_872" => self.vm.globals_i32.get(876usize).copied(),
            "__c_873" => self.vm.globals_i32.get(877usize).copied(),
            "__c_874" => self.vm.globals_i32.get(878usize).copied(),
            "__c_875" => self.vm.globals_i32.get(879usize).copied(),
            "__c_876" => self.vm.globals_i32.get(880usize).copied(),
            "__c_877" => self.vm.globals_i32.get(881usize).copied(),
            "__c_878" => self.vm.globals_i32.get(882usize).copied(),
            "__c_879" => self.vm.globals_i32.get(883usize).copied(),
            "__c_880" => self.vm.globals_i32.get(884usize).copied(),
            "__c_881" => self.vm.globals_i32.get(885usize).copied(),
            "__c_882" => self.vm.globals_i32.get(886usize).copied(),
            "__c_883" => self.vm.globals_i32.get(887usize).copied(),
            "__c_884" => self.vm.globals_i32.get(888usize).copied(),
            "__c_885" => self.vm.globals_i32.get(889usize).copied(),
            "__c_886" => self.vm.globals_i32.get(890usize).copied(),
            "__c_887" => self.vm.globals_i32.get(891usize).copied(),
            "__c_888" => self.vm.globals_i32.get(892usize).copied(),
            "__c_889" => self.vm.globals_i32.get(893usize).copied(),
            "__c_890" => self.vm.globals_i32.get(894usize).copied(),
            "__c_891" => self.vm.globals_i32.get(895usize).copied(),
            "__c_892" => self.vm.globals_i32.get(896usize).copied(),
            "__c_893" => self.vm.globals_i32.get(897usize).copied(),
            "__c_894" => self.vm.globals_i32.get(898usize).copied(),
            "__c_895" => self.vm.globals_i32.get(899usize).copied(),
            "__c_896" => self.vm.globals_i32.get(900usize).copied(),
            "__c_897" => self.vm.globals_i32.get(901usize).copied(),
            "__c_898" => self.vm.globals_i32.get(902usize).copied(),
            "__c_899" => self.vm.globals_i32.get(903usize).copied(),
            "__c_900" => self.vm.globals_i32.get(904usize).copied(),
            "__c_901" => self.vm.globals_i32.get(905usize).copied(),
            "__c_902" => self.vm.globals_i32.get(906usize).copied(),
            "__c_903" => self.vm.globals_i32.get(907usize).copied(),
            "__c_904" => self.vm.globals_i32.get(908usize).copied(),
            "__c_905" => self.vm.globals_i32.get(909usize).copied(),
            "__c_906" => self.vm.globals_i32.get(910usize).copied(),
            "__c_907" => self.vm.globals_i32.get(911usize).copied(),
            "__c_908" => self.vm.globals_i32.get(912usize).copied(),
            "__c_909" => self.vm.globals_i32.get(913usize).copied(),
            "__c_910" => self.vm.globals_i32.get(914usize).copied(),
            "__c_911" => self.vm.globals_i32.get(915usize).copied(),
            "__c_912" => self.vm.globals_i32.get(916usize).copied(),
            "__c_913" => self.vm.globals_i32.get(917usize).copied(),
            "__c_914" => self.vm.globals_i32.get(918usize).copied(),
            "__c_915" => self.vm.globals_i32.get(919usize).copied(),
            "__c_916" => self.vm.globals_i32.get(920usize).copied(),
            "__c_917" => self.vm.globals_i32.get(921usize).copied(),
            "__c_918" => self.vm.globals_i32.get(922usize).copied(),
            "__c_919" => self.vm.globals_i32.get(923usize).copied(),
            "__c_920" => self.vm.globals_i32.get(924usize).copied(),
            "__c_921" => self.vm.globals_i32.get(925usize).copied(),
            "__c_922" => self.vm.globals_i32.get(926usize).copied(),
            "__c_923" => self.vm.globals_i32.get(927usize).copied(),
            "__c_924" => self.vm.globals_i32.get(928usize).copied(),
            "__c_925" => self.vm.globals_i32.get(929usize).copied(),
            "__c_926" => self.vm.globals_i32.get(930usize).copied(),
            "__c_927" => self.vm.globals_i32.get(931usize).copied(),
            "__c_928" => self.vm.globals_i32.get(932usize).copied(),
            "__c_929" => self.vm.globals_i32.get(933usize).copied(),
            "__c_930" => self.vm.globals_i32.get(934usize).copied(),
            "__c_931" => self.vm.globals_i32.get(935usize).copied(),
            "__c_932" => self.vm.globals_i32.get(936usize).copied(),
            "__c_933" => self.vm.globals_i32.get(937usize).copied(),
            "__c_934" => self.vm.globals_i32.get(938usize).copied(),
            "__c_935" => self.vm.globals_i32.get(939usize).copied(),
            "__c_936" => self.vm.globals_i32.get(940usize).copied(),
            "__c_937" => self.vm.globals_i32.get(941usize).copied(),
            "__c_938" => self.vm.globals_i32.get(942usize).copied(),
            "__c_939" => self.vm.globals_i32.get(943usize).copied(),
            "__c_940" => self.vm.globals_i32.get(944usize).copied(),
            "__c_941" => self.vm.globals_i32.get(945usize).copied(),
            "__c_942" => self.vm.globals_i32.get(946usize).copied(),
            "__c_943" => self.vm.globals_i32.get(947usize).copied(),
            "__c_944" => self.vm.globals_i32.get(948usize).copied(),
            "__c_945" => self.vm.globals_i32.get(949usize).copied(),
            "__c_946" => self.vm.globals_i32.get(950usize).copied(),
            "__c_947" => self.vm.globals_i32.get(951usize).copied(),
            "__c_948" => self.vm.globals_i32.get(952usize).copied(),
            "__c_949" => self.vm.globals_i32.get(953usize).copied(),
            "__c_950" => self.vm.globals_i32.get(954usize).copied(),
            "__c_951" => self.vm.globals_i32.get(955usize).copied(),
            "__c_952" => self.vm.globals_i32.get(956usize).copied(),
            "__c_953" => self.vm.globals_i32.get(957usize).copied(),
            "__c_954" => self.vm.globals_i32.get(958usize).copied(),
            "__c_955" => self.vm.globals_i32.get(959usize).copied(),
            "__c_956" => self.vm.globals_i32.get(960usize).copied(),
            "__c_957" => self.vm.globals_i32.get(961usize).copied(),
            "__c_958" => self.vm.globals_i32.get(962usize).copied(),
            "__c_959" => self.vm.globals_i32.get(963usize).copied(),
            "__c_960" => self.vm.globals_i32.get(964usize).copied(),
            "__c_961" => self.vm.globals_i32.get(965usize).copied(),
            "__c_962" => self.vm.globals_i32.get(966usize).copied(),
            "__c_963" => self.vm.globals_i32.get(967usize).copied(),
            "__c_964" => self.vm.globals_i32.get(968usize).copied(),
            "__c_965" => self.vm.globals_i32.get(969usize).copied(),
            "__c_966" => self.vm.globals_i32.get(970usize).copied(),
            "__c_967" => self.vm.globals_i32.get(971usize).copied(),
            "__c_968" => self.vm.globals_i32.get(972usize).copied(),
            "__c_969" => self.vm.globals_i32.get(973usize).copied(),
            "__c_970" => self.vm.globals_i32.get(974usize).copied(),
            "__c_971" => self.vm.globals_i32.get(975usize).copied(),
            "__c_972" => self.vm.globals_i32.get(976usize).copied(),
            "__c_973" => self.vm.globals_i32.get(977usize).copied(),
            "__c_974" => self.vm.globals_i32.get(978usize).copied(),
            "__c_975" => self.vm.globals_i32.get(979usize).copied(),
            "__c_976" => self.vm.globals_i32.get(980usize).copied(),
            "__c_977" => self.vm.globals_i32.get(981usize).copied(),
            "__c_978" => self.vm.globals_i32.get(982usize).copied(),
            "__c_979" => self.vm.globals_i32.get(983usize).copied(),
            "__c_980" => self.vm.globals_i32.get(984usize).copied(),
            "__c_981" => self.vm.globals_i32.get(985usize).copied(),
            "__c_982" => self.vm.globals_i32.get(986usize).copied(),
            "__c_983" => self.vm.globals_i32.get(987usize).copied(),
            "__c_984" => self.vm.globals_i32.get(988usize).copied(),
            "__c_985" => self.vm.globals_i32.get(989usize).copied(),
            "__c_986" => self.vm.globals_i32.get(990usize).copied(),
            "__c_987" => self.vm.globals_i32.get(991usize).copied(),
            "__c_988" => self.vm.globals_i32.get(992usize).copied(),
            "__c_989" => self.vm.globals_i32.get(993usize).copied(),
            "__c_990" => self.vm.globals_i32.get(994usize).copied(),
            "__c_991" => self.vm.globals_i32.get(995usize).copied(),
            "__c_992" => self.vm.globals_i32.get(996usize).copied(),
            "__c_993" => self.vm.globals_i32.get(997usize).copied(),
            "__c_994" => self.vm.globals_i32.get(998usize).copied(),
            "__c_995" => self.vm.globals_i32.get(999usize).copied(),
            "__c_996" => self.vm.globals_i32.get(1000usize).copied(),
            "__c_997" => self.vm.globals_i32.get(1001usize).copied(),
            "__c_998" => self.vm.globals_i32.get(1002usize).copied(),
            "__c_999" => self.vm.globals_i32.get(1003usize).copied(),
            "__c_1000" => self.vm.globals_i32.get(1004usize).copied(),
            "__c_1001" => self.vm.globals_i32.get(1005usize).copied(),
            "__c_1002" => self.vm.globals_i32.get(1006usize).copied(),
            "__c_1003" => self.vm.globals_i32.get(1007usize).copied(),
            "__c_1004" => self.vm.globals_i32.get(1008usize).copied(),
            "__c_1005" => self.vm.globals_i32.get(1009usize).copied(),
            "__c_1006" => self.vm.globals_i32.get(1010usize).copied(),
            "__c_1007" => self.vm.globals_i32.get(1011usize).copied(),
            "__c_1008" => self.vm.globals_i32.get(1012usize).copied(),
            "__c_1009" => self.vm.globals_i32.get(1013usize).copied(),
            "__c_1010" => self.vm.globals_i32.get(1014usize).copied(),
            "__c_1011" => self.vm.globals_i32.get(1015usize).copied(),
            "__c_1012" => self.vm.globals_i32.get(1016usize).copied(),
            "__c_1013" => self.vm.globals_i32.get(1017usize).copied(),
            "__c_1014" => self.vm.globals_i32.get(1018usize).copied(),
            "__c_1015" => self.vm.globals_i32.get(1019usize).copied(),
            "__c_1016" => self.vm.globals_i32.get(1020usize).copied(),
            "__c_1017" => self.vm.globals_i32.get(1021usize).copied(),
            "__c_1018" => self.vm.globals_i32.get(1022usize).copied(),
            "__c_1019" => self.vm.globals_i32.get(1023usize).copied(),
            "__c_1020" => self.vm.globals_i32.get(1024usize).copied(),
            "__c_1021" => self.vm.globals_i32.get(1025usize).copied(),
            "__c_1022" => self.vm.globals_i32.get(1026usize).copied(),
            "__c_1023" => self.vm.globals_i32.get(1027usize).copied(),
            "__c_1024" => self.vm.globals_i32.get(1028usize).copied(),
            "__c_1025" => self.vm.globals_i32.get(1029usize).copied(),
            "__c_1026" => self.vm.globals_i32.get(1030usize).copied(),
            "__c_1027" => self.vm.globals_i32.get(1031usize).copied(),
            "__c_1028" => self.vm.globals_i32.get(1032usize).copied(),
            "__c_1029" => self.vm.globals_i32.get(1033usize).copied(),
            "__c_1030" => self.vm.globals_i32.get(1034usize).copied(),
            "__c_1031" => self.vm.globals_i32.get(1035usize).copied(),
            "__c_1032" => self.vm.globals_i32.get(1036usize).copied(),
            "__c_1033" => self.vm.globals_i32.get(1037usize).copied(),
            "__c_1034" => self.vm.globals_i32.get(1038usize).copied(),
            "__c_1035" => self.vm.globals_i32.get(1039usize).copied(),
            "__c_1036" => self.vm.globals_i32.get(1040usize).copied(),
            "__c_1037" => self.vm.globals_i32.get(1041usize).copied(),
            "__c_1038" => self.vm.globals_i32.get(1042usize).copied(),
            "__c_1039" => self.vm.globals_i32.get(1043usize).copied(),
            "__c_1040" => self.vm.globals_i32.get(1044usize).copied(),
            "__c_1041" => self.vm.globals_i32.get(1045usize).copied(),
            "__c_1042" => self.vm.globals_i32.get(1046usize).copied(),
            "__c_1043" => self.vm.globals_i32.get(1047usize).copied(),
            "__c_1044" => self.vm.globals_i32.get(1048usize).copied(),
            "__c_1045" => self.vm.globals_i32.get(1049usize).copied(),
            "__c_1046" => self.vm.globals_i32.get(1050usize).copied(),
            "__c_1047" => self.vm.globals_i32.get(1051usize).copied(),
            "__c_1048" => self.vm.globals_i32.get(1052usize).copied(),
            "__c_1049" => self.vm.globals_i32.get(1053usize).copied(),
            "__c_1050" => self.vm.globals_i32.get(1054usize).copied(),
            "__c_1051" => self.vm.globals_i32.get(1055usize).copied(),
            "__c_1052" => self.vm.globals_i32.get(1056usize).copied(),
            "__c_1053" => self.vm.globals_i32.get(1057usize).copied(),
            "__c_1054" => self.vm.globals_i32.get(1058usize).copied(),
            "__c_1055" => self.vm.globals_i32.get(1059usize).copied(),
            "__c_1056" => self.vm.globals_i32.get(1060usize).copied(),
            "__c_1057" => self.vm.globals_i32.get(1061usize).copied(),
            "__c_1058" => self.vm.globals_i32.get(1062usize).copied(),
            "__c_1059" => self.vm.globals_i32.get(1063usize).copied(),
            "__c_1060" => self.vm.globals_i32.get(1064usize).copied(),
            "__c_1061" => self.vm.globals_i32.get(1065usize).copied(),
            "__c_1062" => self.vm.globals_i32.get(1066usize).copied(),
            "__c_1063" => self.vm.globals_i32.get(1067usize).copied(),
            "__c_1064" => self.vm.globals_i32.get(1068usize).copied(),
            "__c_1065" => self.vm.globals_i32.get(1069usize).copied(),
            "__c_1066" => self.vm.globals_i32.get(1070usize).copied(),
            "__c_1067" => self.vm.globals_i32.get(1071usize).copied(),
            "__c_1068" => self.vm.globals_i32.get(1072usize).copied(),
            "__c_1069" => self.vm.globals_i32.get(1073usize).copied(),
            "__c_1070" => self.vm.globals_i32.get(1074usize).copied(),
            "__c_1071" => self.vm.globals_i32.get(1075usize).copied(),
            "__c_1072" => self.vm.globals_i32.get(1076usize).copied(),
            "__c_1073" => self.vm.globals_i32.get(1077usize).copied(),
            "__c_1074" => self.vm.globals_i32.get(1078usize).copied(),
            "__c_1075" => self.vm.globals_i32.get(1079usize).copied(),
            "__c_1076" => self.vm.globals_i32.get(1080usize).copied(),
            "__c_1077" => self.vm.globals_i32.get(1081usize).copied(),
            "__c_1078" => self.vm.globals_i32.get(1082usize).copied(),
            "__c_1079" => self.vm.globals_i32.get(1083usize).copied(),
            "__c_1080" => self.vm.globals_i32.get(1084usize).copied(),
            "__c_1081" => self.vm.globals_i32.get(1085usize).copied(),
            "__c_1082" => self.vm.globals_i32.get(1086usize).copied(),
            "__c_1083" => self.vm.globals_i32.get(1087usize).copied(),
            "__c_1084" => self.vm.globals_i32.get(1088usize).copied(),
            "__c_1085" => self.vm.globals_i32.get(1089usize).copied(),
            "__c_1086" => self.vm.globals_i32.get(1090usize).copied(),
            "__c_1087" => self.vm.globals_i32.get(1091usize).copied(),
            "__c_1088" => self.vm.globals_i32.get(1092usize).copied(),
            "__c_1089" => self.vm.globals_i32.get(1093usize).copied(),
            "__c_1090" => self.vm.globals_i32.get(1094usize).copied(),
            "__c_1091" => self.vm.globals_i32.get(1095usize).copied(),
            "__c_1092" => self.vm.globals_i32.get(1096usize).copied(),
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

