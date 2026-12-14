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

//! Generated native Rust WebAssembly substitute descriptors `85900_15192`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 49usize, 50usize, 51usize, 52usize, 53usize, 54usize, 55usize, 56usize, 57usize, 58usize, 59usize, 60usize, 61usize, 62usize, 63usize, 64usize, 65usize, 66usize, 67usize, 68usize, 69usize, 70usize, 71usize, 72usize, 73usize, 74usize, 75usize, 76usize, 77usize, 78usize, 79usize, 80usize, 81usize, 82usize, 83usize, 84usize, 85usize, 86usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 93usize, 94usize, 95usize, 96usize, 97usize, 98usize, 99usize, 100usize, 101usize, 102usize, 103usize, 104usize, 105usize, 106usize, 107usize, 108usize, 109usize, 110usize, 111usize, 112usize, 113usize, 114usize, 115usize, 116usize, 117usize, 118usize, 119usize, 120usize, 121usize, 122usize, 123usize, 124usize, 125usize, 126usize, 127usize, 128usize, 129usize, 130usize, 131usize, 132usize, 133usize, 134usize, 135usize, 136usize, 137usize, 138usize, 139usize, 140usize, 141usize, 142usize, 143usize, 144usize, 145usize, 146usize, 147usize, 148usize, 149usize, 150usize, 151usize, 152usize, 153usize, 154usize, 155usize, 156usize, 157usize, 158usize, 159usize, 160usize, 161usize, 162usize, 163usize, 164usize, 165usize, 166usize, 167usize, 168usize, 169usize, 170usize, 171usize, 172usize, 173usize, 174usize, 175usize, 176usize, 177usize, 178usize, 179usize, 180usize, 181usize, 182usize, 183usize, 184usize, 185usize, 186usize, 187usize, 188usize, 189usize, 190usize, 191usize, 192usize, 193usize, 194usize, 195usize, 196usize, 197usize, 198usize, 199usize, 200usize, 201usize, 202usize, 203usize, 204usize, 205usize, 206usize, 207usize, 208usize, 209usize, 210usize, 211usize, 212usize, 213usize, 214usize, 215usize, 216usize, 217usize, 218usize, 219usize, 220usize, 221usize, 222usize, 223usize, 224usize, 225usize, 226usize, 227usize, 228usize, 229usize, 230usize, 231usize, 232usize, 233usize, 234usize, 235usize, 236usize, 237usize, 238usize, 239usize, 240usize, 241usize, 242usize, 243usize, 244usize, 245usize, 246usize, 247usize, 248usize, 249usize, 250usize, 251usize, 252usize, 253usize, 254usize, 255usize, 256usize, 257usize, 258usize, 259usize, 260usize, 261usize, 262usize, 263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 269usize, 270usize, 271usize, 272usize, 273usize, 274usize, 275usize, 276usize, 277usize, 278usize, 279usize, 280usize, 281usize, 282usize, 283usize, 284usize, 285usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 292usize, 293usize, 294usize, 295usize, 296usize, 297usize, 298usize, 299usize, 300usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 311usize, 312usize, 313usize, 314usize, 315usize, 316usize, 317usize, 318usize, 319usize, 320usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 327usize, 328usize, 329usize, 330usize, 331usize, 332usize, 333usize, 334usize, 335usize, 336usize, 337usize, 338usize, 339usize, 340usize, 341usize, 342usize, 343usize, 344usize, 345usize, 346usize, 347usize, 348usize, 349usize, 350usize, 351usize, 352usize, 353usize, 354usize, 355usize, 356usize, 357usize, 358usize, 359usize, 360usize, 361usize, 362usize, 363usize, 364usize, 365usize, 366usize, 367usize, 368usize, 369usize, 370usize, 371usize, 372usize, 373usize, 374usize, 375usize, 376usize, 377usize, 378usize, 379usize, 380usize, 381usize, 382usize, 383usize, 384usize, 385usize, 386usize, 387usize, 388usize, 389usize, 390usize, 391usize, 392usize, 393usize, 394usize, 395usize, 396usize, 397usize, 398usize, 399usize, 400usize, 401usize, 402usize, 403usize, 404usize, 405usize, 406usize, 407usize, 408usize, 409usize, 410usize, 411usize, 412usize, 413usize, 414usize, 415usize, 416usize, 417usize, 418usize, 419usize, 420usize, 421usize, 422usize, 423usize, 424usize, 425usize, 426usize, 427usize, 428usize, 429usize, 430usize, 431usize, 432usize, 433usize, 434usize, 435usize, 436usize, 437usize, 438usize, 439usize, 440usize, 441usize, 442usize, 443usize, 444usize, 445usize, 446usize, 447usize, 448usize, 449usize, 450usize, 451usize, 452usize, 453usize, 454usize, 455usize, 456usize, 457usize, 458usize, 459usize, 460usize, 461usize, 462usize, 463usize, 464usize, 465usize, 466usize, 467usize, 468usize, 469usize, 470usize, 471usize, 472usize, 473usize, 474usize, 475usize, 476usize, 477usize, 478usize, 479usize, 480usize, 481usize, 482usize, 483usize, 484usize, 485usize, 486usize, 487usize, 488usize, 489usize, 490usize, 491usize, 492usize, 493usize, 494usize, 495usize, 496usize, 497usize, 498usize, 499usize, 500usize, 501usize, 502usize, 503usize, 504usize, 505usize, 506usize, 507usize, 508usize, 509usize, 510usize, 511usize, 512usize, 513usize, 514usize, 515usize, 516usize, 517usize, 518usize, 519usize, 520usize, 521usize, 522usize, 523usize, 524usize, 525usize, 526usize, 527usize, 528usize, 529usize, 530usize, 531usize, 532usize, 533usize, 534usize, 535usize, 536usize, 537usize, 538usize, 539usize, 540usize, 541usize, 542usize, 543usize, 544usize, 545usize, 546usize, 547usize, 548usize, 549usize, 550usize, 551usize, 552usize, 553usize, 554usize, 555usize, 556usize, 557usize, 558usize, 559usize, 560usize, 561usize, 562usize, 563usize, 564usize, 565usize, 566usize, 567usize, 568usize, 569usize, 570usize, 571usize, 572usize, 573usize, 574usize, 575usize, 576usize, 577usize, 578usize, 579usize, 580usize, 581usize, 582usize, 583usize, 584usize, 585usize, 586usize, 587usize, 588usize, 589usize, 590usize, 591usize, 592usize, 593usize, 594usize, 595usize, 596usize, 597usize, 598usize, 599usize, 600usize, 601usize, 602usize, 603usize, 604usize, 605usize, 606usize, 607usize, 608usize, 609usize, 610usize, 611usize, 612usize, 613usize, 614usize, 615usize, 616usize, 617usize, 618usize, 619usize, 620usize, 621usize, 622usize, 623usize, 624usize, 625usize, 626usize, 627usize, 628usize, 629usize, 630usize, 631usize, 632usize, 633usize, 634usize, 635usize, 636usize, 637usize, 638usize, 639usize, 640usize, 641usize, 642usize, 643usize, 644usize, 645usize, 646usize, 647usize, 648usize, 649usize, 650usize, 651usize, 652usize, 653usize, 654usize, 655usize, 656usize, 657usize, 658usize, 659usize, 660usize, 661usize, 662usize, 663usize, 664usize, 665usize, 666usize, 667usize, 668usize, 669usize, 670usize, 671usize, 672usize, 673usize, 674usize, 675usize, 676usize, 677usize, 678usize, 679usize, 680usize, 681usize, 682usize, 683usize, 684usize, 685usize, 686usize, 687usize, 688usize, 689usize, 690usize, 691usize, 692usize, 693usize, 694usize, 695usize, 696usize, 697usize, 698usize, 699usize, 700usize, 701usize, 702usize, 703usize, 704usize, 705usize, 706usize, 707usize, 708usize, 709usize, 710usize, 711usize, 712usize, 713usize, 714usize, 715usize, 716usize, 717usize, 718usize, 719usize, 720usize, 721usize, 722usize, 723usize, 724usize, 725usize, 726usize, 727usize, 728usize, 729usize, 730usize, 731usize, 732usize, 733usize, 734usize, 735usize, 736usize, 737usize, 738usize, 739usize, 740usize, 741usize, 742usize, 743usize, 744usize, 745usize, 746usize, 747usize, 748usize, 749usize, 750usize, 751usize, 752usize, 753usize, 754usize, 755usize, 756usize, 757usize, 758usize, 759usize, 760usize, 761usize, 762usize, 763usize, 764usize, 765usize, 766usize, 767usize, 768usize, 769usize, 770usize, 771usize, 772usize, 773usize, 774usize, 775usize, 776usize, 777usize, 778usize, 779usize, 780usize, 781usize, 782usize, 783usize, 784usize, 785usize, 786usize, 787usize, 788usize, 789usize, 790usize, 791usize, 792usize, 793usize, 794usize, 795usize, 796usize, 797usize, 798usize, 799usize, 800usize, 801usize, 802usize, 803usize, 804usize, 805usize, 806usize, 807usize, 808usize, 809usize, 810usize, 811usize, 812usize, 813usize, 814usize, 815usize, 816usize, 817usize, 818usize, 819usize, 820usize, 821usize, 822usize, 823usize, 824usize, 825usize, 826usize, 827usize, 828usize, 829usize, 830usize, 831usize, 832usize, 833usize, 834usize, 835usize, 836usize, 837usize, 838usize, 839usize, 840usize, 841usize, 842usize, 843usize, 844usize, 845usize, 846usize, 847usize, 848usize, 849usize, 850usize, 851usize, 852usize, 853usize, 854usize, 855usize, 856usize, 857usize, 858usize, 859usize, 860usize, 861usize, 862usize, 863usize, 864usize, 865usize, 866usize, 867usize, 868usize, 869usize, 870usize, 871usize, 872usize, 873usize, 874usize, 875usize, 876usize, 877usize, 878usize, 879usize, 880usize, 881usize, 882usize, 883usize, 884usize, 885usize, 886usize, 887usize, 888usize, 889usize, 890usize, 891usize, 892usize, 893usize, 894usize, 895usize, 896usize, 897usize, 898usize, 899usize, 900usize, 901usize, 902usize, 903usize, 904usize, 905usize, 906usize, 907usize, 908usize, 909usize, 910usize, 911usize, 912usize, 913usize, 914usize, 915usize, 916usize, 917usize, 918usize, 919usize, 920usize, 921usize, 922usize, 923usize, 924usize, 925usize, 926usize, 927usize, 928usize, 929usize, 930usize, 931usize, 932usize, 933usize, 934usize, 935usize, 936usize, 937usize, 938usize, 939usize, 940usize, 941usize, 942usize, 943usize, 944usize, 945usize, 946usize, 947usize, 948usize, 949usize, 950usize, 951usize, 952usize, 953usize, 954usize, 955usize, 956usize, 957usize, 958usize, 959usize, 960usize, 961usize, 962usize, 963usize, 964usize, 965usize, 966usize, 967usize, 968usize, 969usize, 970usize, 971usize, 972usize, 973usize, 974usize, 975usize, 976usize, 977usize, 978usize, 979usize, 980usize, 981usize, 982usize, 983usize, 984usize, 985usize, 986usize, 987usize, 988usize, 989usize, 990usize, 991usize, 992usize, 993usize, 994usize, 995usize, 996usize, 997usize, 998usize, 999usize, 1000usize, 1001usize, 1002usize, 1003usize, 1004usize, 1005usize, 1006usize, 1007usize, 1008usize, 1009usize, 1010usize, 1011usize, 1012usize, 1013usize, 1014usize, 1015usize, 1016usize, 1017usize, 1018usize, 1019usize, 1020usize, 1021usize, 1022usize, 1023usize, 1024usize, 1025usize, 1026usize, 1027usize, 1028usize, 1029usize, 1030usize, 1031usize, 1032usize, 1033usize, 1034usize, 1035usize, 1036usize, 1037usize, 1038usize, 1039usize, 1040usize, 1041usize, 1042usize, 1043usize, 1044usize, 1045usize, 1046usize, 1047usize, 1048usize, 1049usize, 1050usize, 1051usize, 1052usize, 1053usize, 1054usize, 1055usize, 1056usize, 1057usize, 1058usize, 1059usize, 1060usize, 1061usize, 1062usize, 1063usize, 1064usize, 1065usize, 1066usize, 1067usize, 1068usize, 1069usize, 1070usize, 1071usize, 1072usize, 1073usize, 1074usize, 1075usize, 1076usize, 1077usize, 1078usize, 1079usize, 1080usize, 1081usize, 1082usize, 1083usize, 1084usize, 1085usize, 1086usize, 1087usize, 1088usize, 1089usize, 1090usize, 1091usize];
const FN_0_CALLEES: &[usize] = &[213usize];
const FN_1_CALLEES: &[usize] = &[0usize, 213usize];
const FN_2_CALLEES: &[usize] = &[0usize, 213usize];
const FN_3_CALLEES: &[usize] = &[0usize, 213usize];
const FN_4_CALLEES: &[usize] = &[0usize, 213usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 213usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 213usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 213usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 213usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 213usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 213usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 6usize, 213usize];
const FN_12_CALLEES: &[usize] = &[0usize, 153usize];
const FN_13_CALLEES: &[usize] = &[0usize, 153usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 213usize];
const FN_19_CALLEES: &[usize] = &[0usize, 213usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 213usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 213usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 153usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 213usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 213usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 213usize];
const FN_29_CALLEES: &[usize] = &[0usize, 213usize];
const FN_30_CALLEES: &[usize] = &[0usize, 213usize];
const FN_31_CALLEES: &[usize] = &[0usize, 213usize];
const FN_32_CALLEES: &[usize] = &[0usize, 213usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 154usize, 0usize, 213usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 154usize, 1usize, 213usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 213usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 213usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 154usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 154usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 155usize];
const FN_40_CALLEES: &[usize] = &[0usize, 155usize];
const FN_41_CALLEES: &[usize] = &[0usize, 155usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 154usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 213usize, 154usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 153usize, 213usize, 2usize, 214usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 156usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 213usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 213usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 213usize];
const FN_58_CALLEES: &[usize] = &[0usize, 213usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 213usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 213usize];
const FN_64_CALLEES: &[usize] = &[0usize, 213usize];
const FN_65_CALLEES: &[usize] = &[0usize, 213usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 213usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 213usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 213usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 213usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 213usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 213usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 213usize];
const FN_73_CALLEES: &[usize] = &[0usize, 157usize];
const FN_74_CALLEES: &[usize] = &[0usize, 157usize];
const FN_75_CALLEES: &[usize] = &[0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_81_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_82_GLOBALS: &[usize] = &[15usize];
const FN_82_CALLEES: &[usize] = &[0usize, 45usize];
const FN_83_GLOBALS: &[usize] = &[8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_84_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 157usize, 213usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 157usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 157usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 213usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 213usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 213usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 157usize, 213usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 157usize, 213usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 213usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 213usize];
const FN_96_CALLEES: &[usize] = &[0usize, 213usize];
const FN_97_CALLEES: &[usize] = &[0usize, 213usize];
const FN_98_CALLEES: &[usize] = &[0usize, 213usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 213usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 213usize, 0usize, 154usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 157usize];
const FN_105_CALLEES: &[usize] = &[0usize, 27usize];
const FN_106_CALLEES: &[usize] = &[0usize, 51usize];
const FN_107_CALLEES: &[usize] = &[0usize, 52usize];
const FN_108_CALLEES: &[usize] = &[0usize, 53usize];
const FN_109_CALLEES: &[usize] = &[0usize, 54usize];
const FN_110_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 55usize];
const FN_112_CALLEES: &[usize] = &[0usize, 56usize];
const FN_113_CALLEES: &[usize] = &[0usize, 60usize];
const FN_114_CALLEES: &[usize] = &[0usize, 61usize];
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 49usize, 3usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 213usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 213usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 213usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 213usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 213usize, 49usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 213usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 213usize, 0usize, 153usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 213usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 213usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 213usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 213usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 213usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 50usize, 1usize, 8usize, 0usize, 0usize, 1usize, 215usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 49usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 216usize];
const FN_136_CALLEES: &[usize] = &[0usize, 158usize];
const FN_137_CALLEES: &[usize] = &[0usize, 158usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 213usize];
const FN_143_CALLEES: &[usize] = &[0usize, 213usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 49usize, 8usize, 1usize, 0usize, 215usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 49usize, 1usize, 2usize, 8usize, 1usize, 215usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 213usize, 1usize, 51usize, 49usize, 50usize, 0usize, 8usize, 0usize, 0usize, 215usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 50usize, 2usize, 49usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 213usize, 49usize, 51usize, 2usize, 1usize, 8usize, 0usize, 215usize, 34usize, 1usize, 154usize, 0usize, 0usize, 160usize, 50usize, 161usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 213usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 213usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 213usize];
const FN_155_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_CALLEES: &[usize] = &[0usize, 35usize];
const FN_161_CALLEES: &[usize] = &[0usize, 89usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_CALLEES: &[usize] = &[0usize, 91usize];
const FN_165_CALLEES: &[usize] = &[0usize, 213usize];
const FN_166_CALLEES: &[usize] = &[0usize, 213usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 213usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 213usize];
const FN_170_CALLEES: &[usize] = &[0usize, 213usize];
const FN_171_GLOBALS: &[usize] = &[97usize, 98usize];
const FN_171_CALLEES: &[usize] = &[0usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[1081usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[1081usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 154usize, 155usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 162usize, 0usize, 154usize, 155usize, 53usize, 9usize, 20usize, 217usize, 163usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 215usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 215usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 213usize, 52usize, 164usize, 1usize, 165usize, 166usize, 167usize, 0usize, 19usize, 17usize, 162usize, 155usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 52usize, 164usize, 213usize, 3usize, 168usize, 169usize, 166usize, 1usize, 0usize, 215usize];
const FN_182_GLOBALS: &[usize] = &[33usize, 45usize, 174usize, 266usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 213usize];
const FN_183_GLOBALS: &[usize] = &[79usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 213usize];
const FN_184_GLOBALS: &[usize] = &[56usize, 45usize, 57usize, 51usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 3usize, 52usize, 56usize, 59usize, 60usize, 215usize];
const FN_185_GLOBALS: &[usize] = &[49usize, 51usize, 52usize, 50usize, 45usize, 266usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 3usize, 59usize, 215usize];
const FN_186_GLOBALS: &[usize] = &[8usize, 24usize, 28usize, 25usize, 27usize];
const FN_186_CALLEES: &[usize] = &[0usize, 153usize, 55usize, 213usize, 13usize, 3usize, 12usize, 8usize, 59usize, 155usize, 1usize, 20usize, 2usize, 50usize, 54usize, 215usize];
const FN_187_GLOBALS: &[usize] = &[598usize];
const FN_187_CALLEES: &[usize] = &[0usize, 61usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_GLOBALS: &[usize] = &[28usize, 33usize, 32usize, 34usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 59usize, 3usize, 6usize, 4usize, 52usize, 167usize, 155usize, 54usize, 163usize, 2usize, 215usize];
const FN_190_GLOBALS: &[usize] = &[39usize, 40usize, 42usize, 43usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_GLOBALS: &[usize] = &[39usize, 40usize, 41usize, 44usize, 45usize];
const FN_191_CALLEES: &[usize] = &[0usize, 53usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 53usize, 68usize, 0usize];
const FN_193_GLOBALS: &[usize] = &[266usize, 45usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 213usize, 53usize, 59usize, 1usize];
const FN_194_GLOBALS: &[usize] = &[56usize, 57usize, 266usize, 45usize];
const FN_194_CALLEES: &[usize] = &[0usize, 53usize, 59usize, 213usize, 7usize, 1usize, 215usize, 9usize, 2usize];
const FN_195_GLOBALS: &[usize] = &[49usize, 51usize, 52usize, 50usize, 266usize, 45usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 213usize, 53usize, 59usize, 13usize, 215usize, 3usize];
const FN_196_GLOBALS: &[usize] = &[24usize, 27usize, 28usize, 29usize, 25usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 213usize, 53usize, 59usize, 60usize, 61usize, 7usize, 215usize, 154usize, 217usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 213usize, 19usize, 0usize, 17usize];
const FN_198_GLOBALS: &[usize] = &[33usize, 598usize, 28usize, 29usize, 32usize, 34usize];
const FN_198_CALLEES: &[usize] = &[0usize, 53usize, 59usize, 213usize, 1usize, 5usize, 61usize, 69usize, 7usize, 215usize, 154usize, 217usize, 163usize, 167usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 52usize, 164usize, 165usize, 166usize, 167usize];
const FN_200_CALLEES: &[usize] = &[0usize, 213usize, 4usize, 170usize, 171usize, 7usize, 52usize, 5usize, 0usize, 215usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 53usize, 213usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 5usize, 213usize];
const FN_204_CALLEES: &[usize] = &[0usize, 213usize, 13usize, 53usize, 3usize, 1usize, 215usize, 2usize, 5usize, 172usize];
const FN_205_CALLEES: &[usize] = &[0usize, 213usize, 2usize, 0usize, 1usize, 13usize, 4usize, 53usize, 215usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_GLOBALS: &[usize] = &[32usize, 28usize, 29usize];
const FN_207_CALLEES: &[usize] = &[0usize, 59usize];
const FN_208_GLOBALS: &[usize] = &[34usize];
const FN_208_CALLEES: &[usize] = &[0usize, 2usize, 213usize, 1usize, 53usize, 59usize];
const FN_209_GLOBALS: &[usize] = &[45usize, 33usize];
const FN_209_CALLEES: &[usize] = &[0usize, 53usize, 59usize, 1usize, 1usize, 8usize];
const FN_210_GLOBALS: &[usize] = &[45usize, 5usize, 33usize, 34usize];
const FN_210_CALLEES: &[usize] = &[0usize, 13usize, 53usize, 59usize, 1usize, 213usize, 3usize, 2usize, 5usize, 4usize, 215usize];
const FN_211_GLOBALS: &[usize] = &[45usize, 33usize, 34usize];
const FN_211_CALLEES: &[usize] = &[0usize, 13usize, 53usize, 59usize, 1usize, 3usize, 2usize, 5usize, 4usize, 215usize];
const FN_212_GLOBALS: &[usize] = &[45usize, 33usize];
const FN_212_CALLEES: &[usize] = &[0usize, 13usize, 53usize, 59usize, 1usize, 5usize, 3usize, 8usize, 213usize, 215usize];
const FN_213_CALLEES: &[usize] = &[0usize, 53usize, 1usize, 13usize, 4usize, 215usize];
const FN_214_CALLEES: &[usize] = &[0usize, 76usize, 13usize, 2usize, 1usize, 3usize, 215usize, 1usize, 5usize, 174usize, 213usize];
const FN_215_CALLEES: &[usize] = &[0usize, 104usize];
const FN_216_CALLEES: &[usize] = &[0usize];
const FN_217_GLOBALS: &[usize] = &[5usize];
const FN_217_CALLEES: &[usize] = &[0usize, 63usize, 218usize, 64usize, 213usize, 74usize];
const FN_218_CALLEES: &[usize] = &[0usize, 218usize];
const FN_219_GLOBALS: &[usize] = &[34usize, 45usize, 33usize, 32usize];
const FN_219_CALLEES: &[usize] = &[0usize, 213usize, 1usize, 53usize, 59usize, 1usize, 73usize, 0usize, 0usize, 2usize];
const FN_220_GLOBALS: &[usize] = &[205usize, 211usize, 46usize, 49usize, 52usize, 54usize, 59usize, 60usize, 62usize, 63usize, 375usize, 73usize, 75usize, 79usize, 94usize, 95usize, 101usize, 102usize, 120usize, 121usize, 123usize, 142usize, 143usize, 168usize, 174usize, 196usize, 266usize];
const FN_220_CALLEES: &[usize] = &[0usize, 59usize];
const FN_221_GLOBALS: &[usize] = &[598usize, 602usize, 606usize, 611usize, 613usize, 614usize, 1073usize, 1074usize, 1075usize];
const FN_221_CALLEES: &[usize] = &[0usize, 61usize];
const FN_222_GLOBALS: &[usize] = &[142usize, 144usize, 168usize, 204usize];
const FN_222_CALLEES: &[usize] = &[0usize, 59usize];
const FN_223_GLOBALS: &[usize] = &[282usize, 316usize, 347usize, 352usize, 361usize];
const FN_223_CALLEES: &[usize] = &[0usize, 59usize];
const FN_224_GLOBALS: &[usize] = &[248usize, 265usize, 278usize, 281usize, 319usize, 342usize, 354usize, 360usize, 364usize, 369usize, 53usize, 58usize, 198usize, 49usize];
const FN_224_CALLEES: &[usize] = &[0usize, 59usize];
const FN_225_GLOBALS: &[usize] = &[610usize, 611usize, 744usize, 883usize, 598usize];
const FN_225_CALLEES: &[usize] = &[0usize, 61usize];
const FN_226_CALLEES: &[usize] = &[0usize, 168usize, 169usize];
const FN_227_CALLEES: &[usize] = &[0usize, 7usize, 84usize, 2usize, 215usize];
const FN_228_CALLEES: &[usize] = &[0usize, 168usize, 169usize, 165usize];
const FN_229_GLOBALS: &[usize] = &[294usize, 299usize, 302usize, 313usize, 329usize, 336usize, 339usize, 342usize, 352usize, 355usize, 358usize, 361usize];
const FN_229_CALLEES: &[usize] = &[0usize, 59usize];
const FN_230_GLOBALS: &[usize] = &[288usize, 293usize, 297usize, 298usize, 303usize, 310usize, 316usize, 323usize, 328usize, 330usize, 331usize, 333usize, 340usize, 341usize, 348usize, 350usize, 354usize, 359usize, 360usize];
const FN_230_CALLEES: &[usize] = &[0usize, 59usize];
const FN_231_CALLEES: &[usize] = &[0usize, 213usize];
const FN_232_CALLEES: &[usize] = &[0usize, 0usize];
const FN_233_CALLEES: &[usize] = &[0usize, 213usize];
const FN_234_CALLEES: &[usize] = &[0usize, 213usize];
const FN_235_CALLEES: &[usize] = &[0usize, 213usize];
const FN_236_CALLEES: &[usize] = &[0usize, 213usize];
const FN_237_CALLEES: &[usize] = &[0usize];
const FN_238_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 3usize, 3usize, 7usize];
const FN_239_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 3usize];
const FN_240_CALLEES: &[usize] = &[0usize, 89usize, 213usize];
const FN_241_CALLEES: &[usize] = &[0usize, 89usize, 213usize];
const FN_242_CALLEES: &[usize] = &[0usize, 89usize, 213usize];
const FN_243_CALLEES: &[usize] = &[0usize, 89usize, 213usize];
const FN_244_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 213usize];
const FN_245_CALLEES: &[usize] = &[0usize, 213usize, 0usize, 72usize];
const FN_246_CALLEES: &[usize] = &[0usize, 213usize, 0usize, 13usize, 72usize];
const FN_247_CALLEES: &[usize] = &[0usize, 213usize, 0usize, 6usize, 72usize];
const FN_248_CALLEES: &[usize] = &[0usize, 213usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_249_CALLEES: &[usize] = &[0usize, 213usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_250_CALLEES: &[usize] = &[0usize, 13usize, 53usize, 213usize, 3usize, 215usize];
const FN_251_CALLEES: &[usize] = &[0usize, 213usize, 153usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 215usize, 99usize];
const FN_252_CALLEES: &[usize] = &[0usize, 213usize, 72usize, 13usize, 0usize, 3usize, 215usize, 99usize];
const FN_253_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 71usize, 153usize, 9usize, 4usize, 3usize];
const FN_254_CALLEES: &[usize] = &[0usize, 77usize, 102usize];
const FN_255_CALLEES: &[usize] = &[0usize, 213usize, 0usize, 100usize, 175usize, 75usize];
const FN_256_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 71usize, 153usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 77usize, 105usize];
const FN_258_CALLEES: &[usize] = &[0usize, 89usize, 213usize, 101usize, 175usize, 0usize, 100usize, 75usize];
const FN_259_CALLEES: &[usize] = &[0usize, 213usize];
const FN_260_CALLEES: &[usize] = &[0usize];
const FN_261_CALLEES: &[usize] = &[0usize];
const FN_262_CALLEES: &[usize] = &[0usize, 63usize];
const FN_263_CALLEES: &[usize] = &[0usize, 64usize, 213usize];
const FN_264_CALLEES: &[usize] = &[0usize, 213usize, 106usize];
const FN_265_CALLEES: &[usize] = &[0usize, 213usize, 104usize];
const FN_266_CALLEES: &[usize] = &[0usize, 213usize, 7usize, 5usize, 53usize, 1usize, 215usize];
const FN_267_CALLEES: &[usize] = &[0usize, 52usize, 213usize, 84usize, 166usize];
const FN_268_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 4usize, 4usize];
const FN_269_CALLEES: &[usize] = &[0usize, 7usize, 7usize, 213usize, 116usize, 2usize, 215usize];
const FN_270_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 72usize, 3usize, 215usize];
const FN_271_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 153usize];
const FN_272_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 153usize];
const FN_273_CALLEES: &[usize] = &[0usize, 119usize, 120usize];
const FN_274_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 5usize, 3usize];
const FN_275_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 5usize, 3usize];
const FN_276_CALLEES: &[usize] = &[0usize, 71usize, 122usize, 213usize, 153usize, 4usize];
const FN_277_CALLEES: &[usize] = &[0usize, 124usize, 123usize];
const FN_278_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 5usize, 3usize, 7usize, 3usize];
const FN_279_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 126usize];
const FN_280_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 71usize, 153usize, 96usize, 126usize, 0usize, 8usize];
const FN_281_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 71usize, 153usize, 12usize, 11usize, 0usize, 72usize];
const FN_282_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 71usize, 153usize, 11usize, 217usize];
const FN_283_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 71usize, 153usize, 0usize, 75usize, 106usize, 120usize];
const FN_284_CALLEES: &[usize] = &[0usize, 7usize, 124usize, 71usize, 213usize, 153usize];
const FN_285_CALLEES: &[usize] = &[0usize, 213usize];
const FN_286_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 153usize];
const FN_287_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 113usize];
const FN_288_CALLEES: &[usize] = &[0usize, 0usize];
const FN_289_CALLEES: &[usize] = &[0usize, 7usize, 7usize, 125usize, 116usize, 2usize, 215usize, 213usize];
const FN_290_CALLEES: &[usize] = &[0usize, 128usize, 213usize, 173usize, 61usize];
const FN_291_GLOBALS: &[usize] = &[598usize, 602usize, 606usize, 607usize, 608usize, 609usize, 610usize, 611usize];
const FN_291_CALLEES: &[usize] = &[0usize, 213usize, 158usize, 61usize, 78usize];
const FN_292_CALLEES: &[usize] = &[0usize, 7usize, 126usize, 123usize];
const FN_293_CALLEES: &[usize] = &[0usize, 213usize, 7usize, 71usize, 153usize, 0usize, 126usize, 123usize, 7usize, 3usize, 36usize, 86usize, 84usize];
const FN_294_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 213usize, 153usize, 1usize, 0usize, 114usize, 111usize, 17usize, 127usize, 79usize, 2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 0usize, 213usize, 0usize];
const FN_296_CALLEES: &[usize] = &[0usize, 7usize, 120usize, 0usize];
const FN_297_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 213usize, 153usize, 0usize, 0usize, 114usize, 111usize];
const FN_298_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 71usize, 213usize, 153usize, 15usize, 0usize, 114usize, 111usize, 3usize, 124usize, 125usize, 215usize, 111usize];
const FN_299_GLOBALS: &[usize] = &[602usize, 606usize, 607usize, 608usize, 609usize, 610usize, 611usize, 598usize];
const FN_299_CALLEES: &[usize] = &[0usize, 213usize, 112usize];
const FN_300_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 215usize];
const FN_301_CALLEES: &[usize] = &[0usize, 213usize];
const FN_302_GLOBALS: &[usize] = &[56usize, 45usize, 266usize, 57usize, 51usize];
const FN_302_CALLEES: &[usize] = &[0usize, 112usize, 118usize, 13usize, 3usize, 173usize, 93usize, 215usize];
const FN_303_GLOBALS: &[usize] = &[42usize, 43usize, 39usize, 40usize, 44usize, 41usize, 45usize, 266usize];
const FN_303_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 213usize, 173usize, 215usize];
const FN_304_GLOBALS: &[usize] = &[373usize];
const FN_304_CALLEES: &[usize] = &[0usize, 213usize];
const FN_305_GLOBALS: &[usize] = &[372usize];
const FN_305_CALLEES: &[usize] = &[0usize, 213usize];
const FN_306_GLOBALS: &[usize] = &[91usize, 628usize, 73usize, 96usize, 627usize, 93usize, 53usize, 92usize, 74usize];
const FN_306_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 53usize, 213usize, 112usize, 118usize, 102usize, 4usize, 215usize];
const FN_307_GLOBALS: &[usize] = &[79usize, 224usize];
const FN_307_CALLEES: &[usize] = &[0usize, 131usize, 213usize, 129usize];
const FN_308_GLOBALS: &[usize] = &[222usize, 223usize];
const FN_308_CALLEES: &[usize] = &[0usize, 129usize, 213usize, 133usize];
const FN_309_GLOBALS: &[usize] = &[221usize, 79usize, 248usize, 249usize];
const FN_309_CALLEES: &[usize] = &[0usize, 213usize, 133usize, 175usize, 129usize];
const FN_310_CALLEES: &[usize] = &[0usize, 213usize];
const FN_311_CALLEES: &[usize] = &[0usize, 213usize, 175usize];
const FN_312_CALLEES: &[usize] = &[0usize, 213usize, 129usize];
const FN_313_GLOBALS: &[usize] = &[363usize, 369usize];
const FN_313_CALLEES: &[usize] = &[0usize, 213usize, 131usize, 175usize];
const FN_314_GLOBALS: &[usize] = &[362usize, 73usize, 51usize, 59usize, 52usize, 75usize, 74usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 53usize, 213usize, 4usize, 215usize];
const FN_315_GLOBALS: &[usize] = &[28usize, 24usize, 27usize, 25usize];
const FN_315_CALLEES: &[usize] = &[0usize, 12usize, 213usize, 79usize, 91usize, 45usize, 59usize, 1usize, 89usize, 215usize, 13usize, 3usize, 0usize, 6usize, 72usize, 49usize];
const FN_316_GLOBALS: &[usize] = &[598usize];
const FN_316_CALLEES: &[usize] = &[0usize, 61usize, 213usize, 79usize, 42usize, 0usize, 6usize];
const FN_317_GLOBALS: &[usize] = &[97usize, 98usize];
const FN_317_CALLEES: &[usize] = &[0usize, 213usize];
const FN_318_GLOBALS: &[usize] = &[53usize];
const FN_318_CALLEES: &[usize] = &[0usize, 102usize];
const FN_319_GLOBALS: &[usize] = &[198usize, 53usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 140usize, 3usize, 130usize, 215usize, 124usize, 123usize];
const FN_320_GLOBALS: &[usize] = &[198usize];
const FN_320_CALLEES: &[usize] = &[0usize, 213usize, 102usize];
const FN_321_CALLEES: &[usize] = &[0usize, 67usize];
const FN_322_GLOBALS: &[usize] = &[79usize, 229usize];
const FN_322_CALLEES: &[usize] = &[0usize, 213usize, 131usize, 129usize];
const FN_323_GLOBALS: &[usize] = &[79usize, 225usize];
const FN_323_CALLEES: &[usize] = &[0usize, 213usize, 131usize, 129usize];
const FN_324_GLOBALS: &[usize] = &[227usize, 226usize, 79usize];
const FN_324_CALLEES: &[usize] = &[0usize, 213usize, 131usize, 129usize];
const FN_325_GLOBALS: &[usize] = &[79usize, 228usize];
const FN_325_CALLEES: &[usize] = &[0usize, 213usize, 131usize, 129usize];
const FN_326_GLOBALS: &[usize] = &[238usize, 239usize];
const FN_326_CALLEES: &[usize] = &[0usize, 213usize, 131usize, 129usize];
const FN_327_GLOBALS: &[usize] = &[240usize, 241usize];
const FN_327_CALLEES: &[usize] = &[0usize, 2usize, 213usize, 129usize];
const FN_328_GLOBALS: &[usize] = &[270usize];
const FN_328_CALLEES: &[usize] = &[0usize, 213usize, 129usize];
const FN_329_GLOBALS: &[usize] = &[271usize];
const FN_329_CALLEES: &[usize] = &[0usize, 213usize, 129usize];
const FN_330_GLOBALS: &[usize] = &[272usize];
const FN_330_CALLEES: &[usize] = &[0usize, 213usize, 131usize, 129usize];
const FN_331_GLOBALS: &[usize] = &[79usize, 275usize];
const FN_331_CALLEES: &[usize] = &[0usize, 213usize, 175usize];
const FN_332_GLOBALS: &[usize] = &[281usize];
const FN_332_CALLEES: &[usize] = &[0usize, 213usize, 175usize];
const FN_333_CALLEES: &[usize] = &[0usize, 213usize, 175usize];
const FN_334_CALLEES: &[usize] = &[0usize, 213usize, 129usize];
const FN_335_GLOBALS: &[usize] = &[332usize];
const FN_335_CALLEES: &[usize] = &[0usize, 213usize, 129usize];
const FN_336_GLOBALS: &[usize] = &[345usize, 346usize];
const FN_336_CALLEES: &[usize] = &[0usize, 213usize, 129usize];
const FN_337_GLOBALS: &[usize] = &[232usize];
const FN_337_CALLEES: &[usize] = &[0usize, 213usize, 131usize, 129usize];
const FN_338_GLOBALS: &[usize] = &[79usize, 235usize, 236usize, 237usize];
const FN_338_CALLEES: &[usize] = &[0usize, 213usize, 129usize];
const FN_339_GLOBALS: &[usize] = &[233usize, 234usize, 230usize, 79usize, 231usize];
const FN_339_CALLEES: &[usize] = &[0usize, 213usize, 129usize, 137usize, 131usize];
const FN_340_GLOBALS: &[usize] = &[250usize, 79usize];
const FN_340_CALLEES: &[usize] = &[0usize, 129usize, 213usize, 137usize, 131usize];
const FN_341_GLOBALS: &[usize] = &[253usize];
const FN_341_CALLEES: &[usize] = &[0usize, 129usize, 213usize, 131usize];
const FN_342_GLOBALS: &[usize] = &[251usize, 79usize, 252usize];
const FN_342_CALLEES: &[usize] = &[0usize, 129usize, 213usize, 137usize, 131usize];
const FN_343_GLOBALS: &[usize] = &[79usize, 259usize];
const FN_343_CALLEES: &[usize] = &[0usize, 213usize, 129usize, 131usize];
const FN_344_GLOBALS: &[usize] = &[257usize, 79usize, 258usize];
const FN_344_CALLEES: &[usize] = &[0usize, 129usize, 213usize, 137usize, 131usize];
const FN_345_CALLEES: &[usize] = &[0usize, 213usize];
const FN_346_CALLEES: &[usize] = &[0usize, 112usize];
const FN_347_CALLEES: &[usize] = &[0usize, 53usize, 213usize, 0usize, 0usize];
const FN_348_CALLEES: &[usize] = &[0usize, 18usize];
const FN_349_CALLEES: &[usize] = &[0usize, 213usize, 18usize, 111usize];
const FN_350_CALLEES: &[usize] = &[0usize, 19usize];
const FN_351_CALLEES: &[usize] = &[0usize, 19usize];
const FN_352_GLOBALS: &[usize] = &[1073usize, 1074usize, 1075usize, 602usize, 606usize, 607usize, 608usize, 609usize, 610usize, 611usize, 598usize, 744usize, 198usize, 53usize, 883usize, 366usize, 367usize, 368usize];
const FN_352_CALLEES: &[usize] = &[0usize, 213usize, 112usize];
const FN_353_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 19usize, 213usize, 2usize, 6usize, 3usize, 215usize, 135usize];
const FN_354_CALLEES: &[usize] = &[0usize, 2usize, 6usize, 213usize, 19usize, 116usize, 2usize];
const FN_355_CALLEES: &[usize] = &[0usize, 19usize, 4usize, 213usize, 116usize, 0usize];
const FN_356_GLOBALS: &[usize] = &[343usize, 364usize, 365usize];
const FN_356_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 6usize, 213usize, 7usize, 2usize, 112usize, 1usize, 3usize, 145usize, 134usize, 127usize, 117usize];
const FN_357_GLOBALS: &[usize] = &[67usize];
const FN_357_CALLEES: &[usize] = &[0usize, 4usize, 213usize, 19usize, 5usize];
const FN_358_GLOBALS: &[usize] = &[96usize];
const FN_358_CALLEES: &[usize] = &[0usize, 5usize, 213usize, 19usize, 5usize];
const FN_359_GLOBALS: &[usize] = &[365usize];
const FN_359_CALLEES: &[usize] = &[0usize, 3usize, 19usize, 213usize, 112usize, 6usize, 116usize];
const FN_360_GLOBALS: &[usize] = &[343usize];
const FN_360_CALLEES: &[usize] = &[0usize, 19usize, 116usize, 213usize];
const FN_361_GLOBALS: &[usize] = &[1082usize];
const FN_361_CALLEES: &[usize] = &[0usize, 53usize, 213usize, 92usize];
const FN_362_CALLEES: &[usize] = &[0usize, 53usize, 213usize, 93usize];
const FN_363_CALLEES: &[usize] = &[0usize, 53usize, 213usize, 173usize];
const FN_364_GLOBALS: &[usize] = &[45usize, 266usize];
const FN_364_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 53usize, 213usize, 3usize, 59usize, 215usize];
const FN_365_GLOBALS: &[usize] = &[41usize, 45usize, 266usize];
const FN_365_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 213usize, 173usize, 215usize];
const FN_366_GLOBALS: &[usize] = &[44usize, 45usize];
const FN_366_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 53usize, 213usize, 3usize, 173usize, 215usize, 128usize];
const FN_367_GLOBALS: &[usize] = &[42usize, 39usize, 40usize];
const FN_367_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 10usize, 3usize, 213usize, 128usize, 215usize, 129usize];
const FN_368_GLOBALS: &[usize] = &[372usize, 373usize, 42usize, 43usize, 39usize, 40usize, 41usize, 49usize, 50usize, 56usize, 57usize, 33usize, 34usize, 45usize, 266usize];
const FN_368_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 11usize, 4usize, 9usize, 3usize, 53usize, 213usize, 215usize];
const FN_369_GLOBALS: &[usize] = &[39usize, 40usize, 41usize, 44usize, 45usize];
const FN_369_CALLEES: &[usize] = &[0usize, 20usize, 59usize];
const FN_370_GLOBALS: &[usize] = &[39usize, 40usize, 42usize, 43usize];
const FN_370_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 4usize];
const FN_371_CALLEES: &[usize] = &[0usize, 5usize, 5usize, 213usize];
const FN_372_GLOBALS: &[usize] = &[56usize, 57usize, 266usize, 45usize];
const FN_372_CALLEES: &[usize] = &[0usize, 5usize, 20usize, 59usize, 213usize, 13usize, 53usize, 3usize, 215usize, 5usize, 111usize, 135usize];
const FN_373_GLOBALS: &[usize] = &[56usize, 266usize, 45usize];
const FN_373_CALLEES: &[usize] = &[0usize, 5usize, 213usize, 20usize, 59usize, 23usize, 5usize];
const FN_374_GLOBALS: &[usize] = &[79usize];
const FN_374_CALLEES: &[usize] = &[0usize, 5usize, 213usize, 20usize, 59usize, 130usize, 24usize];
const FN_375_GLOBALS: &[usize] = &[24usize, 27usize, 25usize, 28usize, 29usize];
const FN_375_CALLEES: &[usize] = &[0usize, 5usize, 20usize, 59usize, 213usize, 21usize, 5usize];
const FN_376_GLOBALS: &[usize] = &[73usize, 24usize, 51usize, 45usize, 52usize, 74usize, 75usize, 362usize, 59usize];
const FN_376_CALLEES: &[usize] = &[0usize, 5usize, 20usize, 59usize, 213usize, 0usize, 111usize, 26usize, 13usize, 130usize, 3usize, 28usize, 215usize, 129usize];
const FN_377_GLOBALS: &[usize] = &[59usize, 96usize, 67usize, 51usize, 52usize, 198usize, 53usize, 366usize, 368usize, 343usize, 344usize, 364usize, 365usize, 363usize, 369usize, 362usize];
const FN_377_CALLEES: &[usize] = &[0usize, 5usize, 213usize, 0usize, 111usize, 21usize, 53usize, 130usize, 20usize, 59usize, 175usize, 24usize, 27usize];
const FN_378_GLOBALS: &[usize] = &[91usize, 628usize, 49usize, 50usize, 92usize];
const FN_378_CALLEES: &[usize] = &[0usize, 5usize, 20usize, 59usize, 8usize, 213usize, 13usize, 3usize, 30usize, 4usize, 9usize, 53usize, 215usize];
const FN_379_CALLEES: &[usize] = &[0usize, 213usize, 175usize];
const FN_380_CALLEES: &[usize] = &[0usize, 213usize, 175usize];
const FN_381_CALLEES: &[usize] = &[0usize, 53usize, 213usize, 112usize];
const FN_382_CALLEES: &[usize] = &[0usize, 112usize, 213usize];
const FN_383_GLOBALS: &[usize] = &[363usize];
const FN_383_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 213usize, 23usize, 112usize];
const FN_384_GLOBALS: &[usize] = &[369usize];
const FN_384_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 213usize, 23usize, 112usize];
const FN_385_GLOBALS: &[usize] = &[59usize];
const FN_385_CALLEES: &[usize] = &[0usize, 173usize];
const FN_386_CALLEES: &[usize] = &[0usize, 20usize, 213usize, 5usize];
const FN_387_GLOBALS: &[usize] = &[364usize, 365usize];
const FN_387_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 5usize, 213usize];
const FN_388_GLOBALS: &[usize] = &[343usize, 344usize, 53usize, 883usize, 198usize];
const FN_388_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 5usize, 213usize, 8usize, 130usize];
const FN_389_GLOBALS: &[usize] = &[1075usize];
const FN_389_CALLEES: &[usize] = &[0usize, 8usize];
const FN_390_GLOBALS: &[usize] = &[602usize, 607usize, 606usize, 609usize, 608usize, 611usize, 610usize, 598usize, 744usize];
const FN_390_CALLEES: &[usize] = &[0usize, 8usize];
const FN_391_GLOBALS: &[usize] = &[53usize, 343usize, 198usize];
const FN_391_CALLEES: &[usize] = &[0usize, 172usize, 130usize, 213usize, 151usize, 165usize, 168usize, 169usize];
const FN_392_GLOBALS: &[usize] = &[1075usize, 294usize, 299usize, 301usize, 606usize, 302usize, 1073usize, 313usize, 342usize, 608usize, 329usize, 365usize, 336usize, 339usize, 352usize, 344usize, 343usize, 59usize, 355usize, 198usize, 356usize, 610usize, 357usize, 53usize, 358usize, 883usize, 361usize];
const FN_392_CALLEES: &[usize] = &[0usize, 150usize, 130usize, 59usize, 151usize, 165usize, 175usize, 132usize];
const FN_393_GLOBALS: &[usize] = &[1075usize, 288usize, 293usize, 297usize, 298usize, 303usize, 310usize, 1073usize, 316usize, 323usize, 325usize, 365usize, 326usize, 328usize, 330usize, 331usize, 333usize, 53usize, 364usize, 198usize, 343usize, 59usize, 340usize, 341usize, 348usize, 344usize, 349usize, 350usize, 1074usize, 354usize, 744usize, 359usize, 360usize];
const FN_393_CALLEES: &[usize] = &[0usize, 150usize, 130usize, 59usize, 151usize, 168usize, 169usize, 175usize, 172usize, 213usize, 132usize, 148usize];
const FN_394_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 167usize, 164usize, 2usize, 215usize];
const FN_395_CALLEES: &[usize] = &[0usize, 53usize, 213usize, 122usize, 71usize, 153usize, 123usize];
const FN_396_CALLEES: &[usize] = &[0usize, 153usize, 111usize, 85usize, 213usize, 152usize, 170usize, 66usize];
const FN_397_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 2usize, 4usize, 153usize];
const FN_398_GLOBALS: &[usize] = &[49usize, 51usize, 53usize, 52usize, 50usize, 45usize];
const FN_398_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 213usize, 13usize, 53usize, 3usize, 215usize, 154usize, 111usize, 85usize, 152usize, 170usize, 118usize, 102usize];
const FN_399_CALLEES: &[usize] = &[0usize, 53usize, 213usize];
const FN_400_CALLEES: &[usize] = &[0usize, 52usize, 213usize];
const FN_401_CALLEES: &[usize] = &[0usize, 13usize, 96usize, 3usize, 215usize];
const FN_402_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 173usize];
const FN_403_CALLEES: &[usize] = &[0usize, 13usize, 166usize];
const FN_404_CALLEES: &[usize] = &[0usize, 153usize];
const FN_405_CALLEES: &[usize] = &[0usize, 138usize, 13usize, 4usize, 3usize, 215usize];
const FN_406_CALLEES: &[usize] = &[0usize, 173usize];
const FN_407_CALLEES: &[usize] = &[0usize, 137usize];
const FN_408_GLOBALS: &[usize] = &[1085usize, 1086usize];
const FN_408_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_409_CALLEES: &[usize] = &[0usize, 213usize, 153usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 215usize, 13usize];
const FN_410_CALLEES: &[usize] = &[0usize, 71usize, 213usize, 5usize, 7usize, 2usize, 157usize, 5usize, 215usize, 7usize];
const FN_411_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_412_CALLEES: &[usize] = &[0usize, 0usize];
const FN_413_CALLEES: &[usize] = &[0usize, 213usize, 13usize, 3usize, 215usize];
const FN_414_CALLEES: &[usize] = &[0usize, 4usize, 53usize, 213usize, 138usize];
const FN_415_CALLEES: &[usize] = &[0usize, 4usize, 53usize, 213usize, 138usize, 13usize, 4usize, 3usize, 215usize, 1usize];
const FN_416_CALLEES: &[usize] = &[0usize, 141usize, 13usize, 4usize, 3usize, 215usize];
const FN_417_GLOBALS: &[usize] = &[1083usize];
const FN_417_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 156usize];
const FN_418_GLOBALS: &[usize] = &[1085usize, 1086usize];
const FN_418_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_419_CALLEES: &[usize] = &[0usize, 13usize, 168usize, 169usize, 165usize];
const FN_420_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 213usize, 4usize, 4usize, 2usize, 215usize];
const FN_421_GLOBALS: &[usize] = &[113usize, 45usize, 114usize];
const FN_421_CALLEES: &[usize] = &[0usize, 155usize, 13usize, 3usize, 173usize, 215usize];
const FN_422_CALLEES: &[usize] = &[0usize, 213usize, 163usize];
const FN_423_GLOBALS: &[usize] = &[113usize];
const FN_423_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 173usize];
const FN_424_GLOBALS: &[usize] = &[39usize, 40usize];
const FN_424_CALLEES: &[usize] = &[0usize, 59usize];
const FN_425_GLOBALS: &[usize] = &[42usize, 43usize];
const FN_425_CALLEES: &[usize] = &[0usize, 59usize];
const FN_426_GLOBALS: &[usize] = &[39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 266usize];
const FN_426_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 59usize];
const FN_427_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 213usize];
const FN_428_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 213usize, 4usize, 4usize, 2usize, 215usize, 13usize, 165usize, 4usize, 137usize, 109usize];
const FN_429_GLOBALS: &[usize] = &[49usize, 51usize, 53usize, 50usize, 266usize, 45usize];
const FN_429_CALLEES: &[usize] = &[0usize, 213usize, 170usize, 163usize, 12usize, 173usize, 4usize, 13usize, 3usize, 215usize];
const FN_430_GLOBALS: &[usize] = &[49usize, 45usize, 50usize];
const FN_430_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 59usize];
const FN_431_GLOBALS: &[usize] = &[1083usize, 1088usize];
const FN_431_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_432_GLOBALS: &[usize] = &[49usize, 51usize, 63usize, 45usize, 50usize];
const FN_432_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 59usize];
const FN_433_CALLEES: &[usize] = &[0usize, 3usize, 80usize];
const FN_434_GLOBALS: &[usize] = &[1083usize];
const FN_434_CALLEES: &[usize] = &[0usize, 59usize, 83usize];
const FN_435_GLOBALS: &[usize] = &[199usize, 45usize, 266usize, 33usize, 174usize];
const FN_435_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 173usize, 170usize, 163usize, 71usize, 156usize];
const FN_436_GLOBALS: &[usize] = &[210usize];
const FN_436_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 59usize, 172usize];
const FN_437_GLOBALS: &[usize] = &[219usize, 248usize, 230usize, 267usize, 244usize, 250usize, 251usize, 257usize, 226usize, 227usize];
const FN_437_CALLEES: &[usize] = &[0usize, 168usize, 213usize, 12usize, 59usize];
const FN_438_GLOBALS: &[usize] = &[1083usize, 205usize, 211usize];
const FN_438_CALLEES: &[usize] = &[0usize, 59usize];
const FN_439_GLOBALS: &[usize] = &[1083usize, 49usize, 56usize, 45usize, 266usize, 33usize, 34usize, 39usize, 40usize, 42usize, 43usize, 50usize, 57usize];
const FN_439_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 213usize, 12usize, 6usize, 173usize];
const FN_440_CALLEES: &[usize] = &[0usize, 3usize, 81usize];
const FN_441_GLOBALS: &[usize] = &[210usize, 120usize, 121usize, 211usize];
const FN_441_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 59usize];
const FN_442_GLOBALS: &[usize] = &[1083usize];
const FN_442_CALLEES: &[usize] = &[0usize, 59usize, 82usize];
const FN_443_GLOBALS: &[usize] = &[45usize, 266usize, 39usize, 40usize, 42usize, 43usize, 33usize, 34usize, 56usize, 57usize, 49usize, 50usize, 1083usize, 24usize];
const FN_443_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 59usize, 6usize, 0usize, 107usize, 61usize, 108usize];
const FN_444_CALLEES: &[usize] = &[0usize, 4usize, 213usize, 176usize];
const FN_445_GLOBALS: &[usize] = &[39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize];
const FN_445_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 59usize];
const FN_446_GLOBALS: &[usize] = &[56usize, 45usize, 57usize];
const FN_446_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 59usize];
const FN_447_GLOBALS: &[usize] = &[53usize];
const FN_447_CALLEES: &[usize] = &[0usize, 4usize, 173usize, 7usize, 71usize, 213usize, 4usize, 2usize, 4usize, 2usize, 215usize];
const FN_448_GLOBALS: &[usize] = &[45usize, 33usize, 34usize];
const FN_448_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 3usize, 215usize];
const FN_449_GLOBALS: &[usize] = &[56usize, 51usize, 45usize, 52usize, 1083usize, 57usize, 266usize];
const FN_449_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 59usize, 163usize, 170usize, 61usize, 13usize, 3usize, 215usize];
const FN_450_GLOBALS: &[usize] = &[45usize, 266usize];
const FN_450_CALLEES: &[usize] = &[0usize, 213usize, 12usize, 59usize];
const FN_451_CALLEES: &[usize] = &[0usize, 0usize, 114usize, 111usize];
const FN_452_CALLEES: &[usize] = &[0usize, 213usize, 0usize];
const FN_453_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 71usize, 153usize, 0usize];
const FN_454_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 71usize, 153usize, 0usize];
const FN_455_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 213usize, 153usize, 0usize, 0usize, 1usize];
const FN_456_CALLEES: &[usize] = &[0usize, 7usize, 7usize, 71usize, 213usize, 153usize, 14usize, 1usize, 2usize, 116usize, 215usize, 0usize];
const FN_457_CALLEES: &[usize] = &[0usize, 213usize, 13usize, 7usize, 71usize, 153usize, 13usize, 1usize, 3usize, 15usize, 215usize, 53usize, 0usize];
const FN_458_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 213usize, 153usize, 16usize];
const FN_459_CALLEES: &[usize] = &[0usize, 213usize, 0usize];
const FN_460_CALLEES: &[usize] = &[0usize, 213usize, 0usize];
const FN_461_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 213usize, 71usize, 36usize, 153usize, 13usize, 3usize, 3usize, 15usize, 4usize, 215usize];
const FN_462_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 71usize, 153usize, 35usize, 0usize, 34usize, 1usize];
const FN_463_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 71usize, 213usize, 153usize, 36usize, 6usize, 3usize, 5usize, 215usize, 1usize, 0usize];
const FN_464_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 213usize, 71usize, 153usize, 15usize, 4usize, 3usize, 215usize];
const FN_465_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 71usize, 153usize, 0usize];
const FN_466_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 71usize, 213usize, 153usize, 37usize, 1usize, 3usize, 7usize, 215usize, 0usize];
const FN_467_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 213usize];
const FN_468_CALLEES: &[usize] = &[0usize, 7usize, 119usize];
const FN_469_CALLEES: &[usize] = &[0usize, 7usize, 121usize];
const FN_470_CALLEES: &[usize] = &[0usize, 7usize, 119usize, 213usize];
const FN_471_CALLEES: &[usize] = &[0usize, 0usize, 213usize];
const FN_472_CALLEES: &[usize] = &[0usize, 213usize, 0usize, 114usize, 111usize];
const FN_473_CALLEES: &[usize] = &[0usize, 16usize, 213usize, 7usize, 1usize, 112usize, 39usize, 0usize, 145usize, 6usize];
const FN_474_CALLEES: &[usize] = &[0usize, 38usize, 213usize, 153usize, 6usize, 146usize, 40usize, 16usize, 1usize, 112usize, 39usize, 0usize, 145usize, 7usize];
const FN_475_CALLEES: &[usize] = &[0usize, 38usize, 213usize, 153usize, 6usize, 40usize, 16usize];
const FN_476_CALLEES: &[usize] = &[0usize, 38usize, 213usize, 153usize, 1usize, 3usize, 6usize, 40usize, 16usize, 1usize];
const FN_477_CALLEES: &[usize] = &[0usize, 38usize, 213usize, 153usize, 6usize];
const FN_478_CALLEES: &[usize] = &[0usize, 38usize, 213usize, 153usize, 6usize, 7usize, 40usize, 123usize, 0usize];
const FN_479_CALLEES: &[usize] = &[0usize, 38usize, 213usize, 153usize, 6usize, 4usize, 2usize, 5usize, 40usize, 147usize, 19usize, 7usize];
const FN_480_CALLEES: &[usize] = &[0usize, 38usize, 213usize, 153usize, 7usize, 71usize, 1usize, 0usize];
const FN_481_CALLEES: &[usize] = &[0usize, 17usize, 213usize, 112usize, 7usize, 38usize, 153usize, 0usize, 145usize, 6usize];
const FN_482_CALLEES: &[usize] = &[0usize, 17usize, 7usize, 123usize, 213usize, 7usize, 0usize, 75usize, 106usize, 6usize];
const FN_483_CALLEES: &[usize] = &[0usize, 1usize, 213usize, 38usize, 112usize, 153usize, 2usize, 4usize, 2usize, 3usize, 7usize, 124usize, 123usize, 8usize, 127usize, 0usize, 6usize];
const FN_484_CALLEES: &[usize] = &[0usize, 38usize, 213usize, 153usize, 1usize, 1usize, 40usize, 5usize, 17usize, 112usize, 148usize, 149usize, 16usize, 7usize, 1usize, 6usize, 17usize, 18usize, 20usize];
const FN_485_CALLEES: &[usize] = &[0usize];
const FN_486_CALLEES: &[usize] = &[0usize];
const FN_487_CALLEES: &[usize] = &[0usize, 124usize, 149usize, 123usize, 0usize, 2usize];
const FN_488_CALLEES: &[usize] = &[0usize, 213usize, 111usize];
const FN_489_CALLEES: &[usize] = &[0usize, 13usize, 187usize, 145usize, 7usize, 120usize, 71usize, 213usize, 153usize, 38usize, 0usize, 113usize, 114usize, 0usize, 3usize, 0usize, 21usize, 188usize, 40usize, 150usize, 215usize];
const FN_490_CALLEES: &[usize] = &[0usize, 77usize, 189usize];
const FN_491_CALLEES: &[usize] = &[0usize, 190usize];
const FN_492_GLOBALS: &[usize] = &[329usize, 294usize, 302usize, 299usize, 300usize, 301usize, 313usize, 352usize, 336usize, 337usize, 338usize, 339usize, 342usize, 355usize, 356usize, 357usize, 358usize, 361usize];
const FN_492_CALLEES: &[usize] = &[0usize, 213usize, 112usize];
const FN_493_GLOBALS: &[usize] = &[323usize, 324usize, 325usize, 326usize, 327usize, 328usize, 288usize, 289usize, 290usize, 291usize, 292usize, 293usize, 330usize, 331usize, 297usize, 298usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 333usize, 316usize, 348usize, 349usize, 350usize, 340usize, 341usize, 354usize, 359usize, 360usize];
const FN_493_CALLEES: &[usize] = &[0usize, 213usize, 112usize];
const FN_494_GLOBALS: &[usize] = &[334usize, 335usize];
const FN_494_CALLEES: &[usize] = &[0usize, 213usize, 112usize];
const FN_495_CALLEES: &[usize] = &[0usize, 191usize, 53usize, 213usize, 122usize, 192usize, 10usize, 193usize, 129usize, 119usize];
const FN_496_CALLEES: &[usize] = &[0usize, 213usize];
const FN_497_GLOBALS: &[usize] = &[304usize, 303usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 292usize, 293usize, 291usize, 323usize, 324usize, 316usize, 325usize, 326usize, 328usize];
const FN_497_CALLEES: &[usize] = &[0usize, 213usize, 6usize];
const FN_498_CALLEES: &[usize] = &[0usize, 10usize, 143usize];
const FN_499_CALLEES: &[usize] = &[0usize, 213usize];
const FN_500_CALLEES: &[usize] = &[0usize, 213usize, 18usize, 111usize];
const FN_501_CALLEES: &[usize] = &[0usize, 3usize, 19usize];
const FN_502_CALLEES: &[usize] = &[0usize, 189usize, 213usize, 26usize];
const FN_503_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 213usize, 118usize, 152usize, 215usize, 129usize, 41usize];
const FN_504_GLOBALS: &[usize] = &[316usize];
const FN_504_CALLEES: &[usize] = &[0usize, 15usize, 213usize, 139usize, 138usize, 41usize, 13usize, 3usize, 118usize, 152usize, 215usize, 53usize, 10usize];
const FN_505_CALLEES: &[usize] = &[0usize, 19usize];
const FN_506_CALLEES: &[usize] = &[0usize, 2usize, 13usize, 19usize, 213usize, 14usize, 8usize, 26usize, 3usize, 3usize, 215usize];
const FN_507_CALLEES: &[usize] = &[0usize, 2usize, 13usize, 19usize, 213usize, 2usize, 26usize, 3usize, 3usize, 215usize, 124usize, 41usize];
const FN_508_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 19usize, 213usize, 2usize, 26usize, 3usize, 215usize, 124usize, 41usize];
const FN_509_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 19usize, 213usize, 112usize, 118usize, 41usize, 2usize];
const FN_510_CALLEES: &[usize] = &[0usize, 13usize, 19usize, 132usize, 3usize, 213usize, 2usize, 29usize, 215usize, 120usize, 41usize];
const FN_511_CALLEES: &[usize] = &[0usize, 26usize, 213usize, 2usize, 19usize, 41usize, 2usize];
const FN_512_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 3usize, 213usize, 112usize, 29usize, 26usize];
const FN_513_GLOBALS: &[usize] = &[277usize];
const FN_513_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 4usize, 213usize, 18usize, 112usize, 9usize, 41usize, 130usize];
const FN_514_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 4usize, 213usize, 18usize, 121usize, 41usize];
const FN_515_GLOBALS: &[usize] = &[59usize];
const FN_515_CALLEES: &[usize] = &[0usize, 26usize, 213usize, 2usize, 19usize, 112usize, 2usize, 130usize, 6usize, 18usize, 3usize, 41usize];
const FN_516_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 21usize, 6usize, 213usize, 2usize, 26usize, 18usize, 3usize, 41usize];
const FN_517_GLOBALS: &[usize] = &[59usize, 364usize, 261usize, 262usize, 263usize, 264usize];
const FN_517_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 0usize, 130usize, 173usize, 112usize, 175usize, 41usize, 26usize, 129usize];
const FN_518_GLOBALS: &[usize] = &[343usize, 59usize];
const FN_518_CALLEES: &[usize] = &[0usize, 7usize, 213usize, 173usize, 0usize, 130usize, 2usize, 19usize, 1usize, 2usize];
const FN_519_GLOBALS: &[usize] = &[265usize];
const FN_519_CALLEES: &[usize] = &[0usize, 213usize, 112usize, 19usize, 130usize, 131usize, 175usize, 41usize, 6usize, 118usize, 5usize, 2usize];
const FN_520_CALLEES: &[usize] = &[0usize, 19usize, 18usize, 191usize, 192usize, 193usize, 13usize, 26usize, 213usize, 3usize, 215usize, 151usize, 143usize, 41usize];
const FN_521_GLOBALS: &[usize] = &[277usize, 273usize, 274usize];
const FN_521_CALLEES: &[usize] = &[0usize, 213usize, 112usize, 137usize, 41usize, 130usize, 3usize, 19usize, 20usize, 22usize, 17usize, 19usize, 18usize, 26usize, 6usize, 123usize, 143usize, 16usize, 151usize, 6usize, 7usize];
const FN_522_GLOBALS: &[usize] = &[59usize];
const FN_522_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 136usize, 41usize, 141usize, 138usize, 139usize, 140usize, 0usize, 213usize, 118usize, 4usize, 130usize, 1usize, 3usize, 8usize, 2usize];
const FN_523_CALLEES: &[usize] = &[0usize, 6usize, 213usize, 2usize, 19usize, 123usize, 41usize];
const FN_524_GLOBALS: &[usize] = &[319usize];
const FN_524_CALLEES: &[usize] = &[0usize, 19usize, 213usize, 2usize, 112usize, 9usize, 16usize, 175usize, 151usize, 41usize, 130usize, 131usize, 129usize];
const FN_525_CALLEES: &[usize] = &[0usize, 23usize, 213usize, 19usize, 143usize, 10usize, 41usize];
const FN_526_GLOBALS: &[usize] = &[302usize, 294usize, 329usize];
const FN_526_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 213usize, 24usize, 122usize, 41usize];
const FN_527_CALLEES: &[usize] = &[0usize, 25usize, 213usize, 3usize, 19usize, 194usize, 165usize, 164usize, 2usize, 151usize, 2usize, 22usize, 41usize];
const FN_528_CALLEES: &[usize] = &[0usize, 11usize];
const FN_529_CALLEES: &[usize] = &[0usize, 6usize, 213usize, 2usize, 19usize, 112usize, 2usize, 26usize, 2usize, 7usize, 7usize, 41usize];
const FN_530_GLOBALS: &[usize] = &[59usize];
const FN_530_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 213usize, 112usize, 3usize, 130usize, 3usize, 6usize, 2usize, 7usize, 41usize, 26usize, 2usize, 7usize];
const FN_531_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 26usize, 213usize, 8usize, 7usize, 41usize, 6usize, 2usize];
const FN_532_CALLEES: &[usize] = &[0usize, 3usize, 19usize, 213usize, 142usize, 41usize, 26usize, 7usize];
const FN_533_GLOBALS: &[usize] = &[59usize];
const FN_533_CALLEES: &[usize] = &[0usize, 2usize, 3usize, 19usize, 26usize, 213usize, 8usize, 7usize, 41usize, 112usize, 4usize, 27usize, 28usize, 130usize, 2usize];
const FN_534_CALLEES: &[usize] = &[0usize, 18usize];
const FN_535_CALLEES: &[usize] = &[0usize, 13usize, 19usize, 213usize, 112usize, 2usize, 3usize, 215usize];
const FN_536_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 213usize, 18usize, 111usize, 13usize, 3usize, 215usize];
const FN_537_CALLEES: &[usize] = &[0usize, 213usize, 3usize, 19usize, 112usize, 2usize, 2usize, 115usize, 41usize];
const FN_538_CALLEES: &[usize] = &[0usize, 43usize, 213usize, 3usize, 19usize, 53usize, 115usize, 4usize, 7usize, 41usize, 2usize, 13usize, 30usize, 3usize, 2usize, 215usize];
const FN_539_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 19usize, 213usize, 112usize, 26usize, 3usize, 2usize, 215usize, 2usize, 126usize, 41usize];
const FN_540_CALLEES: &[usize] = &[0usize, 19usize];
const FN_541_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 19usize, 213usize, 112usize, 9usize, 32usize, 3usize, 215usize, 129usize, 41usize];
const FN_542_CALLEES: &[usize] = &[0usize, 2usize, 13usize, 19usize, 213usize, 2usize, 6usize, 125usize, 3usize, 3usize, 215usize, 129usize, 41usize];
const FN_543_GLOBALS: &[usize] = &[1074usize];
const FN_543_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 213usize, 2usize, 34usize, 130usize, 6usize, 0usize, 33usize, 3usize, 0usize, 7usize, 41usize];
const FN_544_GLOBALS: &[usize] = &[277usize];
const FN_544_CALLEES: &[usize] = &[0usize, 19usize, 213usize, 2usize, 6usize, 13usize, 3usize, 125usize, 3usize, 215usize, 2usize, 29usize, 0usize, 41usize, 33usize, 42usize, 53usize, 130usize, 120usize];
const FN_545_CALLEES: &[usize] = &[0usize, 2usize, 3usize, 19usize, 213usize, 6usize, 0usize, 7usize, 41usize, 2usize];
const FN_546_CALLEES: &[usize] = &[0usize, 6usize, 213usize, 19usize, 2usize, 2usize, 11usize, 7usize, 41usize];
const FN_547_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 213usize, 2usize, 13usize, 42usize, 35usize, 3usize, 215usize, 4usize, 7usize, 41usize];
const FN_548_CALLEES: &[usize] = &[0usize, 19usize, 213usize, 2usize, 6usize, 2usize, 7usize, 12usize, 41usize];
const FN_549_CALLEES: &[usize] = &[0usize, 6usize, 213usize, 19usize, 2usize, 12usize, 7usize, 41usize];
const FN_550_CALLEES: &[usize] = &[0usize, 2usize, 19usize, 213usize, 2usize, 13usize, 42usize, 36usize, 37usize, 3usize, 215usize, 5usize, 7usize, 41usize];
const FN_551_CALLEES: &[usize] = &[0usize, 19usize, 213usize, 112usize, 2usize, 5usize, 6usize, 7usize, 8usize, 1usize, 4usize, 129usize, 175usize, 41usize, 29usize];
const FN_552_CALLEES: &[usize] = &[0usize, 195usize, 144usize, 13usize, 213usize, 19usize, 4usize, 132usize, 3usize, 175usize, 112usize, 43usize, 7usize, 31usize, 12usize, 215usize, 1usize];
const FN_553_CALLEES: &[usize] = &[0usize, 189usize, 213usize, 196usize];
const FN_554_CALLEES: &[usize] = &[0usize, 190usize, 213usize, 196usize];
const FN_555_CALLEES: &[usize] = &[0usize, 213usize];
const FN_556_CALLEES: &[usize] = &[0usize, 213usize, 0usize, 111usize];
const FN_557_GLOBALS: &[usize] = &[45usize, 266usize];
const FN_557_CALLEES: &[usize] = &[0usize, 20usize, 5usize, 213usize, 59usize];
const FN_558_GLOBALS: &[usize] = &[343usize, 346usize, 345usize];
const FN_558_CALLEES: &[usize] = &[0usize, 28usize, 213usize, 59usize, 132usize, 13usize, 22usize, 199usize, 20usize, 3usize, 147usize, 13usize, 130usize, 215usize, 129usize, 175usize, 0usize];
const FN_559_GLOBALS: &[usize] = &[226usize, 79usize, 225usize, 1074usize];
const FN_559_CALLEES: &[usize] = &[0usize, 59usize, 213usize, 25usize, 199usize, 28usize, 23usize, 5usize, 20usize, 13usize, 130usize, 129usize, 0usize, 13usize, 147usize];
const FN_560_GLOBALS: &[usize] = &[79usize, 228usize, 1074usize];
const FN_560_CALLEES: &[usize] = &[0usize, 5usize, 130usize, 213usize, 20usize, 59usize, 28usize, 199usize, 23usize, 129usize, 13usize, 129usize, 0usize];
const FN_561_GLOBALS: &[usize] = &[239usize, 59usize, 238usize];
const FN_561_CALLEES: &[usize] = &[0usize, 24usize, 213usize, 199usize, 13usize, 22usize, 20usize, 59usize, 3usize, 13usize, 130usize, 130usize, 215usize, 129usize, 0usize];
const FN_562_GLOBALS: &[usize] = &[277usize, 1074usize, 241usize, 225usize, 226usize, 230usize, 1075usize, 240usize];
const FN_562_CALLEES: &[usize] = &[0usize, 13usize, 130usize, 22usize, 3usize, 213usize, 199usize, 20usize, 59usize, 5usize, 13usize, 150usize, 215usize, 0usize, 129usize];
const FN_563_GLOBALS: &[usize] = &[59usize, 272usize, 1074usize];
const FN_563_CALLEES: &[usize] = &[0usize, 28usize, 213usize, 23usize, 199usize, 13usize, 149usize, 130usize, 147usize, 13usize, 129usize, 0usize];
const FN_564_GLOBALS: &[usize] = &[363usize, 255usize, 256usize, 254usize];
const FN_564_CALLEES: &[usize] = &[0usize, 24usize, 213usize, 199usize, 130usize, 175usize, 13usize, 5usize, 20usize, 59usize, 23usize, 15usize, 13usize, 129usize, 3usize, 215usize, 0usize];
const FN_565_GLOBALS: &[usize] = &[79usize, 280usize];
const FN_565_CALLEES: &[usize] = &[0usize, 23usize, 213usize, 199usize, 5usize, 20usize, 59usize, 28usize, 13usize, 175usize, 13usize, 130usize, 129usize, 0usize];
const FN_566_GLOBALS: &[usize] = &[1075usize, 280usize, 79usize, 279usize, 278usize];
const FN_566_CALLEES: &[usize] = &[0usize, 213usize, 13usize, 13usize, 130usize, 5usize, 20usize, 59usize, 11usize, 150usize, 3usize, 199usize, 215usize, 129usize, 0usize];
const FN_567_GLOBALS: &[usize] = &[254usize, 319usize, 59usize, 320usize, 260usize, 369usize, 79usize, 261usize, 364usize, 262usize, 263usize, 264usize, 366usize, 365usize, 321usize, 322usize, 278usize, 281usize, 1075usize];
const FN_567_CALLEES: &[usize] = &[0usize, 59usize, 16usize, 213usize, 13usize, 23usize, 199usize, 15usize, 130usize, 129usize, 0usize, 24usize, 5usize, 175usize, 20usize, 28usize, 131usize, 12usize, 150usize, 148usize];
const FN_568_GLOBALS: &[usize] = &[97usize, 98usize, 1073usize, 24usize, 598usize, 33usize, 34usize, 343usize, 602usize, 49usize, 50usize, 198usize, 883usize, 265usize, 366usize, 345usize, 347usize, 608usize, 344usize, 229usize, 79usize, 59usize, 225usize, 226usize, 228usize, 238usize, 240usize];
const FN_568_CALLEES: &[usize] = &[0usize, 5usize, 213usize, 199usize, 20usize, 59usize, 130usize, 0usize, 26usize, 53usize, 38usize, 23usize, 175usize, 9usize, 28usize, 129usize, 24usize, 129usize, 2usize, 13usize, 14usize, 10usize, 0usize];
const FN_569_GLOBALS: &[usize] = &[270usize, 1073usize, 1075usize, 271usize, 1074usize, 272usize, 273usize, 274usize, 275usize, 79usize, 277usize];
const FN_569_CALLEES: &[usize] = &[0usize, 59usize, 130usize, 213usize, 13usize, 150usize, 129usize, 0usize, 15usize, 5usize, 20usize, 175usize, 1usize];
const FN_570_GLOBALS: &[usize] = &[302usize, 323usize, 334usize, 335usize, 364usize, 365usize, 1074usize, 332usize, 1075usize, 317usize, 318usize, 59usize];
const FN_570_CALLEES: &[usize] = &[0usize, 86usize, 213usize, 13usize, 53usize, 130usize, 175usize, 134usize, 0usize, 87usize, 129usize, 16usize, 59usize, 28usize, 199usize, 150usize, 133usize, 26usize, 0usize];
const FN_571_GLOBALS: &[usize] = &[97usize, 98usize];
const FN_571_CALLEES: &[usize] = &[0usize, 5usize, 20usize, 59usize, 213usize, 130usize];
const FN_572_GLOBALS: &[usize] = &[39usize, 40usize, 42usize, 43usize, 45usize, 266usize, 49usize, 56usize, 33usize, 50usize, 57usize, 34usize];
const FN_572_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 5usize];
const FN_573_GLOBALS: &[usize] = &[252usize, 253usize];
const FN_573_CALLEES: &[usize] = &[0usize, 44usize, 213usize, 25usize, 23usize, 13usize, 5usize, 20usize, 59usize, 28usize, 3usize, 215usize];
const FN_574_CALLEES: &[usize] = &[0usize, 44usize, 213usize, 25usize, 28usize, 23usize];
const FN_575_CALLEES: &[usize] = &[0usize, 44usize, 213usize, 25usize, 28usize, 23usize];
const FN_576_GLOBALS: &[usize] = &[230usize, 231usize, 251usize, 250usize];
const FN_576_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 46usize, 3usize, 45usize, 47usize, 10usize, 215usize, 213usize];
const FN_577_GLOBALS: &[usize] = &[79usize, 224usize, 1074usize];
const FN_577_CALLEES: &[usize] = &[0usize, 23usize, 213usize, 199usize, 5usize, 20usize, 59usize, 130usize, 129usize, 0usize];
const FN_578_GLOBALS: &[usize] = &[223usize, 224usize, 222usize, 1074usize];
const FN_578_CALLEES: &[usize] = &[0usize, 29usize, 213usize, 199usize, 13usize, 22usize, 3usize, 20usize, 59usize, 39usize, 130usize, 215usize, 129usize, 0usize];
const FN_579_GLOBALS: &[usize] = &[236usize, 79usize, 276usize, 237usize, 235usize, 1074usize];
const FN_579_CALLEES: &[usize] = &[0usize, 13usize, 5usize, 213usize, 199usize, 20usize, 59usize, 13usize, 3usize, 130usize, 215usize, 129usize, 0usize];
const FN_580_GLOBALS: &[usize] = &[233usize, 1074usize, 234usize, 235usize];
const FN_580_CALLEES: &[usize] = &[0usize, 5usize, 20usize, 59usize, 213usize, 130usize, 0usize, 13usize, 199usize, 17usize, 3usize, 215usize, 129usize];
const FN_581_GLOBALS: &[usize] = &[232usize, 231usize, 230usize, 1074usize];
const FN_581_CALLEES: &[usize] = &[0usize, 44usize, 213usize, 199usize, 25usize, 28usize, 23usize, 13usize, 5usize, 20usize, 59usize, 13usize, 130usize, 129usize, 3usize, 18usize, 13usize, 215usize, 0usize];
const FN_582_GLOBALS: &[usize] = &[252usize, 253usize, 251usize, 1074usize];
const FN_582_CALLEES: &[usize] = &[0usize, 44usize, 213usize, 199usize, 25usize, 23usize, 13usize, 22usize, 3usize, 20usize, 59usize, 28usize, 130usize, 129usize, 215usize, 0usize];
const FN_583_GLOBALS: &[usize] = &[258usize, 259usize, 79usize, 257usize, 1074usize];
const FN_583_CALLEES: &[usize] = &[0usize, 44usize, 213usize, 199usize, 25usize, 23usize, 13usize, 22usize, 3usize, 20usize, 59usize, 5usize, 130usize, 28usize, 129usize, 215usize, 0usize];
const FN_584_GLOBALS: &[usize] = &[250usize, 1074usize];
const FN_584_CALLEES: &[usize] = &[0usize, 44usize, 213usize, 199usize, 25usize, 28usize, 23usize, 130usize, 129usize, 0usize];
const FN_585_GLOBALS: &[usize] = &[1074usize, 227usize, 226usize];
const FN_585_CALLEES: &[usize] = &[0usize, 25usize, 213usize, 199usize, 28usize, 23usize, 130usize, 13usize, 147usize, 59usize, 129usize, 13usize, 0usize];
const FN_586_GLOBALS: &[usize] = &[230usize, 251usize, 257usize, 250usize, 226usize, 227usize];
const FN_586_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 41usize, 42usize, 43usize, 44usize, 8usize, 213usize, 199usize];
const FN_587_GLOBALS: &[usize] = &[248usize, 79usize, 221usize, 222usize, 249usize];
const FN_587_CALLEES: &[usize] = &[0usize, 146usize, 20usize, 59usize, 213usize, 0usize, 111usize, 13usize, 130usize, 3usize, 22usize, 29usize, 175usize, 40usize, 48usize, 45usize, 215usize, 129usize];
const FN_588_CALLEES: &[usize] = &[0usize, 189usize];
const FN_589_CALLEES: &[usize] = &[0usize, 190usize];
const FN_590_CALLEES: &[usize] = &[0usize, 197usize];
const FN_591_CALLEES: &[usize] = &[0usize, 198usize];
const FN_592_CALLEES: &[usize] = &[0usize, 200usize];
const FN_593_CALLEES: &[usize] = &[0usize, 197usize, 213usize, 200usize];
const FN_594_CALLEES: &[usize] = &[0usize, 198usize, 213usize, 200usize];
const FN_595_CALLEES: &[usize] = &[0usize, 112usize, 189usize, 213usize, 0usize, 111usize];
const FN_596_CALLEES: &[usize] = &[0usize, 112usize, 197usize, 213usize, 0usize, 111usize];
const FN_597_CALLEES: &[usize] = &[0usize, 112usize, 206usize, 213usize, 0usize, 111usize];
const FN_598_CALLEES: &[usize] = &[0usize, 206usize, 213usize, 163usize];
const FN_599_CALLEES: &[usize] = &[0usize, 112usize, 211usize, 111usize, 213usize];
const FN_600_CALLEES: &[usize] = &[213usize];
const FN_622_CALLEES: &[usize] = &[213usize];
const FN_623_CALLEES: &[usize] = &[213usize];
const FN_626_CALLEES: &[usize] = &[213usize];
const FN_629_CALLEES: &[usize] = &[159usize];
const FN_631_CALLEES: &[usize] = &[213usize];
const FN_634_CALLEES: &[usize] = &[213usize];
const FN_643_CALLEES: &[usize] = &[213usize];
const FN_644_CALLEES: &[usize] = &[213usize];
const FN_647_CALLEES: &[usize] = &[213usize];
const FN_649_CALLEES: &[usize] = &[213usize];
const FN_650_CALLEES: &[usize] = &[213usize];
const FN_652_CALLEES: &[usize] = &[213usize];
const FN_653_CALLEES: &[usize] = &[213usize];
const FN_654_CALLEES: &[usize] = &[173usize];
const FN_656_CALLEES: &[usize] = &[172usize];
const FN_657_CALLEES: &[usize] = &[213usize];
const FN_659_CALLEES: &[usize] = &[213usize];
const FN_662_CALLEES: &[usize] = &[0usize, 213usize, 212usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_9bb85fe19b2e, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_9bb85fe19b2e_step), globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_953392e5efbd, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_953392e5efbd_step), globals: &[], callees: FN_487_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_f6d97a469879, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_f6d97a469879_step), globals: FN_340_GLOBALS, callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_5c3b6cddf0b5, step: Some(ctb_wasm_sub_85900_15192_2::ChunkFns::f_5c3b6cddf0b5_step), globals: &[], callees: FN_476_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_ea7e14734ac0, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_ea7e14734ac0_step), globals: &[], callees: FN_484_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_f9feeae08517, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_c2fbb5790693, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_c2fbb5790693_step), globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_b6443e681f35, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_b6443e681f35_step), globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_3a5ab98f3b97, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_3a5ab98f3b97_step), globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_70ab48a8fb27, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_70ab48a8fb27_step), globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_70ab48a8fb27, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_70ab48a8fb27_step), globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_3a2e292cd9b5, step: None, globals: &[], callees: FN_496_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_85eae97d8848, step: None, globals: &[], callees: FN_555_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e1c98390d4f0, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_464e9db3f739, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_36555156dc97, step: Some(ctb_wasm_sub_85900_15192::ChunkFns::f_36555156dc97_step), globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_a8be32ab33e5, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_7a8ae6a1bd7e, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_7a8ae6a1bd7e_step), globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_5f2450c25288, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_5f2450c25288_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_ed5342f27f97, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_4e87848374c2, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_4e87848374c2_step), globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_75b2cd0a420d, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_75b2cd0a420d_step), globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_081aa52a001a, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_081aa52a001a_step), globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_5f2450c25288, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_5f2450c25288_step), globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_cdb2d2b57be4, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_cdb2d2b57be4_step), globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_e8889ecfacd9, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_e8889ecfacd9_step), globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_d17a5ad901a8, step: None, globals: &[], callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_499a8fb80952, step: None, globals: &[], callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_f0481959ff7f, step: None, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_0b6dd89fabd8, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_0b6dd89fabd8_step), globals: FN_393_GLOBALS, callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_f44254893aa1, step: Some(ctb_wasm_sub_85900_15192_2::ChunkFns::f_f44254893aa1_step), globals: &[], callees: FN_474_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_68015061f563, step: Some(ctb_wasm_sub_85900_15192_2::ChunkFns::f_68015061f563_step), globals: &[], callees: FN_475_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_3::ChunkFns::f_a0163ee3cce1, step: None, globals: &[], callees: FN_478_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_3::ChunkFns::f_c88c14fe2e73, step: Some(ctb_wasm_sub_85900_15192_3::ChunkFns::f_c88c14fe2e73_step), globals: &[], callees: FN_479_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_6c3081352a61, step: None, globals: &[], callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_cc074d520fdc, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_cc074d520fdc_step), globals: &[], callees: FN_498_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_6e87c76061d4, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_6e87c76061d4_step), globals: FN_567_GLOBALS, callees: FN_567_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_60fd821c581b, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_395d1b02c6b4, step: Some(ctb_wasm_sub_85900_15192::ChunkFns::f_395d1b02c6b4_step), globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_f405c62b31e0, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_f405c62b31e0_step), globals: FN_559_GLOBALS, callees: FN_559_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_758c7770ca66, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_758c7770ca66_step), globals: &[], callees: FN_451_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_8e04d3a78696, step: None, globals: &[], callees: FN_452_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_09530153916d, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_09530153916d_step), globals: &[], callees: FN_455_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_39fe7ed02948, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_39fe7ed02948_step), globals: &[], callees: FN_457_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_fe70444cae0e, step: Some(ctb_wasm_sub_85900_15192_2::ChunkFns::f_fe70444cae0e_step), globals: &[], callees: FN_463_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_cb23859a281b, step: Some(ctb_wasm_sub_85900_15192_2::ChunkFns::f_cb23859a281b_step), globals: &[], callees: FN_466_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_a32ca37536b7, step: None, globals: &[], callees: FN_471_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_b04c01770424, step: None, globals: &[], callees: FN_472_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_1bab1d5ed4b1, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_1bab1d5ed4b1_step), globals: FN_585_GLOBALS, callees: FN_585_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_55b127dc739b, step: None, globals: &[], callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_b538302d611a, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_be03d5a705ec, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_172ab1219de3, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_172ab1219de3_step), globals: &[], callees: FN_456_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_c48e14c326a9, step: None, globals: &[], callees: FN_459_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_26be619dc04a, step: None, globals: &[], callees: FN_460_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_7ae619cde2d3, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_7ae619cde2d3_step), globals: &[], callees: FN_461_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_ee3195937195, step: None, globals: &[], callees: FN_462_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_cff4f1366610, step: Some(ctb_wasm_sub_85900_15192_2::ChunkFns::f_cff4f1366610_step), globals: &[], callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_38bd094053a4, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_38bd094053a4_step), globals: &[], callees: FN_482_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_50976d94c05d, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_50976d94c05d_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8f6b9d358214, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_6bee46ec6726, step: None, globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_ae224ab67846, step: None, globals: FN_225_GLOBALS, callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_51629528a192, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_61824fd8c1fa, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_c7b659301ae8, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_79d3ed10ab83, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_8803b200a06f, step: Some(ctb_wasm_sub_85900_15192::ChunkFns::f_8803b200a06f_step), globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_4295ccdf0e1e, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_4295ccdf0e1e_step), globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_6fda83f63c08, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_235c06ff4344, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_4b0d12a5fa26, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_4b0d12a5fa26_step), globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_890072997712, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_890072997712_step), globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_a345c992062c, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_a345c992062c_step), globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_1caee34e48e6, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_1caee34e48e6_step), globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_6fda83f63c08, step: None, globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_1caee34e48e6, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_1caee34e48e6_step), globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_ee91b0efed38, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_ee91b0efed38_step), globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_9c52a0138a5e, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_9c52a0138a5e_step), globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_399163f47a1f, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_399163f47a1f_step), globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_b4c888b901fe, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_5de77c0d9cb5, step: None, globals: &[], callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_8fa03e1dd933, step: None, globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_9e90b2736245, step: None, globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_57f6b830dfc3, step: None, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_83f63bae94ba, step: None, globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_180cb8be3007, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_180cb8be3007_step), globals: FN_392_GLOBALS, callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_4523214ae6ba, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_4523214ae6ba_step), globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_73480c658358, step: None, globals: &[], callees: FN_470_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_9ed26b815913, step: Some(ctb_wasm_sub_85900_15192_2::ChunkFns::f_9ed26b815913_step), globals: &[], callees: FN_473_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_3::ChunkFns::f_753d12e1f0a9, step: None, globals: &[], callees: FN_477_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_3::ChunkFns::f_ac9066302f2a, step: Some(ctb_wasm_sub_85900_15192_3::ChunkFns::f_ac9066302f2a_step), globals: &[], callees: FN_481_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_4af9588fdd3a, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_4af9588fdd3a_step), globals: &[], callees: FN_483_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_eac5b39a1c36, step: None, globals: &[], callees: FN_486_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_001a0503ab97, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_001a0503ab97_step), globals: &[], callees: FN_495_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_f0c9b60aa00a, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_f0c9b60aa00a_step), globals: &[], callees: FN_502_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_629_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_650_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_654_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_656_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_659_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_626_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_634_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_644_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_647_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_652_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_fc24d75a818e, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_fc24d75a818e_step), globals: FN_504_GLOBALS, callees: FN_504_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_188c4fd4a8a5, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_188c4fd4a8a5_step), globals: &[], callees: FN_545_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_7813e4167c56, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_7813e4167c56_step), globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_e64c12158d47, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_7c102980ce0c, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_7c102980ce0c_step), globals: FN_517_GLOBALS, callees: FN_517_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_d4026cda1470, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_d4026cda1470_step), globals: &[], callees: FN_529_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_3b09c21b1a8a, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_3b09c21b1a8a_step), globals: FN_530_GLOBALS, callees: FN_530_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_cbfc47807c8e, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_cbfc47807c8e_step), globals: FN_543_GLOBALS, callees: FN_543_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_12ca234374fc, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_12ca234374fc_step), globals: FN_544_GLOBALS, callees: FN_544_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_65aa5da0f5aa, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_65aa5da0f5aa_step), globals: &[], callees: FN_547_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_f4b3862b9c7d, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_f4b3862b9c7d_step), globals: &[], callees: FN_550_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_448ba16afdcb, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_448ba16afdcb_step), globals: FN_558_GLOBALS, callees: FN_558_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_d5478ad568c6, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_d5478ad568c6_step), globals: FN_562_GLOBALS, callees: FN_562_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_5dce9d2a6e30, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_5dce9d2a6e30_step), globals: FN_565_GLOBALS, callees: FN_565_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_280a7b33a30c, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_280a7b33a30c_step), globals: FN_566_GLOBALS, callees: FN_566_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_cb7ff2b1e815, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_cb7ff2b1e815_step), globals: FN_568_GLOBALS, callees: FN_568_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_6a48b9b5c77b, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_edcc20848c7f, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_edcc20848c7f_step), globals: &[], callees: FN_507_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_122a8c02dbdf, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_122a8c02dbdf_step), globals: &[], callees: FN_508_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_2b42295b182b, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_2b42295b182b_step), globals: &[], callees: FN_510_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_2e95a7ec904a, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_2e95a7ec904a_step), globals: &[], callees: FN_511_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_63f291e50591, step: None, globals: FN_518_GLOBALS, callees: FN_518_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_9fa84a78c802, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_9fa84a78c802_step), globals: FN_519_GLOBALS, callees: FN_519_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_45264712a88f, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_45264712a88f_step), globals: &[], callees: FN_520_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_c362d4354050, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_c362d4354050_step), globals: FN_521_GLOBALS, callees: FN_521_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_ab5dc81b3571, step: None, globals: &[], callees: FN_523_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_beb3b915d4be, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_beb3b915d4be_step), globals: FN_524_GLOBALS, callees: FN_524_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_07f4b8bb9e19, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_07f4b8bb9e19_step), globals: &[], callees: FN_527_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_c7ab6412a9d1, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_c7ab6412a9d1_step), globals: &[], callees: FN_551_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_e4ccdbe2b632, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_e4ccdbe2b632_step), globals: FN_560_GLOBALS, callees: FN_560_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_0a5c53b871d8, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_0a5c53b871d8_step), globals: FN_561_GLOBALS, callees: FN_561_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_9061ad136048, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_9061ad136048_step), globals: FN_563_GLOBALS, callees: FN_563_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_5dc88661dc03, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_5dc88661dc03_step), globals: FN_564_GLOBALS, callees: FN_564_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_4f59e7a403e5, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_4f59e7a403e5_step), globals: FN_579_GLOBALS, callees: FN_579_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_9615fc5e2d0e, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_9615fc5e2d0e_step), globals: FN_580_GLOBALS, callees: FN_580_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_cbafb532cca0, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_cbafb532cca0_step), globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_bfe9ea7e1d30, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_bfe9ea7e1d30_step), globals: FN_569_GLOBALS, callees: FN_569_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_933676cd529b, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_933676cd529b_step), globals: FN_570_GLOBALS, callees: FN_570_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_97281414a069, step: Some(ctb_wasm_sub_85900_15192::ChunkFns::f_97281414a069_step), globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_e712c172805a, step: None, globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_fc02119ab7b2, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_eb6f6f5f5c22, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_eb6f6f5f5c22_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_fc54ae34789e, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_fc54ae34789e_step), globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_f6da0ad679d8, step: None, globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_420b20a79d0d, step: None, globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_7e2f985ebc74, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_9075df4a69e5, step: None, globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_2b28729f550a, step: None, globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_b91fef8599fd, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_8a396eac8c5e, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_fc02119ab7b2, step: None, globals: &[], callees: FN_500_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_228a1eae37e5, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_228a1eae37e5_step), globals: &[], callees: FN_503_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_80393d9065a8, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_80393d9065a8_step), globals: &[], callees: FN_506_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_719c65d7cddc, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_719c65d7cddc_step), globals: &[], callees: FN_509_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_67d01f221981, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_67d01f221981_step), globals: &[], callees: FN_512_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_b72bc73f6379, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_b72bc73f6379_step), globals: FN_513_GLOBALS, callees: FN_513_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_97c54496e7bd, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_97c54496e7bd_step), globals: &[], callees: FN_514_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_d48c1a7e9e76, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_d48c1a7e9e76_step), globals: FN_515_GLOBALS, callees: FN_515_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_13248c0d9b39, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_13248c0d9b39_step), globals: &[], callees: FN_516_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_590566a7b05b, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_590566a7b05b_step), globals: FN_522_GLOBALS, callees: FN_522_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_65cfbb5d8644, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_65cfbb5d8644_step), globals: &[], callees: FN_525_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_021900e5fbe0, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_021900e5fbe0_step), globals: FN_526_GLOBALS, callees: FN_526_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_4cca385ceeb6, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_4cca385ceeb6_step), globals: &[], callees: FN_528_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_3258ae9b8831, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_3258ae9b8831_step), globals: &[], callees: FN_531_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_28b15533ce33, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_28b15533ce33_step), globals: &[], callees: FN_532_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_50d32aa6b8a6, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_50d32aa6b8a6_step), globals: FN_533_GLOBALS, callees: FN_533_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_c7c0dc65ed5c, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_c7c0dc65ed5c_step), globals: &[], callees: FN_537_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_2a772fe8762b, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_2a772fe8762b_step), globals: &[], callees: FN_538_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_427c74cb6d2d, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_427c74cb6d2d_step), globals: &[], callees: FN_539_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_306903799b5e, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_306903799b5e_step), globals: &[], callees: FN_541_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_a88efacf98ae, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_a88efacf98ae_step), globals: &[], callees: FN_542_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_aed6b813b954, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_aed6b813b954_step), globals: &[], callees: FN_546_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_54a9bd319ca0, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_54a9bd319ca0_step), globals: &[], callees: FN_548_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_22002f3117c6, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_22002f3117c6_step), globals: &[], callees: FN_549_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_8c789c56c939, step: None, globals: FN_557_GLOBALS, callees: FN_557_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_48e08ff36d7f, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_48e08ff36d7f_step), globals: FN_577_GLOBALS, callees: FN_577_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_9bf9c0d2000f, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_9bf9c0d2000f_step), globals: FN_578_GLOBALS, callees: FN_578_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_e4fa1f9d9c7b, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_e4fa1f9d9c7b_step), globals: FN_581_GLOBALS, callees: FN_581_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_9aca1ad3d626, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_9aca1ad3d626_step), globals: FN_582_GLOBALS, callees: FN_582_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_aba97f8548ff, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_aba97f8548ff_step), globals: FN_583_GLOBALS, callees: FN_583_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_5cf85e9c77f3, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_5cf85e9c77f3_step), globals: FN_584_GLOBALS, callees: FN_584_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_5f62dba4608c, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_5f62dba4608c_step), globals: FN_586_GLOBALS, callees: FN_586_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_00d25e39b88f, step: None, globals: FN_450_GLOBALS, callees: FN_450_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_a7d19e3810df, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_622_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_649_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_653_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_199_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_fd9e0409c980, step: None, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_6362e11bfafa, step: None, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4ef3e3b8ebd8, step: None, globals: FN_195_GLOBALS, callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_fa43c9438152, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e7e883fa05d8, step: None, globals: FN_198_GLOBALS, callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_4479fda59898, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_43e2d0fd8207, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_d73d08528f80, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_950a896465ed, step: Some(ctb_wasm_sub_85900_15192::ChunkFns::f_950a896465ed_step), globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_6ea1d521313b, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_f3462dc318c7, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_555fbccf4558, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_bc0c61e8454b, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_5f7c9f8b53b3, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_5f7c9f8b53b3_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_1123e4c932f5, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_6cf50bee5c3b, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_15a406090aba, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_c418faf069a5, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_e56fd70c2868, step: None, globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_5365f4d5346f, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_5365f4d5346f_step), globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_f528eda0a14b, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_f528eda0a14b_step), globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_bce2402defd8, step: None, globals: FN_375_GLOBALS, callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_367276054583, step: None, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_bbc06afbc23b, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_bbc06afbc23b_step), globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_1890f883b186, step: None, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_c211b986ef37, step: None, globals: FN_398_GLOBALS, callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2e5391ad1289, step: None, globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_f45c77f4909a, step: None, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_2a2b0cd219a0, step: None, globals: FN_449_GLOBALS, callees: FN_449_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_1e6b3f0992ae, step: None, globals: &[], callees: FN_453_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_65efbe0fe638, step: None, globals: &[], callees: FN_454_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_0bbb5bc4e3bf, step: None, globals: &[], callees: FN_458_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_9ce8063c26ad, step: None, globals: &[], callees: FN_465_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_02971094ae23, step: Some(ctb_wasm_sub_85900_15192_2::ChunkFns::f_02971094ae23_step), globals: &[], callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_edab2134cc60, step: Some(ctb_wasm_sub_85900_15192_2::ChunkFns::f_edab2134cc60_step), globals: &[], callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_2::ChunkFns::f_7a609946436f, step: Some(ctb_wasm_sub_85900_15192_2::ChunkFns::f_7a609946436f_step), globals: &[], callees: FN_469_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_d3d738340f30, step: None, globals: &[], callees: FN_499_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_dcfd2a40fa54, step: None, globals: &[], callees: FN_534_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_9c206dea8961, step: None, globals: &[], callees: FN_536_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_1c1d8478998f, step: None, globals: FN_571_GLOBALS, callees: FN_571_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_7a4ee9c89821, step: None, globals: FN_573_GLOBALS, callees: FN_573_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_0aa562a189d2, step: None, globals: &[], callees: FN_574_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_f228d1338aee, step: None, globals: &[], callees: FN_575_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_632372a3e702, step: None, globals: FN_576_GLOBALS, callees: FN_576_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_631_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_05a0c0f4986b, step: None, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_d6fae3244a69, step: None, globals: &[], callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_4aa404e6da28, step: None, globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_05ce95c92431, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_76f6bb8a5df7, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4b27aea61af1, step: None, globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_161afcad7379, step: None, globals: &[], callees: FN_501_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_e24e63a1634e, step: None, globals: &[], callees: FN_505_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_1ce524fa72e5, step: None, globals: &[], callees: FN_540_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_cf19a25e4ce5, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_cf19a25e4ce5_step), globals: FN_572_GLOBALS, callees: FN_572_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4e7126919961, step: None, globals: FN_171_GLOBALS, callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_3fb01d50efd9, step: None, globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d245ab493741, step: None, globals: FN_184_GLOBALS, callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0163ed8896fd, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_eeae4baea0c1, step: None, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_02c14a525d55, step: None, globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_2346723b447d, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_30baa171d09b, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_57f81e354adb, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_c1d1e315a1d9, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2e175cfd2438, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_ff8cce07e6e3, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_92defd2c8a24, step: None, globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_154c5e10a739, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_e6d8d94a7406, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_d0d0a3affa11, step: None, globals: FN_229_GLOBALS, callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8d79e79bd052, step: None, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_1f624c7e2031, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_6475fa024a46, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_f3544881abf0, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_2e39402a01a4, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_f4d47059d8ab, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_dae1d7c8a98e, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_a24efd4792dd, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_cc421c9cee0c, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_d12958e34a15, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_10258bfb0eb6, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_404631945691, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_cc421c9cee0c, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_84e49d90ab8a, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_a98d4bd02594, step: Some(ctb_wasm_sub_85900_15192::ChunkFns::f_a98d4bd02594_step), globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_21b3de77f6ad, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_49a06c691098, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_970fda481949, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_72749ec2617c, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_18e9d741497c, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_be40ce453e2b, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_07272d64a3c1, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_07272d64a3c1_step), globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_e5ab7cb55d21, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_46e4710ed2a3, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_46e4710ed2a3_step), globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_f90c02f88fbc, step: Some(ctb_wasm_sub_85900_15192_1::ChunkFns::f_f90c02f88fbc_step), globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_9a34f3b9e524, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_20bd3db791c8, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_b28602849d81, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_963d0710ce49, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_db1bf61fd0cc, step: None, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_cfb4156c8813, step: None, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_10bbcb84e634, step: None, globals: FN_387_GLOBALS, callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_864dbdf1b4c3, step: None, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_dc183624a08a, step: None, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_692480e1189a, step: None, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_76bb826fb9d7, step: None, globals: &[], callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_69a1a349c95f, step: None, globals: &[], callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_1::ChunkFns::f_291b98f55667, step: None, globals: &[], callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_68399f191b75, step: None, globals: FN_408_GLOBALS, callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_39a5a4c96503_step), globals: FN_417_GLOBALS, callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_418_GLOBALS, callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_c5cf3b94cb66, step: None, globals: &[], callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_e5b26d426dbc, step: None, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_0896555f96e7, step: None, globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d48593e491cb, step: None, globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d48593e491cb, step: None, globals: FN_425_GLOBALS, callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_955d96cdd7c8, step: None, globals: FN_430_GLOBALS, callees: FN_430_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_98d4f7574afc, step: None, globals: FN_431_GLOBALS, callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_e229e76db7ae, step: None, globals: FN_432_GLOBALS, callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db_step), globals: FN_434_GLOBALS, callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ec47cfe5c291, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_ec47cfe5c291_step), globals: FN_436_GLOBALS, callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d1715351e030, step: None, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_35e5a0863ba9, step: None, globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_0b4bb018ead0, step: None, globals: FN_441_GLOBALS, callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db_step), globals: FN_442_GLOBALS, callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_be1ad7e373d1, step: None, globals: FN_443_GLOBALS, callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_5366ab87db95, step: None, globals: FN_445_GLOBALS, callees: FN_445_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_51fd3caf619d, step: None, globals: FN_446_GLOBALS, callees: FN_446_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_b082e27d0deb, step: None, globals: FN_447_GLOBALS, callees: FN_447_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_d281692b140c, step: None, globals: FN_448_GLOBALS, callees: FN_448_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_3::ChunkFns::f_1a06ac67d7f9, step: Some(ctb_wasm_sub_85900_15192_3::ChunkFns::f_1a06ac67d7f9_step), globals: &[], callees: FN_480_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_4150f418d139, step: None, globals: &[], callees: FN_488_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_fc2ade333ebf, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_fc2ade333ebf_step), globals: &[], callees: FN_489_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_490_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_a22abfd36507, step: None, globals: FN_492_GLOBALS, callees: FN_492_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_4e65b5352d91, step: None, globals: FN_493_GLOBALS, callees: FN_493_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_a7caa037b710, step: None, globals: FN_494_GLOBALS, callees: FN_494_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_cd5eff19aa87, step: Some(ctb_wasm_sub_85900_15192_4::ChunkFns::f_cd5eff19aa87_step), globals: FN_497_GLOBALS, callees: FN_497_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_673ed8b1c607, step: None, globals: &[], callees: FN_535_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_70bc08c2fd7f, step: None, globals: &[], callees: FN_552_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_50b130cdfbc3, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_50b130cdfbc3_step), globals: &[], callees: FN_553_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_50b130cdfbc3, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_50b130cdfbc3_step), globals: &[], callees: FN_554_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_47655b4efe6a, step: None, globals: &[], callees: FN_556_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_e883f799d9a3, step: None, globals: FN_587_GLOBALS, callees: FN_587_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_588_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_589_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_590_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_591_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_592_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_50b130cdfbc3, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_50b130cdfbc3_step), globals: &[], callees: FN_593_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_5::ChunkFns::f_50b130cdfbc3, step: Some(ctb_wasm_sub_85900_15192_5::ChunkFns::f_50b130cdfbc3_step), globals: &[], callees: FN_594_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_ced771c18b07, step: Some(ctb_wasm_sub_85900_15192_6::ChunkFns::f_ced771c18b07_step), globals: &[], callees: FN_595_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_ced771c18b07, step: Some(ctb_wasm_sub_85900_15192_6::ChunkFns::f_ced771c18b07_step), globals: &[], callees: FN_596_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_ced771c18b07, step: Some(ctb_wasm_sub_85900_15192_6::ChunkFns::f_ced771c18b07_step), globals: &[], callees: FN_597_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_93d50070b63f, step: Some(ctb_wasm_sub_85900_15192_6::ChunkFns::f_93d50070b63f_step), globals: &[], callees: FN_598_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85900_43292_2::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_599_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_657_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8eedf44d32e7, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_15192_4::ChunkFns::f_f0159559c3c4, step: None, globals: &[], callees: FN_491_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_29755b1f6ab0, step: None, globals: &[], callees: FN_231_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d29ee71b9e66, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_d29ee71b9e66_step), globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_600_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_623_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_643_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_bb8981bc8c72, step: Some(ctb_wasm_sub_85900_15192::ChunkFns::f_bb8981bc8c72_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_85866ddfdac4, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_ebb3bb6e7eb1, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_15192::ChunkFns::f_ebb3bb6e7eb1, step: None, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_662_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_15192::ChunkFns::f_d5422a1d1364, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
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
    (8590015099u128, [0x05, 0x7c, 0x1c, 0x85, 0x17, 0x54, 0x2b, 0xda, 0xcc, 0xe4, 0xea, 0xd6, 0x3f, 0x48, 0x26, 0xa4, 0x4b, 0x24, 0xf0, 0x06, 0x37, 0x73, 0x1e, 0x2a, 0x77, 0x56, 0xf5, 0xf1, 0xbc, 0xc7, 0x97, 0x75]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_15192/l8590015099@l8590046253",
    accounting_version: 2u32,
    wasm_sha256: [0xef, 0x42, 0x50, 0x8c, 0xf6, 0xb4, 0xc6, 0xd0, 0xb6, 0x36, 0xd4, 0xef, 0xef, 0x6b, 0x13, 0x43, 0x01, 0x6c, 0x2d, 0xfd, 0x2a, 0xbb, 0xdc, 0x08, 0x4f, 0x82, 0x12, 0x3b, 0x1c, 0xee, 0xaf, 0xc5],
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
    let g1092: i32 = 256i32;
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
    vm.heap_ptr = g1092;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39, g40, g41, g42, g43, g44, g45, g46, g47, g48, g49, g50, g51, g52, g53, g54, g55, g56, g57, g58, g59, g60, g61, g62, g63, g64, g65, g66, g67, g68, g69, g70, g71, g72, g73, g74, g75, g76, g77, g78, g79, g80, g81, g82, g83, g84, g85, g86, g87, g88, g89, g90, g91, g92, g93, g94, g95, g96, g97, g98, g99, g100, g101, g102, g103, g104, g105, g106, g107, g108, g109, g110, g111, g112, g113, g114, g115, g116, g117, g118, g119, g120, g121, g122, g123, g124, g125, g126, g127, g128, g129, g130, g131, g132, g133, g134, g135, g136, g137, g138, g139, g140, g141, g142, g143, g144, g145, g146, g147, g148, g149, g150, g151, g152, g153, g154, g155, g156, g157, g158, g159, g160, g161, g162, g163, g164, g165, g166, g167, g168, g169, g170, g171, g172, g173, g174, g175, g176, g177, g178, g179, g180, g181, g182, g183, g184, g185, g186, g187, g188, g189, g190, g191, g192, g193, g194, g195, g196, g197, g198, g199, g200, g201, g202, g203, g204, g205, g206, g207, g208, g209, g210, g211, g212, g213, g214, g215, g216, g217, g218, g219, g220, g221, g222, g223, g224, g225, g226, g227, g228, g229, g230, g231, g232, g233, g234, g235, g236, g237, g238, g239, g240, g241, g242, g243, g244, g245, g246, g247, g248, g249, g250, g251, g252, g253, g254, g255, g256, g257, g258, g259, g260, g261, g262, g263, g264, g265, g266, g267, g268, g269, g270, g271, g272, g273, g274, g275, g276, g277, g278, g279, g280, g281, g282, g283, g284, g285, g286, g287, g288, g289, g290, g291, g292, g293, g294, g295, g296, g297, g298, g299, g300, g301, g302, g303, g304, g305, g306, g307, g308, g309, g310, g311, g312, g313, g314, g315, g316, g317, g318, g319, g320, g321, g322, g323, g324, g325, g326, g327, g328, g329, g330, g331, g332, g333, g334, g335, g336, g337, g338, g339, g340, g341, g342, g343, g344, g345, g346, g347, g348, g349, g350, g351, g352, g353, g354, g355, g356, g357, g358, g359, g360, g361, g362, g363, g364, g365, g366, g367, g368, g369, g370, g371, g372, g373, g374, g375, g376, g377, g378, g379, g380, g381, g382, g383, g384, g385, g386, g387, g388, g389, g390, g391, g392, g393, g394, g395, g396, g397, g398, g399, g400, g401, g402, g403, g404, g405, g406, g407, g408, g409, g410, g411, g412, g413, g414, g415, g416, g417, g418, g419, g420, g421, g422, g423, g424, g425, g426, g427, g428, g429, g430, g431, g432, g433, g434, g435, g436, g437, g438, g439, g440, g441, g442, g443, g444, g445, g446, g447, g448, g449, g450, g451, g452, g453, g454, g455, g456, g457, g458, g459, g460, g461, g462, g463, g464, g465, g466, g467, g468, g469, g470, g471, g472, g473, g474, g475, g476, g477, g478, g479, g480, g481, g482, g483, g484, g485, g486, g487, g488, g489, g490, g491, g492, g493, g494, g495, g496, g497, g498, g499, g500, g501, g502, g503, g504, g505, g506, g507, g508, g509, g510, g511, g512, g513, g514, g515, g516, g517, g518, g519, g520, g521, g522, g523, g524, g525, g526, g527, g528, g529, g530, g531, g532, g533, g534, g535, g536, g537, g538, g539, g540, g541, g542, g543, g544, g545, g546, g547, g548, g549, g550, g551, g552, g553, g554, g555, g556, g557, g558, g559, g560, g561, g562, g563, g564, g565, g566, g567, g568, g569, g570, g571, g572, g573, g574, g575, g576, g577, g578, g579, g580, g581, g582, g583, g584, g585, g586, g587, g588, g589, g590, g591, g592, g593, g594, g595, g596, g597, g598, g599, g600, g601, g602, g603, g604, g605, g606, g607, g608, g609, g610, g611, g612, g613, g614, g615, g616, g617, g618, g619, g620, g621, g622, g623, g624, g625, g626, g627, g628, g629, g630, g631, g632, g633, g634, g635, g636, g637, g638, g639, g640, g641, g642, g643, g644, g645, g646, g647, g648, g649, g650, g651, g652, g653, g654, g655, g656, g657, g658, g659, g660, g661, g662, g663, g664, g665, g666, g667, g668, g669, g670, g671, g672, g673, g674, g675, g676, g677, g678, g679, g680, g681, g682, g683, g684, g685, g686, g687, g688, g689, g690, g691, g692, g693, g694, g695, g696, g697, g698, g699, g700, g701, g702, g703, g704, g705, g706, g707, g708, g709, g710, g711, g712, g713, g714, g715, g716, g717, g718, g719, g720, g721, g722, g723, g724, g725, g726, g727, g728, g729, g730, g731, g732, g733, g734, g735, g736, g737, g738, g739, g740, g741, g742, g743, g744, g745, g746, g747, g748, g749, g750, g751, g752, g753, g754, g755, g756, g757, g758, g759, g760, g761, g762, g763, g764, g765, g766, g767, g768, g769, g770, g771, g772, g773, g774, g775, g776, g777, g778, g779, g780, g781, g782, g783, g784, g785, g786, g787, g788, g789, g790, g791, g792, g793, g794, g795, g796, g797, g798, g799, g800, g801, g802, g803, g804, g805, g806, g807, g808, g809, g810, g811, g812, g813, g814, g815, g816, g817, g818, g819, g820, g821, g822, g823, g824, g825, g826, g827, g828, g829, g830, g831, g832, g833, g834, g835, g836, g837, g838, g839, g840, g841, g842, g843, g844, g845, g846, g847, g848, g849, g850, g851, g852, g853, g854, g855, g856, g857, g858, g859, g860, g861, g862, g863, g864, g865, g866, g867, g868, g869, g870, g871, g872, g873, g874, g875, g876, g877, g878, g879, g880, g881, g882, g883, g884, g885, g886, g887, g888, g889, g890, g891, g892, g893, g894, g895, g896, g897, g898, g899, g900, g901, g902, g903, g904, g905, g906, g907, g908, g909, g910, g911, g912, g913, g914, g915, g916, g917, g918, g919, g920, g921, g922, g923, g924, g925, g926, g927, g928, g929, g930, g931, g932, g933, g934, g935, g936, g937, g938, g939, g940, g941, g942, g943, g944, g945, g946, g947, g948, g949, g950, g951, g952, g953, g954, g955, g956, g957, g958, g959, g960, g961, g962, g963, g964, g965, g966, g967, g968, g969, g970, g971, g972, g973, g974, g975, g976, g977, g978, g979, g980, g981, g982, g983, g984, g985, g986, g987, g988, g989, g990, g991, g992, g993, g994, g995, g996, g997, g998, g999, g1000, g1001, g1002, g1003, g1004, g1005, g1006, g1007, g1008, g1009, g1010, g1011, g1012, g1013, g1014, g1015, g1016, g1017, g1018, g1019, g1020, g1021, g1022, g1023, g1024, g1025, g1026, g1027, g1028, g1029, g1030, g1031, g1032, g1033, g1034, g1035, g1036, g1037, g1038, g1039, g1040, g1041, g1042, g1043, g1044, g1045, g1046, g1047, g1048, g1049, g1050, g1051, g1052, g1053, g1054, g1055, g1056, g1057, g1058, g1059, g1060, g1061, g1062, g1063, g1064, g1065, g1066, g1067, g1068, g1069, g1070, g1071, g1072, g1073, g1074, g1075, g1076, g1077, g1078, g1079, g1080, g1081, g1082, g1083, g1084, g1085, g1086, g1087, g1088, g1089, g1090, g1091];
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
            "__c_23" => self.vm.globals_i32.get(24usize).copied(),
            "__c_24" => self.vm.globals_i32.get(25usize).copied(),
            "__c_25" => self.vm.globals_i32.get(26usize).copied(),
            "__c_26" => self.vm.globals_i32.get(27usize).copied(),
            "__c_27" => self.vm.globals_i32.get(28usize).copied(),
            "__c_28" => self.vm.globals_i32.get(29usize).copied(),
            "__c_29" => self.vm.globals_i32.get(30usize).copied(),
            "__c_30" => self.vm.globals_i32.get(31usize).copied(),
            "__c_31" => self.vm.globals_i32.get(32usize).copied(),
            "__c_32" => self.vm.globals_i32.get(33usize).copied(),
            "__c_33" => self.vm.globals_i32.get(34usize).copied(),
            "__c_34" => self.vm.globals_i32.get(35usize).copied(),
            "__c_35" => self.vm.globals_i32.get(36usize).copied(),
            "__c_36" => self.vm.globals_i32.get(37usize).copied(),
            "__c_37" => self.vm.globals_i32.get(38usize).copied(),
            "__c_38" => self.vm.globals_i32.get(39usize).copied(),
            "__c_39" => self.vm.globals_i32.get(40usize).copied(),
            "__c_40" => self.vm.globals_i32.get(41usize).copied(),
            "__c_41" => self.vm.globals_i32.get(42usize).copied(),
            "__c_42" => self.vm.globals_i32.get(43usize).copied(),
            "__c_43" => self.vm.globals_i32.get(44usize).copied(),
            "__c_44" => self.vm.globals_i32.get(45usize).copied(),
            "__c_45" => self.vm.globals_i32.get(46usize).copied(),
            "__c_46" => self.vm.globals_i32.get(47usize).copied(),
            "__c_47" => self.vm.globals_i32.get(48usize).copied(),
            "__c_48" => self.vm.globals_i32.get(49usize).copied(),
            "__c_49" => self.vm.globals_i32.get(50usize).copied(),
            "__c_50" => self.vm.globals_i32.get(51usize).copied(),
            "__c_51" => self.vm.globals_i32.get(52usize).copied(),
            "__c_52" => self.vm.globals_i32.get(53usize).copied(),
            "__c_53" => self.vm.globals_i32.get(54usize).copied(),
            "__c_54" => self.vm.globals_i32.get(55usize).copied(),
            "__c_55" => self.vm.globals_i32.get(56usize).copied(),
            "__c_56" => self.vm.globals_i32.get(57usize).copied(),
            "__c_57" => self.vm.globals_i32.get(58usize).copied(),
            "__c_58" => self.vm.globals_i32.get(59usize).copied(),
            "__c_59" => self.vm.globals_i32.get(60usize).copied(),
            "__c_60" => self.vm.globals_i32.get(61usize).copied(),
            "__c_61" => self.vm.globals_i32.get(62usize).copied(),
            "__c_62" => self.vm.globals_i32.get(63usize).copied(),
            "__c_63" => self.vm.globals_i32.get(64usize).copied(),
            "__c_64" => self.vm.globals_i32.get(65usize).copied(),
            "__c_65" => self.vm.globals_i32.get(66usize).copied(),
            "__c_66" => self.vm.globals_i32.get(67usize).copied(),
            "__c_67" => self.vm.globals_i32.get(68usize).copied(),
            "__c_68" => self.vm.globals_i32.get(69usize).copied(),
            "__c_69" => self.vm.globals_i32.get(70usize).copied(),
            "__c_70" => self.vm.globals_i32.get(71usize).copied(),
            "__c_71" => self.vm.globals_i32.get(72usize).copied(),
            "__c_72" => self.vm.globals_i32.get(73usize).copied(),
            "__c_73" => self.vm.globals_i32.get(74usize).copied(),
            "__c_74" => self.vm.globals_i32.get(75usize).copied(),
            "__c_75" => self.vm.globals_i32.get(76usize).copied(),
            "__c_76" => self.vm.globals_i32.get(77usize).copied(),
            "__c_77" => self.vm.globals_i32.get(78usize).copied(),
            "__c_78" => self.vm.globals_i32.get(79usize).copied(),
            "__c_79" => self.vm.globals_i32.get(80usize).copied(),
            "__c_80" => self.vm.globals_i32.get(81usize).copied(),
            "__c_81" => self.vm.globals_i32.get(82usize).copied(),
            "__c_82" => self.vm.globals_i32.get(83usize).copied(),
            "__c_83" => self.vm.globals_i32.get(84usize).copied(),
            "__c_84" => self.vm.globals_i32.get(85usize).copied(),
            "__c_85" => self.vm.globals_i32.get(86usize).copied(),
            "__c_86" => self.vm.globals_i32.get(87usize).copied(),
            "__c_87" => self.vm.globals_i32.get(88usize).copied(),
            "__c_88" => self.vm.globals_i32.get(89usize).copied(),
            "__c_89" => self.vm.globals_i32.get(90usize).copied(),
            "__c_90" => self.vm.globals_i32.get(91usize).copied(),
            "__c_91" => self.vm.globals_i32.get(92usize).copied(),
            "__c_92" => self.vm.globals_i32.get(93usize).copied(),
            "__c_93" => self.vm.globals_i32.get(94usize).copied(),
            "__c_94" => self.vm.globals_i32.get(95usize).copied(),
            "__c_95" => self.vm.globals_i32.get(96usize).copied(),
            "__c_96" => self.vm.globals_i32.get(97usize).copied(),
            "__c_97" => self.vm.globals_i32.get(98usize).copied(),
            "__c_98" => self.vm.globals_i32.get(99usize).copied(),
            "__c_99" => self.vm.globals_i32.get(100usize).copied(),
            "__c_100" => self.vm.globals_i32.get(101usize).copied(),
            "__c_101" => self.vm.globals_i32.get(102usize).copied(),
            "__c_102" => self.vm.globals_i32.get(103usize).copied(),
            "__c_103" => self.vm.globals_i32.get(104usize).copied(),
            "__c_104" => self.vm.globals_i32.get(105usize).copied(),
            "__c_105" => self.vm.globals_i32.get(106usize).copied(),
            "__c_106" => self.vm.globals_i32.get(107usize).copied(),
            "__c_107" => self.vm.globals_i32.get(108usize).copied(),
            "__c_108" => self.vm.globals_i32.get(109usize).copied(),
            "__c_109" => self.vm.globals_i32.get(110usize).copied(),
            "__c_110" => self.vm.globals_i32.get(111usize).copied(),
            "__c_111" => self.vm.globals_i32.get(112usize).copied(),
            "__c_112" => self.vm.globals_i32.get(113usize).copied(),
            "__c_113" => self.vm.globals_i32.get(114usize).copied(),
            "__c_114" => self.vm.globals_i32.get(115usize).copied(),
            "__c_115" => self.vm.globals_i32.get(116usize).copied(),
            "__c_116" => self.vm.globals_i32.get(117usize).copied(),
            "__c_117" => self.vm.globals_i32.get(118usize).copied(),
            "__c_118" => self.vm.globals_i32.get(119usize).copied(),
            "__c_119" => self.vm.globals_i32.get(120usize).copied(),
            "__c_120" => self.vm.globals_i32.get(121usize).copied(),
            "__c_121" => self.vm.globals_i32.get(122usize).copied(),
            "__c_122" => self.vm.globals_i32.get(123usize).copied(),
            "__c_123" => self.vm.globals_i32.get(124usize).copied(),
            "__c_124" => self.vm.globals_i32.get(125usize).copied(),
            "__c_125" => self.vm.globals_i32.get(126usize).copied(),
            "__c_126" => self.vm.globals_i32.get(127usize).copied(),
            "__c_127" => self.vm.globals_i32.get(128usize).copied(),
            "__c_128" => self.vm.globals_i32.get(129usize).copied(),
            "__c_129" => self.vm.globals_i32.get(130usize).copied(),
            "__c_130" => self.vm.globals_i32.get(131usize).copied(),
            "__c_131" => self.vm.globals_i32.get(132usize).copied(),
            "__c_132" => self.vm.globals_i32.get(133usize).copied(),
            "__c_133" => self.vm.globals_i32.get(134usize).copied(),
            "__c_134" => self.vm.globals_i32.get(135usize).copied(),
            "__c_135" => self.vm.globals_i32.get(136usize).copied(),
            "__c_136" => self.vm.globals_i32.get(137usize).copied(),
            "__c_137" => self.vm.globals_i32.get(138usize).copied(),
            "__c_138" => self.vm.globals_i32.get(139usize).copied(),
            "__c_139" => self.vm.globals_i32.get(140usize).copied(),
            "__c_140" => self.vm.globals_i32.get(141usize).copied(),
            "__c_141" => self.vm.globals_i32.get(142usize).copied(),
            "__c_142" => self.vm.globals_i32.get(143usize).copied(),
            "__c_143" => self.vm.globals_i32.get(144usize).copied(),
            "__c_144" => self.vm.globals_i32.get(145usize).copied(),
            "__c_145" => self.vm.globals_i32.get(146usize).copied(),
            "__c_146" => self.vm.globals_i32.get(147usize).copied(),
            "__c_147" => self.vm.globals_i32.get(148usize).copied(),
            "__c_148" => self.vm.globals_i32.get(149usize).copied(),
            "__c_149" => self.vm.globals_i32.get(150usize).copied(),
            "__c_150" => self.vm.globals_i32.get(151usize).copied(),
            "__c_151" => self.vm.globals_i32.get(152usize).copied(),
            "__c_152" => self.vm.globals_i32.get(153usize).copied(),
            "__c_153" => self.vm.globals_i32.get(154usize).copied(),
            "__c_154" => self.vm.globals_i32.get(155usize).copied(),
            "__c_155" => self.vm.globals_i32.get(156usize).copied(),
            "__c_156" => self.vm.globals_i32.get(157usize).copied(),
            "__c_157" => self.vm.globals_i32.get(158usize).copied(),
            "__c_158" => self.vm.globals_i32.get(159usize).copied(),
            "__c_159" => self.vm.globals_i32.get(160usize).copied(),
            "__c_160" => self.vm.globals_i32.get(161usize).copied(),
            "__c_161" => self.vm.globals_i32.get(162usize).copied(),
            "__c_162" => self.vm.globals_i32.get(163usize).copied(),
            "__c_163" => self.vm.globals_i32.get(164usize).copied(),
            "__c_164" => self.vm.globals_i32.get(165usize).copied(),
            "__c_165" => self.vm.globals_i32.get(166usize).copied(),
            "__c_166" => self.vm.globals_i32.get(167usize).copied(),
            "__c_167" => self.vm.globals_i32.get(168usize).copied(),
            "__c_168" => self.vm.globals_i32.get(169usize).copied(),
            "__c_169" => self.vm.globals_i32.get(170usize).copied(),
            "__c_170" => self.vm.globals_i32.get(171usize).copied(),
            "__c_171" => self.vm.globals_i32.get(172usize).copied(),
            "__c_172" => self.vm.globals_i32.get(173usize).copied(),
            "__c_173" => self.vm.globals_i32.get(174usize).copied(),
            "__c_174" => self.vm.globals_i32.get(175usize).copied(),
            "__c_175" => self.vm.globals_i32.get(176usize).copied(),
            "__c_176" => self.vm.globals_i32.get(177usize).copied(),
            "__c_177" => self.vm.globals_i32.get(178usize).copied(),
            "__c_178" => self.vm.globals_i32.get(179usize).copied(),
            "__c_179" => self.vm.globals_i32.get(180usize).copied(),
            "__c_180" => self.vm.globals_i32.get(181usize).copied(),
            "__c_181" => self.vm.globals_i32.get(182usize).copied(),
            "__c_182" => self.vm.globals_i32.get(183usize).copied(),
            "__c_183" => self.vm.globals_i32.get(184usize).copied(),
            "__c_184" => self.vm.globals_i32.get(185usize).copied(),
            "__c_185" => self.vm.globals_i32.get(186usize).copied(),
            "__c_186" => self.vm.globals_i32.get(187usize).copied(),
            "__c_187" => self.vm.globals_i32.get(188usize).copied(),
            "__c_188" => self.vm.globals_i32.get(189usize).copied(),
            "__c_189" => self.vm.globals_i32.get(190usize).copied(),
            "__c_190" => self.vm.globals_i32.get(191usize).copied(),
            "__c_191" => self.vm.globals_i32.get(192usize).copied(),
            "__c_192" => self.vm.globals_i32.get(193usize).copied(),
            "__c_193" => self.vm.globals_i32.get(194usize).copied(),
            "__c_194" => self.vm.globals_i32.get(195usize).copied(),
            "__c_195" => self.vm.globals_i32.get(196usize).copied(),
            "__c_196" => self.vm.globals_i32.get(197usize).copied(),
            "__c_197" => self.vm.globals_i32.get(198usize).copied(),
            "__c_198" => self.vm.globals_i32.get(199usize).copied(),
            "__c_199" => self.vm.globals_i32.get(200usize).copied(),
            "__c_200" => self.vm.globals_i32.get(201usize).copied(),
            "__c_201" => self.vm.globals_i32.get(202usize).copied(),
            "__c_202" => self.vm.globals_i32.get(203usize).copied(),
            "__c_203" => self.vm.globals_i32.get(204usize).copied(),
            "__c_204" => self.vm.globals_i32.get(205usize).copied(),
            "__c_205" => self.vm.globals_i32.get(206usize).copied(),
            "__c_206" => self.vm.globals_i32.get(207usize).copied(),
            "__c_207" => self.vm.globals_i32.get(208usize).copied(),
            "__c_208" => self.vm.globals_i32.get(209usize).copied(),
            "__c_209" => self.vm.globals_i32.get(210usize).copied(),
            "__c_210" => self.vm.globals_i32.get(211usize).copied(),
            "__c_211" => self.vm.globals_i32.get(212usize).copied(),
            "__c_212" => self.vm.globals_i32.get(213usize).copied(),
            "__c_213" => self.vm.globals_i32.get(214usize).copied(),
            "__c_214" => self.vm.globals_i32.get(215usize).copied(),
            "__c_215" => self.vm.globals_i32.get(216usize).copied(),
            "__c_216" => self.vm.globals_i32.get(217usize).copied(),
            "__c_217" => self.vm.globals_i32.get(218usize).copied(),
            "__c_218" => self.vm.globals_i32.get(219usize).copied(),
            "__c_219" => self.vm.globals_i32.get(220usize).copied(),
            "__c_220" => self.vm.globals_i32.get(221usize).copied(),
            "__c_221" => self.vm.globals_i32.get(222usize).copied(),
            "__c_222" => self.vm.globals_i32.get(223usize).copied(),
            "__c_223" => self.vm.globals_i32.get(224usize).copied(),
            "__c_224" => self.vm.globals_i32.get(225usize).copied(),
            "__c_225" => self.vm.globals_i32.get(226usize).copied(),
            "__c_226" => self.vm.globals_i32.get(227usize).copied(),
            "__c_227" => self.vm.globals_i32.get(228usize).copied(),
            "__c_228" => self.vm.globals_i32.get(229usize).copied(),
            "__c_229" => self.vm.globals_i32.get(230usize).copied(),
            "__c_230" => self.vm.globals_i32.get(231usize).copied(),
            "__c_231" => self.vm.globals_i32.get(232usize).copied(),
            "__c_232" => self.vm.globals_i32.get(233usize).copied(),
            "__c_233" => self.vm.globals_i32.get(234usize).copied(),
            "__c_234" => self.vm.globals_i32.get(235usize).copied(),
            "__c_235" => self.vm.globals_i32.get(236usize).copied(),
            "__c_236" => self.vm.globals_i32.get(237usize).copied(),
            "__c_237" => self.vm.globals_i32.get(238usize).copied(),
            "__c_238" => self.vm.globals_i32.get(239usize).copied(),
            "__c_239" => self.vm.globals_i32.get(240usize).copied(),
            "__c_240" => self.vm.globals_i32.get(241usize).copied(),
            "__c_241" => self.vm.globals_i32.get(242usize).copied(),
            "__c_242" => self.vm.globals_i32.get(243usize).copied(),
            "__c_243" => self.vm.globals_i32.get(244usize).copied(),
            "__c_244" => self.vm.globals_i32.get(245usize).copied(),
            "__c_245" => self.vm.globals_i32.get(246usize).copied(),
            "__c_246" => self.vm.globals_i32.get(247usize).copied(),
            "__c_247" => self.vm.globals_i32.get(248usize).copied(),
            "__c_248" => self.vm.globals_i32.get(249usize).copied(),
            "__c_249" => self.vm.globals_i32.get(250usize).copied(),
            "__c_250" => self.vm.globals_i32.get(251usize).copied(),
            "__c_251" => self.vm.globals_i32.get(252usize).copied(),
            "__c_252" => self.vm.globals_i32.get(253usize).copied(),
            "__c_253" => self.vm.globals_i32.get(254usize).copied(),
            "__c_254" => self.vm.globals_i32.get(255usize).copied(),
            "__c_255" => self.vm.globals_i32.get(256usize).copied(),
            "__c_256" => self.vm.globals_i32.get(257usize).copied(),
            "__c_257" => self.vm.globals_i32.get(258usize).copied(),
            "__c_258" => self.vm.globals_i32.get(259usize).copied(),
            "__c_259" => self.vm.globals_i32.get(260usize).copied(),
            "__c_260" => self.vm.globals_i32.get(261usize).copied(),
            "__c_261" => self.vm.globals_i32.get(262usize).copied(),
            "__c_262" => self.vm.globals_i32.get(263usize).copied(),
            "__c_263" => self.vm.globals_i32.get(264usize).copied(),
            "__c_264" => self.vm.globals_i32.get(265usize).copied(),
            "__c_265" => self.vm.globals_i32.get(266usize).copied(),
            "__c_266" => self.vm.globals_i32.get(267usize).copied(),
            "__c_267" => self.vm.globals_i32.get(268usize).copied(),
            "__c_268" => self.vm.globals_i32.get(269usize).copied(),
            "__c_269" => self.vm.globals_i32.get(270usize).copied(),
            "__c_270" => self.vm.globals_i32.get(271usize).copied(),
            "__c_271" => self.vm.globals_i32.get(272usize).copied(),
            "__c_272" => self.vm.globals_i32.get(273usize).copied(),
            "__c_273" => self.vm.globals_i32.get(274usize).copied(),
            "__c_274" => self.vm.globals_i32.get(275usize).copied(),
            "__c_275" => self.vm.globals_i32.get(276usize).copied(),
            "__c_276" => self.vm.globals_i32.get(277usize).copied(),
            "__c_277" => self.vm.globals_i32.get(278usize).copied(),
            "__c_278" => self.vm.globals_i32.get(279usize).copied(),
            "__c_279" => self.vm.globals_i32.get(280usize).copied(),
            "__c_280" => self.vm.globals_i32.get(281usize).copied(),
            "__c_281" => self.vm.globals_i32.get(282usize).copied(),
            "__c_282" => self.vm.globals_i32.get(283usize).copied(),
            "__c_283" => self.vm.globals_i32.get(284usize).copied(),
            "__c_284" => self.vm.globals_i32.get(285usize).copied(),
            "__c_285" => self.vm.globals_i32.get(286usize).copied(),
            "__c_286" => self.vm.globals_i32.get(287usize).copied(),
            "__c_287" => self.vm.globals_i32.get(288usize).copied(),
            "__c_288" => self.vm.globals_i32.get(289usize).copied(),
            "__c_289" => self.vm.globals_i32.get(290usize).copied(),
            "__c_290" => self.vm.globals_i32.get(291usize).copied(),
            "__c_291" => self.vm.globals_i32.get(292usize).copied(),
            "__c_292" => self.vm.globals_i32.get(293usize).copied(),
            "__c_293" => self.vm.globals_i32.get(294usize).copied(),
            "__c_294" => self.vm.globals_i32.get(295usize).copied(),
            "__c_295" => self.vm.globals_i32.get(296usize).copied(),
            "__c_296" => self.vm.globals_i32.get(297usize).copied(),
            "__c_297" => self.vm.globals_i32.get(298usize).copied(),
            "__c_298" => self.vm.globals_i32.get(299usize).copied(),
            "__c_299" => self.vm.globals_i32.get(300usize).copied(),
            "__c_300" => self.vm.globals_i32.get(301usize).copied(),
            "__c_301" => self.vm.globals_i32.get(302usize).copied(),
            "__c_302" => self.vm.globals_i32.get(303usize).copied(),
            "__c_303" => self.vm.globals_i32.get(304usize).copied(),
            "__c_304" => self.vm.globals_i32.get(305usize).copied(),
            "__c_305" => self.vm.globals_i32.get(306usize).copied(),
            "__c_306" => self.vm.globals_i32.get(307usize).copied(),
            "__c_307" => self.vm.globals_i32.get(308usize).copied(),
            "__c_308" => self.vm.globals_i32.get(309usize).copied(),
            "__c_309" => self.vm.globals_i32.get(310usize).copied(),
            "__c_310" => self.vm.globals_i32.get(311usize).copied(),
            "__c_311" => self.vm.globals_i32.get(312usize).copied(),
            "__c_312" => self.vm.globals_i32.get(313usize).copied(),
            "__c_313" => self.vm.globals_i32.get(314usize).copied(),
            "__c_314" => self.vm.globals_i32.get(315usize).copied(),
            "__c_315" => self.vm.globals_i32.get(316usize).copied(),
            "__c_316" => self.vm.globals_i32.get(317usize).copied(),
            "__c_317" => self.vm.globals_i32.get(318usize).copied(),
            "__c_318" => self.vm.globals_i32.get(319usize).copied(),
            "__c_319" => self.vm.globals_i32.get(320usize).copied(),
            "__c_320" => self.vm.globals_i32.get(321usize).copied(),
            "__c_321" => self.vm.globals_i32.get(322usize).copied(),
            "__c_322" => self.vm.globals_i32.get(323usize).copied(),
            "__c_323" => self.vm.globals_i32.get(324usize).copied(),
            "__c_324" => self.vm.globals_i32.get(325usize).copied(),
            "__c_325" => self.vm.globals_i32.get(326usize).copied(),
            "__c_326" => self.vm.globals_i32.get(327usize).copied(),
            "__c_327" => self.vm.globals_i32.get(328usize).copied(),
            "__c_328" => self.vm.globals_i32.get(329usize).copied(),
            "__c_329" => self.vm.globals_i32.get(330usize).copied(),
            "__c_330" => self.vm.globals_i32.get(331usize).copied(),
            "__c_331" => self.vm.globals_i32.get(332usize).copied(),
            "__c_332" => self.vm.globals_i32.get(333usize).copied(),
            "__c_333" => self.vm.globals_i32.get(334usize).copied(),
            "__c_334" => self.vm.globals_i32.get(335usize).copied(),
            "__c_335" => self.vm.globals_i32.get(336usize).copied(),
            "__c_336" => self.vm.globals_i32.get(337usize).copied(),
            "__c_337" => self.vm.globals_i32.get(338usize).copied(),
            "__c_338" => self.vm.globals_i32.get(339usize).copied(),
            "__c_339" => self.vm.globals_i32.get(340usize).copied(),
            "__c_340" => self.vm.globals_i32.get(341usize).copied(),
            "__c_341" => self.vm.globals_i32.get(342usize).copied(),
            "__c_342" => self.vm.globals_i32.get(343usize).copied(),
            "__c_343" => self.vm.globals_i32.get(344usize).copied(),
            "__c_344" => self.vm.globals_i32.get(345usize).copied(),
            "__c_345" => self.vm.globals_i32.get(346usize).copied(),
            "__c_346" => self.vm.globals_i32.get(347usize).copied(),
            "__c_347" => self.vm.globals_i32.get(348usize).copied(),
            "__c_348" => self.vm.globals_i32.get(349usize).copied(),
            "__c_349" => self.vm.globals_i32.get(350usize).copied(),
            "__c_350" => self.vm.globals_i32.get(351usize).copied(),
            "__c_351" => self.vm.globals_i32.get(352usize).copied(),
            "__c_352" => self.vm.globals_i32.get(353usize).copied(),
            "__c_353" => self.vm.globals_i32.get(354usize).copied(),
            "__c_354" => self.vm.globals_i32.get(355usize).copied(),
            "__c_355" => self.vm.globals_i32.get(356usize).copied(),
            "__c_356" => self.vm.globals_i32.get(357usize).copied(),
            "__c_357" => self.vm.globals_i32.get(358usize).copied(),
            "__c_358" => self.vm.globals_i32.get(359usize).copied(),
            "__c_359" => self.vm.globals_i32.get(360usize).copied(),
            "__c_360" => self.vm.globals_i32.get(361usize).copied(),
            "__c_361" => self.vm.globals_i32.get(362usize).copied(),
            "__c_362" => self.vm.globals_i32.get(363usize).copied(),
            "__c_363" => self.vm.globals_i32.get(364usize).copied(),
            "__c_364" => self.vm.globals_i32.get(365usize).copied(),
            "__c_365" => self.vm.globals_i32.get(366usize).copied(),
            "__c_366" => self.vm.globals_i32.get(367usize).copied(),
            "__c_367" => self.vm.globals_i32.get(368usize).copied(),
            "__c_368" => self.vm.globals_i32.get(369usize).copied(),
            "__c_369" => self.vm.globals_i32.get(370usize).copied(),
            "__c_370" => self.vm.globals_i32.get(371usize).copied(),
            "__c_371" => self.vm.globals_i32.get(372usize).copied(),
            "__c_372" => self.vm.globals_i32.get(373usize).copied(),
            "__c_373" => self.vm.globals_i32.get(374usize).copied(),
            "__c_374" => self.vm.globals_i32.get(375usize).copied(),
            "__c_375" => self.vm.globals_i32.get(376usize).copied(),
            "__c_376" => self.vm.globals_i32.get(377usize).copied(),
            "__c_377" => self.vm.globals_i32.get(378usize).copied(),
            "__c_378" => self.vm.globals_i32.get(379usize).copied(),
            "__c_379" => self.vm.globals_i32.get(380usize).copied(),
            "__c_380" => self.vm.globals_i32.get(381usize).copied(),
            "__c_381" => self.vm.globals_i32.get(382usize).copied(),
            "__c_382" => self.vm.globals_i32.get(383usize).copied(),
            "__c_383" => self.vm.globals_i32.get(384usize).copied(),
            "__c_384" => self.vm.globals_i32.get(385usize).copied(),
            "__c_385" => self.vm.globals_i32.get(386usize).copied(),
            "__c_386" => self.vm.globals_i32.get(387usize).copied(),
            "__c_387" => self.vm.globals_i32.get(388usize).copied(),
            "__c_388" => self.vm.globals_i32.get(389usize).copied(),
            "__c_389" => self.vm.globals_i32.get(390usize).copied(),
            "__c_390" => self.vm.globals_i32.get(391usize).copied(),
            "__c_391" => self.vm.globals_i32.get(392usize).copied(),
            "__c_392" => self.vm.globals_i32.get(393usize).copied(),
            "__c_393" => self.vm.globals_i32.get(394usize).copied(),
            "__c_394" => self.vm.globals_i32.get(395usize).copied(),
            "__c_395" => self.vm.globals_i32.get(396usize).copied(),
            "__c_396" => self.vm.globals_i32.get(397usize).copied(),
            "__c_397" => self.vm.globals_i32.get(398usize).copied(),
            "__c_398" => self.vm.globals_i32.get(399usize).copied(),
            "__c_399" => self.vm.globals_i32.get(400usize).copied(),
            "__c_400" => self.vm.globals_i32.get(401usize).copied(),
            "__c_401" => self.vm.globals_i32.get(402usize).copied(),
            "__c_402" => self.vm.globals_i32.get(403usize).copied(),
            "__c_403" => self.vm.globals_i32.get(404usize).copied(),
            "__c_404" => self.vm.globals_i32.get(405usize).copied(),
            "__c_405" => self.vm.globals_i32.get(406usize).copied(),
            "__c_406" => self.vm.globals_i32.get(407usize).copied(),
            "__c_407" => self.vm.globals_i32.get(408usize).copied(),
            "__c_408" => self.vm.globals_i32.get(409usize).copied(),
            "__c_409" => self.vm.globals_i32.get(410usize).copied(),
            "__c_410" => self.vm.globals_i32.get(411usize).copied(),
            "__c_411" => self.vm.globals_i32.get(412usize).copied(),
            "__c_412" => self.vm.globals_i32.get(413usize).copied(),
            "__c_413" => self.vm.globals_i32.get(414usize).copied(),
            "__c_414" => self.vm.globals_i32.get(415usize).copied(),
            "__c_415" => self.vm.globals_i32.get(416usize).copied(),
            "__c_416" => self.vm.globals_i32.get(417usize).copied(),
            "__c_417" => self.vm.globals_i32.get(418usize).copied(),
            "__c_418" => self.vm.globals_i32.get(419usize).copied(),
            "__c_419" => self.vm.globals_i32.get(420usize).copied(),
            "__c_420" => self.vm.globals_i32.get(421usize).copied(),
            "__c_421" => self.vm.globals_i32.get(422usize).copied(),
            "__c_422" => self.vm.globals_i32.get(423usize).copied(),
            "__c_423" => self.vm.globals_i32.get(424usize).copied(),
            "__c_424" => self.vm.globals_i32.get(425usize).copied(),
            "__c_425" => self.vm.globals_i32.get(426usize).copied(),
            "__c_426" => self.vm.globals_i32.get(427usize).copied(),
            "__c_427" => self.vm.globals_i32.get(428usize).copied(),
            "__c_428" => self.vm.globals_i32.get(429usize).copied(),
            "__c_429" => self.vm.globals_i32.get(430usize).copied(),
            "__c_430" => self.vm.globals_i32.get(431usize).copied(),
            "__c_431" => self.vm.globals_i32.get(432usize).copied(),
            "__c_432" => self.vm.globals_i32.get(433usize).copied(),
            "__c_433" => self.vm.globals_i32.get(434usize).copied(),
            "__c_434" => self.vm.globals_i32.get(435usize).copied(),
            "__c_435" => self.vm.globals_i32.get(436usize).copied(),
            "__c_436" => self.vm.globals_i32.get(437usize).copied(),
            "__c_437" => self.vm.globals_i32.get(438usize).copied(),
            "__c_438" => self.vm.globals_i32.get(439usize).copied(),
            "__c_439" => self.vm.globals_i32.get(440usize).copied(),
            "__c_440" => self.vm.globals_i32.get(441usize).copied(),
            "__c_441" => self.vm.globals_i32.get(442usize).copied(),
            "__c_442" => self.vm.globals_i32.get(443usize).copied(),
            "__c_443" => self.vm.globals_i32.get(444usize).copied(),
            "__c_444" => self.vm.globals_i32.get(445usize).copied(),
            "__c_445" => self.vm.globals_i32.get(446usize).copied(),
            "__c_446" => self.vm.globals_i32.get(447usize).copied(),
            "__c_447" => self.vm.globals_i32.get(448usize).copied(),
            "__c_448" => self.vm.globals_i32.get(449usize).copied(),
            "__c_449" => self.vm.globals_i32.get(450usize).copied(),
            "__c_450" => self.vm.globals_i32.get(451usize).copied(),
            "__c_451" => self.vm.globals_i32.get(452usize).copied(),
            "__c_452" => self.vm.globals_i32.get(453usize).copied(),
            "__c_453" => self.vm.globals_i32.get(454usize).copied(),
            "__c_454" => self.vm.globals_i32.get(455usize).copied(),
            "__c_455" => self.vm.globals_i32.get(456usize).copied(),
            "__c_456" => self.vm.globals_i32.get(457usize).copied(),
            "__c_457" => self.vm.globals_i32.get(458usize).copied(),
            "__c_458" => self.vm.globals_i32.get(459usize).copied(),
            "__c_459" => self.vm.globals_i32.get(460usize).copied(),
            "__c_460" => self.vm.globals_i32.get(461usize).copied(),
            "__c_461" => self.vm.globals_i32.get(462usize).copied(),
            "__c_462" => self.vm.globals_i32.get(463usize).copied(),
            "__c_463" => self.vm.globals_i32.get(464usize).copied(),
            "__c_464" => self.vm.globals_i32.get(465usize).copied(),
            "__c_465" => self.vm.globals_i32.get(466usize).copied(),
            "__c_466" => self.vm.globals_i32.get(467usize).copied(),
            "__c_467" => self.vm.globals_i32.get(468usize).copied(),
            "__c_468" => self.vm.globals_i32.get(469usize).copied(),
            "__c_469" => self.vm.globals_i32.get(470usize).copied(),
            "__c_470" => self.vm.globals_i32.get(471usize).copied(),
            "__c_471" => self.vm.globals_i32.get(472usize).copied(),
            "__c_472" => self.vm.globals_i32.get(473usize).copied(),
            "__c_473" => self.vm.globals_i32.get(474usize).copied(),
            "__c_474" => self.vm.globals_i32.get(475usize).copied(),
            "__c_475" => self.vm.globals_i32.get(476usize).copied(),
            "__c_476" => self.vm.globals_i32.get(477usize).copied(),
            "__c_477" => self.vm.globals_i32.get(478usize).copied(),
            "__c_478" => self.vm.globals_i32.get(479usize).copied(),
            "__c_479" => self.vm.globals_i32.get(480usize).copied(),
            "__c_480" => self.vm.globals_i32.get(481usize).copied(),
            "__c_481" => self.vm.globals_i32.get(482usize).copied(),
            "__c_482" => self.vm.globals_i32.get(483usize).copied(),
            "__c_483" => self.vm.globals_i32.get(484usize).copied(),
            "__c_484" => self.vm.globals_i32.get(485usize).copied(),
            "__c_485" => self.vm.globals_i32.get(486usize).copied(),
            "__c_486" => self.vm.globals_i32.get(487usize).copied(),
            "__c_487" => self.vm.globals_i32.get(488usize).copied(),
            "__c_488" => self.vm.globals_i32.get(489usize).copied(),
            "__c_489" => self.vm.globals_i32.get(490usize).copied(),
            "__c_490" => self.vm.globals_i32.get(491usize).copied(),
            "__c_491" => self.vm.globals_i32.get(492usize).copied(),
            "__c_492" => self.vm.globals_i32.get(493usize).copied(),
            "__c_493" => self.vm.globals_i32.get(494usize).copied(),
            "__c_494" => self.vm.globals_i32.get(495usize).copied(),
            "__c_495" => self.vm.globals_i32.get(496usize).copied(),
            "__c_496" => self.vm.globals_i32.get(497usize).copied(),
            "__c_497" => self.vm.globals_i32.get(498usize).copied(),
            "__c_498" => self.vm.globals_i32.get(499usize).copied(),
            "__c_499" => self.vm.globals_i32.get(500usize).copied(),
            "__c_500" => self.vm.globals_i32.get(501usize).copied(),
            "__c_501" => self.vm.globals_i32.get(502usize).copied(),
            "__c_502" => self.vm.globals_i32.get(503usize).copied(),
            "__c_503" => self.vm.globals_i32.get(504usize).copied(),
            "__c_504" => self.vm.globals_i32.get(505usize).copied(),
            "__c_505" => self.vm.globals_i32.get(506usize).copied(),
            "__c_506" => self.vm.globals_i32.get(507usize).copied(),
            "__c_507" => self.vm.globals_i32.get(508usize).copied(),
            "__c_508" => self.vm.globals_i32.get(509usize).copied(),
            "__c_509" => self.vm.globals_i32.get(510usize).copied(),
            "__c_510" => self.vm.globals_i32.get(511usize).copied(),
            "__c_511" => self.vm.globals_i32.get(512usize).copied(),
            "__c_512" => self.vm.globals_i32.get(513usize).copied(),
            "__c_513" => self.vm.globals_i32.get(514usize).copied(),
            "__c_514" => self.vm.globals_i32.get(515usize).copied(),
            "__c_515" => self.vm.globals_i32.get(516usize).copied(),
            "__c_516" => self.vm.globals_i32.get(517usize).copied(),
            "__c_517" => self.vm.globals_i32.get(518usize).copied(),
            "__c_518" => self.vm.globals_i32.get(519usize).copied(),
            "__c_519" => self.vm.globals_i32.get(520usize).copied(),
            "__c_520" => self.vm.globals_i32.get(521usize).copied(),
            "__c_521" => self.vm.globals_i32.get(522usize).copied(),
            "__c_522" => self.vm.globals_i32.get(523usize).copied(),
            "__c_523" => self.vm.globals_i32.get(524usize).copied(),
            "__c_524" => self.vm.globals_i32.get(525usize).copied(),
            "__c_525" => self.vm.globals_i32.get(526usize).copied(),
            "__c_526" => self.vm.globals_i32.get(527usize).copied(),
            "__c_527" => self.vm.globals_i32.get(528usize).copied(),
            "__c_528" => self.vm.globals_i32.get(529usize).copied(),
            "__c_529" => self.vm.globals_i32.get(530usize).copied(),
            "__c_530" => self.vm.globals_i32.get(531usize).copied(),
            "__c_531" => self.vm.globals_i32.get(532usize).copied(),
            "__c_532" => self.vm.globals_i32.get(533usize).copied(),
            "__c_533" => self.vm.globals_i32.get(534usize).copied(),
            "__c_534" => self.vm.globals_i32.get(535usize).copied(),
            "__c_535" => self.vm.globals_i32.get(536usize).copied(),
            "__c_536" => self.vm.globals_i32.get(537usize).copied(),
            "__c_537" => self.vm.globals_i32.get(538usize).copied(),
            "__c_538" => self.vm.globals_i32.get(539usize).copied(),
            "__c_539" => self.vm.globals_i32.get(540usize).copied(),
            "__c_540" => self.vm.globals_i32.get(541usize).copied(),
            "__c_541" => self.vm.globals_i32.get(542usize).copied(),
            "__c_542" => self.vm.globals_i32.get(543usize).copied(),
            "__c_543" => self.vm.globals_i32.get(544usize).copied(),
            "__c_544" => self.vm.globals_i32.get(545usize).copied(),
            "__c_545" => self.vm.globals_i32.get(546usize).copied(),
            "__c_546" => self.vm.globals_i32.get(547usize).copied(),
            "__c_547" => self.vm.globals_i32.get(548usize).copied(),
            "__c_548" => self.vm.globals_i32.get(549usize).copied(),
            "__c_549" => self.vm.globals_i32.get(550usize).copied(),
            "__c_550" => self.vm.globals_i32.get(551usize).copied(),
            "__c_551" => self.vm.globals_i32.get(552usize).copied(),
            "__c_552" => self.vm.globals_i32.get(553usize).copied(),
            "__c_553" => self.vm.globals_i32.get(554usize).copied(),
            "__c_554" => self.vm.globals_i32.get(555usize).copied(),
            "__c_555" => self.vm.globals_i32.get(556usize).copied(),
            "__c_556" => self.vm.globals_i32.get(557usize).copied(),
            "__c_557" => self.vm.globals_i32.get(558usize).copied(),
            "__c_558" => self.vm.globals_i32.get(559usize).copied(),
            "__c_559" => self.vm.globals_i32.get(560usize).copied(),
            "__c_560" => self.vm.globals_i32.get(561usize).copied(),
            "__c_561" => self.vm.globals_i32.get(562usize).copied(),
            "__c_562" => self.vm.globals_i32.get(563usize).copied(),
            "__c_563" => self.vm.globals_i32.get(564usize).copied(),
            "__c_564" => self.vm.globals_i32.get(565usize).copied(),
            "__c_565" => self.vm.globals_i32.get(566usize).copied(),
            "__c_566" => self.vm.globals_i32.get(567usize).copied(),
            "__c_567" => self.vm.globals_i32.get(568usize).copied(),
            "__c_568" => self.vm.globals_i32.get(569usize).copied(),
            "__c_569" => self.vm.globals_i32.get(570usize).copied(),
            "__c_570" => self.vm.globals_i32.get(571usize).copied(),
            "__c_571" => self.vm.globals_i32.get(572usize).copied(),
            "__c_572" => self.vm.globals_i32.get(573usize).copied(),
            "__c_573" => self.vm.globals_i32.get(574usize).copied(),
            "__c_574" => self.vm.globals_i32.get(575usize).copied(),
            "__c_575" => self.vm.globals_i32.get(576usize).copied(),
            "__c_576" => self.vm.globals_i32.get(577usize).copied(),
            "__c_577" => self.vm.globals_i32.get(578usize).copied(),
            "__c_578" => self.vm.globals_i32.get(579usize).copied(),
            "__c_579" => self.vm.globals_i32.get(580usize).copied(),
            "__c_580" => self.vm.globals_i32.get(581usize).copied(),
            "__c_581" => self.vm.globals_i32.get(582usize).copied(),
            "__c_582" => self.vm.globals_i32.get(583usize).copied(),
            "__c_583" => self.vm.globals_i32.get(584usize).copied(),
            "__c_584" => self.vm.globals_i32.get(585usize).copied(),
            "__c_585" => self.vm.globals_i32.get(586usize).copied(),
            "__c_586" => self.vm.globals_i32.get(587usize).copied(),
            "__c_587" => self.vm.globals_i32.get(588usize).copied(),
            "__c_588" => self.vm.globals_i32.get(589usize).copied(),
            "__c_589" => self.vm.globals_i32.get(590usize).copied(),
            "__c_590" => self.vm.globals_i32.get(591usize).copied(),
            "__c_591" => self.vm.globals_i32.get(592usize).copied(),
            "__c_592" => self.vm.globals_i32.get(593usize).copied(),
            "__c_593" => self.vm.globals_i32.get(594usize).copied(),
            "__c_594" => self.vm.globals_i32.get(595usize).copied(),
            "__c_595" => self.vm.globals_i32.get(596usize).copied(),
            "__c_596" => self.vm.globals_i32.get(597usize).copied(),
            "__c_597" => self.vm.globals_i32.get(598usize).copied(),
            "__c_598" => self.vm.globals_i32.get(599usize).copied(),
            "__c_599" => self.vm.globals_i32.get(600usize).copied(),
            "__c_600" => self.vm.globals_i32.get(601usize).copied(),
            "__c_601" => self.vm.globals_i32.get(602usize).copied(),
            "__c_602" => self.vm.globals_i32.get(603usize).copied(),
            "__c_603" => self.vm.globals_i32.get(604usize).copied(),
            "__c_604" => self.vm.globals_i32.get(605usize).copied(),
            "__c_605" => self.vm.globals_i32.get(606usize).copied(),
            "__c_606" => self.vm.globals_i32.get(607usize).copied(),
            "__c_607" => self.vm.globals_i32.get(608usize).copied(),
            "__c_608" => self.vm.globals_i32.get(609usize).copied(),
            "__c_609" => self.vm.globals_i32.get(610usize).copied(),
            "__c_610" => self.vm.globals_i32.get(611usize).copied(),
            "__c_611" => self.vm.globals_i32.get(612usize).copied(),
            "__c_612" => self.vm.globals_i32.get(613usize).copied(),
            "__c_613" => self.vm.globals_i32.get(614usize).copied(),
            "__c_614" => self.vm.globals_i32.get(615usize).copied(),
            "__c_615" => self.vm.globals_i32.get(616usize).copied(),
            "__c_616" => self.vm.globals_i32.get(617usize).copied(),
            "__c_617" => self.vm.globals_i32.get(618usize).copied(),
            "__c_618" => self.vm.globals_i32.get(619usize).copied(),
            "__c_619" => self.vm.globals_i32.get(620usize).copied(),
            "__c_620" => self.vm.globals_i32.get(621usize).copied(),
            "__c_621" => self.vm.globals_i32.get(622usize).copied(),
            "__c_622" => self.vm.globals_i32.get(623usize).copied(),
            "__c_623" => self.vm.globals_i32.get(624usize).copied(),
            "__c_624" => self.vm.globals_i32.get(625usize).copied(),
            "__c_625" => self.vm.globals_i32.get(626usize).copied(),
            "__c_626" => self.vm.globals_i32.get(627usize).copied(),
            "__c_627" => self.vm.globals_i32.get(628usize).copied(),
            "__c_628" => self.vm.globals_i32.get(629usize).copied(),
            "__c_629" => self.vm.globals_i32.get(630usize).copied(),
            "__c_630" => self.vm.globals_i32.get(631usize).copied(),
            "__c_631" => self.vm.globals_i32.get(632usize).copied(),
            "__c_632" => self.vm.globals_i32.get(633usize).copied(),
            "__c_633" => self.vm.globals_i32.get(634usize).copied(),
            "__c_634" => self.vm.globals_i32.get(635usize).copied(),
            "__c_635" => self.vm.globals_i32.get(636usize).copied(),
            "__c_636" => self.vm.globals_i32.get(637usize).copied(),
            "__c_637" => self.vm.globals_i32.get(638usize).copied(),
            "__c_638" => self.vm.globals_i32.get(639usize).copied(),
            "__c_639" => self.vm.globals_i32.get(640usize).copied(),
            "__c_640" => self.vm.globals_i32.get(641usize).copied(),
            "__c_641" => self.vm.globals_i32.get(642usize).copied(),
            "__c_642" => self.vm.globals_i32.get(643usize).copied(),
            "__c_643" => self.vm.globals_i32.get(644usize).copied(),
            "__c_644" => self.vm.globals_i32.get(645usize).copied(),
            "__c_645" => self.vm.globals_i32.get(646usize).copied(),
            "__c_646" => self.vm.globals_i32.get(647usize).copied(),
            "__c_647" => self.vm.globals_i32.get(648usize).copied(),
            "__c_648" => self.vm.globals_i32.get(649usize).copied(),
            "__c_649" => self.vm.globals_i32.get(650usize).copied(),
            "__c_650" => self.vm.globals_i32.get(651usize).copied(),
            "__c_651" => self.vm.globals_i32.get(652usize).copied(),
            "__c_652" => self.vm.globals_i32.get(653usize).copied(),
            "__c_653" => self.vm.globals_i32.get(654usize).copied(),
            "__c_654" => self.vm.globals_i32.get(655usize).copied(),
            "__c_655" => self.vm.globals_i32.get(656usize).copied(),
            "__c_656" => self.vm.globals_i32.get(657usize).copied(),
            "__c_657" => self.vm.globals_i32.get(658usize).copied(),
            "__c_658" => self.vm.globals_i32.get(659usize).copied(),
            "__c_659" => self.vm.globals_i32.get(660usize).copied(),
            "__c_660" => self.vm.globals_i32.get(661usize).copied(),
            "__c_661" => self.vm.globals_i32.get(662usize).copied(),
            "__c_662" => self.vm.globals_i32.get(663usize).copied(),
            "__c_663" => self.vm.globals_i32.get(664usize).copied(),
            "__c_664" => self.vm.globals_i32.get(665usize).copied(),
            "__c_665" => self.vm.globals_i32.get(666usize).copied(),
            "__c_666" => self.vm.globals_i32.get(667usize).copied(),
            "__c_667" => self.vm.globals_i32.get(668usize).copied(),
            "__c_668" => self.vm.globals_i32.get(669usize).copied(),
            "__c_669" => self.vm.globals_i32.get(670usize).copied(),
            "__c_670" => self.vm.globals_i32.get(671usize).copied(),
            "__c_671" => self.vm.globals_i32.get(672usize).copied(),
            "__c_672" => self.vm.globals_i32.get(673usize).copied(),
            "__c_673" => self.vm.globals_i32.get(674usize).copied(),
            "__c_674" => self.vm.globals_i32.get(675usize).copied(),
            "__c_675" => self.vm.globals_i32.get(676usize).copied(),
            "__c_676" => self.vm.globals_i32.get(677usize).copied(),
            "__c_677" => self.vm.globals_i32.get(678usize).copied(),
            "__c_678" => self.vm.globals_i32.get(679usize).copied(),
            "__c_679" => self.vm.globals_i32.get(680usize).copied(),
            "__c_680" => self.vm.globals_i32.get(681usize).copied(),
            "__c_681" => self.vm.globals_i32.get(682usize).copied(),
            "__c_682" => self.vm.globals_i32.get(683usize).copied(),
            "__c_683" => self.vm.globals_i32.get(684usize).copied(),
            "__c_684" => self.vm.globals_i32.get(685usize).copied(),
            "__c_685" => self.vm.globals_i32.get(686usize).copied(),
            "__c_686" => self.vm.globals_i32.get(687usize).copied(),
            "__c_687" => self.vm.globals_i32.get(688usize).copied(),
            "__c_688" => self.vm.globals_i32.get(689usize).copied(),
            "__c_689" => self.vm.globals_i32.get(690usize).copied(),
            "__c_690" => self.vm.globals_i32.get(691usize).copied(),
            "__c_691" => self.vm.globals_i32.get(692usize).copied(),
            "__c_692" => self.vm.globals_i32.get(693usize).copied(),
            "__c_693" => self.vm.globals_i32.get(694usize).copied(),
            "__c_694" => self.vm.globals_i32.get(695usize).copied(),
            "__c_695" => self.vm.globals_i32.get(696usize).copied(),
            "__c_696" => self.vm.globals_i32.get(697usize).copied(),
            "__c_697" => self.vm.globals_i32.get(698usize).copied(),
            "__c_698" => self.vm.globals_i32.get(699usize).copied(),
            "__c_699" => self.vm.globals_i32.get(700usize).copied(),
            "__c_700" => self.vm.globals_i32.get(701usize).copied(),
            "__c_701" => self.vm.globals_i32.get(702usize).copied(),
            "__c_702" => self.vm.globals_i32.get(703usize).copied(),
            "__c_703" => self.vm.globals_i32.get(704usize).copied(),
            "__c_704" => self.vm.globals_i32.get(705usize).copied(),
            "__c_705" => self.vm.globals_i32.get(706usize).copied(),
            "__c_706" => self.vm.globals_i32.get(707usize).copied(),
            "__c_707" => self.vm.globals_i32.get(708usize).copied(),
            "__c_708" => self.vm.globals_i32.get(709usize).copied(),
            "__c_709" => self.vm.globals_i32.get(710usize).copied(),
            "__c_710" => self.vm.globals_i32.get(711usize).copied(),
            "__c_711" => self.vm.globals_i32.get(712usize).copied(),
            "__c_712" => self.vm.globals_i32.get(713usize).copied(),
            "__c_713" => self.vm.globals_i32.get(714usize).copied(),
            "__c_714" => self.vm.globals_i32.get(715usize).copied(),
            "__c_715" => self.vm.globals_i32.get(716usize).copied(),
            "__c_716" => self.vm.globals_i32.get(717usize).copied(),
            "__c_717" => self.vm.globals_i32.get(718usize).copied(),
            "__c_718" => self.vm.globals_i32.get(719usize).copied(),
            "__c_719" => self.vm.globals_i32.get(720usize).copied(),
            "__c_720" => self.vm.globals_i32.get(721usize).copied(),
            "__c_721" => self.vm.globals_i32.get(722usize).copied(),
            "__c_722" => self.vm.globals_i32.get(723usize).copied(),
            "__c_723" => self.vm.globals_i32.get(724usize).copied(),
            "__c_724" => self.vm.globals_i32.get(725usize).copied(),
            "__c_725" => self.vm.globals_i32.get(726usize).copied(),
            "__c_726" => self.vm.globals_i32.get(727usize).copied(),
            "__c_727" => self.vm.globals_i32.get(728usize).copied(),
            "__c_728" => self.vm.globals_i32.get(729usize).copied(),
            "__c_729" => self.vm.globals_i32.get(730usize).copied(),
            "__c_730" => self.vm.globals_i32.get(731usize).copied(),
            "__c_731" => self.vm.globals_i32.get(732usize).copied(),
            "__c_732" => self.vm.globals_i32.get(733usize).copied(),
            "__c_733" => self.vm.globals_i32.get(734usize).copied(),
            "__c_734" => self.vm.globals_i32.get(735usize).copied(),
            "__c_735" => self.vm.globals_i32.get(736usize).copied(),
            "__c_736" => self.vm.globals_i32.get(737usize).copied(),
            "__c_737" => self.vm.globals_i32.get(738usize).copied(),
            "__c_738" => self.vm.globals_i32.get(739usize).copied(),
            "__c_739" => self.vm.globals_i32.get(740usize).copied(),
            "__c_740" => self.vm.globals_i32.get(741usize).copied(),
            "__c_741" => self.vm.globals_i32.get(742usize).copied(),
            "__c_742" => self.vm.globals_i32.get(743usize).copied(),
            "__c_743" => self.vm.globals_i32.get(744usize).copied(),
            "__c_744" => self.vm.globals_i32.get(745usize).copied(),
            "__c_745" => self.vm.globals_i32.get(746usize).copied(),
            "__c_746" => self.vm.globals_i32.get(747usize).copied(),
            "__c_747" => self.vm.globals_i32.get(748usize).copied(),
            "__c_748" => self.vm.globals_i32.get(749usize).copied(),
            "__c_749" => self.vm.globals_i32.get(750usize).copied(),
            "__c_750" => self.vm.globals_i32.get(751usize).copied(),
            "__c_751" => self.vm.globals_i32.get(752usize).copied(),
            "__c_752" => self.vm.globals_i32.get(753usize).copied(),
            "__c_753" => self.vm.globals_i32.get(754usize).copied(),
            "__c_754" => self.vm.globals_i32.get(755usize).copied(),
            "__c_755" => self.vm.globals_i32.get(756usize).copied(),
            "__c_756" => self.vm.globals_i32.get(757usize).copied(),
            "__c_757" => self.vm.globals_i32.get(758usize).copied(),
            "__c_758" => self.vm.globals_i32.get(759usize).copied(),
            "__c_759" => self.vm.globals_i32.get(760usize).copied(),
            "__c_760" => self.vm.globals_i32.get(761usize).copied(),
            "__c_761" => self.vm.globals_i32.get(762usize).copied(),
            "__c_762" => self.vm.globals_i32.get(763usize).copied(),
            "__c_763" => self.vm.globals_i32.get(764usize).copied(),
            "__c_764" => self.vm.globals_i32.get(765usize).copied(),
            "__c_765" => self.vm.globals_i32.get(766usize).copied(),
            "__c_766" => self.vm.globals_i32.get(767usize).copied(),
            "__c_767" => self.vm.globals_i32.get(768usize).copied(),
            "__c_768" => self.vm.globals_i32.get(769usize).copied(),
            "__c_769" => self.vm.globals_i32.get(770usize).copied(),
            "__c_770" => self.vm.globals_i32.get(771usize).copied(),
            "__c_771" => self.vm.globals_i32.get(772usize).copied(),
            "__c_772" => self.vm.globals_i32.get(773usize).copied(),
            "__c_773" => self.vm.globals_i32.get(774usize).copied(),
            "__c_774" => self.vm.globals_i32.get(775usize).copied(),
            "__c_775" => self.vm.globals_i32.get(776usize).copied(),
            "__c_776" => self.vm.globals_i32.get(777usize).copied(),
            "__c_777" => self.vm.globals_i32.get(778usize).copied(),
            "__c_778" => self.vm.globals_i32.get(779usize).copied(),
            "__c_779" => self.vm.globals_i32.get(780usize).copied(),
            "__c_780" => self.vm.globals_i32.get(781usize).copied(),
            "__c_781" => self.vm.globals_i32.get(782usize).copied(),
            "__c_782" => self.vm.globals_i32.get(783usize).copied(),
            "__c_783" => self.vm.globals_i32.get(784usize).copied(),
            "__c_784" => self.vm.globals_i32.get(785usize).copied(),
            "__c_785" => self.vm.globals_i32.get(786usize).copied(),
            "__c_786" => self.vm.globals_i32.get(787usize).copied(),
            "__c_787" => self.vm.globals_i32.get(788usize).copied(),
            "__c_788" => self.vm.globals_i32.get(789usize).copied(),
            "__c_789" => self.vm.globals_i32.get(790usize).copied(),
            "__c_790" => self.vm.globals_i32.get(791usize).copied(),
            "__c_791" => self.vm.globals_i32.get(792usize).copied(),
            "__c_792" => self.vm.globals_i32.get(793usize).copied(),
            "__c_793" => self.vm.globals_i32.get(794usize).copied(),
            "__c_794" => self.vm.globals_i32.get(795usize).copied(),
            "__c_795" => self.vm.globals_i32.get(796usize).copied(),
            "__c_796" => self.vm.globals_i32.get(797usize).copied(),
            "__c_797" => self.vm.globals_i32.get(798usize).copied(),
            "__c_798" => self.vm.globals_i32.get(799usize).copied(),
            "__c_799" => self.vm.globals_i32.get(800usize).copied(),
            "__c_800" => self.vm.globals_i32.get(801usize).copied(),
            "__c_801" => self.vm.globals_i32.get(802usize).copied(),
            "__c_802" => self.vm.globals_i32.get(803usize).copied(),
            "__c_803" => self.vm.globals_i32.get(804usize).copied(),
            "__c_804" => self.vm.globals_i32.get(805usize).copied(),
            "__c_805" => self.vm.globals_i32.get(806usize).copied(),
            "__c_806" => self.vm.globals_i32.get(807usize).copied(),
            "__c_807" => self.vm.globals_i32.get(808usize).copied(),
            "__c_808" => self.vm.globals_i32.get(809usize).copied(),
            "__c_809" => self.vm.globals_i32.get(810usize).copied(),
            "__c_810" => self.vm.globals_i32.get(811usize).copied(),
            "__c_811" => self.vm.globals_i32.get(812usize).copied(),
            "__c_812" => self.vm.globals_i32.get(813usize).copied(),
            "__c_813" => self.vm.globals_i32.get(814usize).copied(),
            "__c_814" => self.vm.globals_i32.get(815usize).copied(),
            "__c_815" => self.vm.globals_i32.get(816usize).copied(),
            "__c_816" => self.vm.globals_i32.get(817usize).copied(),
            "__c_817" => self.vm.globals_i32.get(818usize).copied(),
            "__c_818" => self.vm.globals_i32.get(819usize).copied(),
            "__c_819" => self.vm.globals_i32.get(820usize).copied(),
            "__c_820" => self.vm.globals_i32.get(821usize).copied(),
            "__c_821" => self.vm.globals_i32.get(822usize).copied(),
            "__c_822" => self.vm.globals_i32.get(823usize).copied(),
            "__c_823" => self.vm.globals_i32.get(824usize).copied(),
            "__c_824" => self.vm.globals_i32.get(825usize).copied(),
            "__c_825" => self.vm.globals_i32.get(826usize).copied(),
            "__c_826" => self.vm.globals_i32.get(827usize).copied(),
            "__c_827" => self.vm.globals_i32.get(828usize).copied(),
            "__c_828" => self.vm.globals_i32.get(829usize).copied(),
            "__c_829" => self.vm.globals_i32.get(830usize).copied(),
            "__c_830" => self.vm.globals_i32.get(831usize).copied(),
            "__c_831" => self.vm.globals_i32.get(832usize).copied(),
            "__c_832" => self.vm.globals_i32.get(833usize).copied(),
            "__c_833" => self.vm.globals_i32.get(834usize).copied(),
            "__c_834" => self.vm.globals_i32.get(835usize).copied(),
            "__c_835" => self.vm.globals_i32.get(836usize).copied(),
            "__c_836" => self.vm.globals_i32.get(837usize).copied(),
            "__c_837" => self.vm.globals_i32.get(838usize).copied(),
            "__c_838" => self.vm.globals_i32.get(839usize).copied(),
            "__c_839" => self.vm.globals_i32.get(840usize).copied(),
            "__c_840" => self.vm.globals_i32.get(841usize).copied(),
            "__c_841" => self.vm.globals_i32.get(842usize).copied(),
            "__c_842" => self.vm.globals_i32.get(843usize).copied(),
            "__c_843" => self.vm.globals_i32.get(844usize).copied(),
            "__c_844" => self.vm.globals_i32.get(845usize).copied(),
            "__c_845" => self.vm.globals_i32.get(846usize).copied(),
            "__c_846" => self.vm.globals_i32.get(847usize).copied(),
            "__c_847" => self.vm.globals_i32.get(848usize).copied(),
            "__c_848" => self.vm.globals_i32.get(849usize).copied(),
            "__c_849" => self.vm.globals_i32.get(850usize).copied(),
            "__c_850" => self.vm.globals_i32.get(851usize).copied(),
            "__c_851" => self.vm.globals_i32.get(852usize).copied(),
            "__c_852" => self.vm.globals_i32.get(853usize).copied(),
            "__c_853" => self.vm.globals_i32.get(854usize).copied(),
            "__c_854" => self.vm.globals_i32.get(855usize).copied(),
            "__c_855" => self.vm.globals_i32.get(856usize).copied(),
            "__c_856" => self.vm.globals_i32.get(857usize).copied(),
            "__c_857" => self.vm.globals_i32.get(858usize).copied(),
            "__c_858" => self.vm.globals_i32.get(859usize).copied(),
            "__c_859" => self.vm.globals_i32.get(860usize).copied(),
            "__c_860" => self.vm.globals_i32.get(861usize).copied(),
            "__c_861" => self.vm.globals_i32.get(862usize).copied(),
            "__c_862" => self.vm.globals_i32.get(863usize).copied(),
            "__c_863" => self.vm.globals_i32.get(864usize).copied(),
            "__c_864" => self.vm.globals_i32.get(865usize).copied(),
            "__c_865" => self.vm.globals_i32.get(866usize).copied(),
            "__c_866" => self.vm.globals_i32.get(867usize).copied(),
            "__c_867" => self.vm.globals_i32.get(868usize).copied(),
            "__c_868" => self.vm.globals_i32.get(869usize).copied(),
            "__c_869" => self.vm.globals_i32.get(870usize).copied(),
            "__c_870" => self.vm.globals_i32.get(871usize).copied(),
            "__c_871" => self.vm.globals_i32.get(872usize).copied(),
            "__c_872" => self.vm.globals_i32.get(873usize).copied(),
            "__c_873" => self.vm.globals_i32.get(874usize).copied(),
            "__c_874" => self.vm.globals_i32.get(875usize).copied(),
            "__c_875" => self.vm.globals_i32.get(876usize).copied(),
            "__c_876" => self.vm.globals_i32.get(877usize).copied(),
            "__c_877" => self.vm.globals_i32.get(878usize).copied(),
            "__c_878" => self.vm.globals_i32.get(879usize).copied(),
            "__c_879" => self.vm.globals_i32.get(880usize).copied(),
            "__c_880" => self.vm.globals_i32.get(881usize).copied(),
            "__c_881" => self.vm.globals_i32.get(882usize).copied(),
            "__c_882" => self.vm.globals_i32.get(883usize).copied(),
            "__c_883" => self.vm.globals_i32.get(884usize).copied(),
            "__c_884" => self.vm.globals_i32.get(885usize).copied(),
            "__c_885" => self.vm.globals_i32.get(886usize).copied(),
            "__c_886" => self.vm.globals_i32.get(887usize).copied(),
            "__c_887" => self.vm.globals_i32.get(888usize).copied(),
            "__c_888" => self.vm.globals_i32.get(889usize).copied(),
            "__c_889" => self.vm.globals_i32.get(890usize).copied(),
            "__c_890" => self.vm.globals_i32.get(891usize).copied(),
            "__c_891" => self.vm.globals_i32.get(892usize).copied(),
            "__c_892" => self.vm.globals_i32.get(893usize).copied(),
            "__c_893" => self.vm.globals_i32.get(894usize).copied(),
            "__c_894" => self.vm.globals_i32.get(895usize).copied(),
            "__c_895" => self.vm.globals_i32.get(896usize).copied(),
            "__c_896" => self.vm.globals_i32.get(897usize).copied(),
            "__c_897" => self.vm.globals_i32.get(898usize).copied(),
            "__c_898" => self.vm.globals_i32.get(899usize).copied(),
            "__c_899" => self.vm.globals_i32.get(900usize).copied(),
            "__c_900" => self.vm.globals_i32.get(901usize).copied(),
            "__c_901" => self.vm.globals_i32.get(902usize).copied(),
            "__c_902" => self.vm.globals_i32.get(903usize).copied(),
            "__c_903" => self.vm.globals_i32.get(904usize).copied(),
            "__c_904" => self.vm.globals_i32.get(905usize).copied(),
            "__c_905" => self.vm.globals_i32.get(906usize).copied(),
            "__c_906" => self.vm.globals_i32.get(907usize).copied(),
            "__c_907" => self.vm.globals_i32.get(908usize).copied(),
            "__c_908" => self.vm.globals_i32.get(909usize).copied(),
            "__c_909" => self.vm.globals_i32.get(910usize).copied(),
            "__c_910" => self.vm.globals_i32.get(911usize).copied(),
            "__c_911" => self.vm.globals_i32.get(912usize).copied(),
            "__c_912" => self.vm.globals_i32.get(913usize).copied(),
            "__c_913" => self.vm.globals_i32.get(914usize).copied(),
            "__c_914" => self.vm.globals_i32.get(915usize).copied(),
            "__c_915" => self.vm.globals_i32.get(916usize).copied(),
            "__c_916" => self.vm.globals_i32.get(917usize).copied(),
            "__c_917" => self.vm.globals_i32.get(918usize).copied(),
            "__c_918" => self.vm.globals_i32.get(919usize).copied(),
            "__c_919" => self.vm.globals_i32.get(920usize).copied(),
            "__c_920" => self.vm.globals_i32.get(921usize).copied(),
            "__c_921" => self.vm.globals_i32.get(922usize).copied(),
            "__c_922" => self.vm.globals_i32.get(923usize).copied(),
            "__c_923" => self.vm.globals_i32.get(924usize).copied(),
            "__c_924" => self.vm.globals_i32.get(925usize).copied(),
            "__c_925" => self.vm.globals_i32.get(926usize).copied(),
            "__c_926" => self.vm.globals_i32.get(927usize).copied(),
            "__c_927" => self.vm.globals_i32.get(928usize).copied(),
            "__c_928" => self.vm.globals_i32.get(929usize).copied(),
            "__c_929" => self.vm.globals_i32.get(930usize).copied(),
            "__c_930" => self.vm.globals_i32.get(931usize).copied(),
            "__c_931" => self.vm.globals_i32.get(932usize).copied(),
            "__c_932" => self.vm.globals_i32.get(933usize).copied(),
            "__c_933" => self.vm.globals_i32.get(934usize).copied(),
            "__c_934" => self.vm.globals_i32.get(935usize).copied(),
            "__c_935" => self.vm.globals_i32.get(936usize).copied(),
            "__c_936" => self.vm.globals_i32.get(937usize).copied(),
            "__c_937" => self.vm.globals_i32.get(938usize).copied(),
            "__c_938" => self.vm.globals_i32.get(939usize).copied(),
            "__c_939" => self.vm.globals_i32.get(940usize).copied(),
            "__c_940" => self.vm.globals_i32.get(941usize).copied(),
            "__c_941" => self.vm.globals_i32.get(942usize).copied(),
            "__c_942" => self.vm.globals_i32.get(943usize).copied(),
            "__c_943" => self.vm.globals_i32.get(944usize).copied(),
            "__c_944" => self.vm.globals_i32.get(945usize).copied(),
            "__c_945" => self.vm.globals_i32.get(946usize).copied(),
            "__c_946" => self.vm.globals_i32.get(947usize).copied(),
            "__c_947" => self.vm.globals_i32.get(948usize).copied(),
            "__c_948" => self.vm.globals_i32.get(949usize).copied(),
            "__c_949" => self.vm.globals_i32.get(950usize).copied(),
            "__c_950" => self.vm.globals_i32.get(951usize).copied(),
            "__c_951" => self.vm.globals_i32.get(952usize).copied(),
            "__c_952" => self.vm.globals_i32.get(953usize).copied(),
            "__c_953" => self.vm.globals_i32.get(954usize).copied(),
            "__c_954" => self.vm.globals_i32.get(955usize).copied(),
            "__c_955" => self.vm.globals_i32.get(956usize).copied(),
            "__c_956" => self.vm.globals_i32.get(957usize).copied(),
            "__c_957" => self.vm.globals_i32.get(958usize).copied(),
            "__c_958" => self.vm.globals_i32.get(959usize).copied(),
            "__c_959" => self.vm.globals_i32.get(960usize).copied(),
            "__c_960" => self.vm.globals_i32.get(961usize).copied(),
            "__c_961" => self.vm.globals_i32.get(962usize).copied(),
            "__c_962" => self.vm.globals_i32.get(963usize).copied(),
            "__c_963" => self.vm.globals_i32.get(964usize).copied(),
            "__c_964" => self.vm.globals_i32.get(965usize).copied(),
            "__c_965" => self.vm.globals_i32.get(966usize).copied(),
            "__c_966" => self.vm.globals_i32.get(967usize).copied(),
            "__c_967" => self.vm.globals_i32.get(968usize).copied(),
            "__c_968" => self.vm.globals_i32.get(969usize).copied(),
            "__c_969" => self.vm.globals_i32.get(970usize).copied(),
            "__c_970" => self.vm.globals_i32.get(971usize).copied(),
            "__c_971" => self.vm.globals_i32.get(972usize).copied(),
            "__c_972" => self.vm.globals_i32.get(973usize).copied(),
            "__c_973" => self.vm.globals_i32.get(974usize).copied(),
            "__c_974" => self.vm.globals_i32.get(975usize).copied(),
            "__c_975" => self.vm.globals_i32.get(976usize).copied(),
            "__c_976" => self.vm.globals_i32.get(977usize).copied(),
            "__c_977" => self.vm.globals_i32.get(978usize).copied(),
            "__c_978" => self.vm.globals_i32.get(979usize).copied(),
            "__c_979" => self.vm.globals_i32.get(980usize).copied(),
            "__c_980" => self.vm.globals_i32.get(981usize).copied(),
            "__c_981" => self.vm.globals_i32.get(982usize).copied(),
            "__c_982" => self.vm.globals_i32.get(983usize).copied(),
            "__c_983" => self.vm.globals_i32.get(984usize).copied(),
            "__c_984" => self.vm.globals_i32.get(985usize).copied(),
            "__c_985" => self.vm.globals_i32.get(986usize).copied(),
            "__c_986" => self.vm.globals_i32.get(987usize).copied(),
            "__c_987" => self.vm.globals_i32.get(988usize).copied(),
            "__c_988" => self.vm.globals_i32.get(989usize).copied(),
            "__c_989" => self.vm.globals_i32.get(990usize).copied(),
            "__c_990" => self.vm.globals_i32.get(991usize).copied(),
            "__c_991" => self.vm.globals_i32.get(992usize).copied(),
            "__c_992" => self.vm.globals_i32.get(993usize).copied(),
            "__c_993" => self.vm.globals_i32.get(994usize).copied(),
            "__c_994" => self.vm.globals_i32.get(995usize).copied(),
            "__c_995" => self.vm.globals_i32.get(996usize).copied(),
            "__c_996" => self.vm.globals_i32.get(997usize).copied(),
            "__c_997" => self.vm.globals_i32.get(998usize).copied(),
            "__c_998" => self.vm.globals_i32.get(999usize).copied(),
            "__c_999" => self.vm.globals_i32.get(1000usize).copied(),
            "__c_1000" => self.vm.globals_i32.get(1001usize).copied(),
            "__c_1001" => self.vm.globals_i32.get(1002usize).copied(),
            "__c_1002" => self.vm.globals_i32.get(1003usize).copied(),
            "__c_1003" => self.vm.globals_i32.get(1004usize).copied(),
            "__c_1004" => self.vm.globals_i32.get(1005usize).copied(),
            "__c_1005" => self.vm.globals_i32.get(1006usize).copied(),
            "__c_1006" => self.vm.globals_i32.get(1007usize).copied(),
            "__c_1007" => self.vm.globals_i32.get(1008usize).copied(),
            "__c_1008" => self.vm.globals_i32.get(1009usize).copied(),
            "__c_1009" => self.vm.globals_i32.get(1010usize).copied(),
            "__c_1010" => self.vm.globals_i32.get(1011usize).copied(),
            "__c_1011" => self.vm.globals_i32.get(1012usize).copied(),
            "__c_1012" => self.vm.globals_i32.get(1013usize).copied(),
            "__c_1013" => self.vm.globals_i32.get(1014usize).copied(),
            "__c_1014" => self.vm.globals_i32.get(1015usize).copied(),
            "__c_1015" => self.vm.globals_i32.get(1016usize).copied(),
            "__c_1016" => self.vm.globals_i32.get(1017usize).copied(),
            "__c_1017" => self.vm.globals_i32.get(1018usize).copied(),
            "__c_1018" => self.vm.globals_i32.get(1019usize).copied(),
            "__c_1019" => self.vm.globals_i32.get(1020usize).copied(),
            "__c_1020" => self.vm.globals_i32.get(1021usize).copied(),
            "__c_1021" => self.vm.globals_i32.get(1022usize).copied(),
            "__c_1022" => self.vm.globals_i32.get(1023usize).copied(),
            "__c_1023" => self.vm.globals_i32.get(1024usize).copied(),
            "__c_1024" => self.vm.globals_i32.get(1025usize).copied(),
            "__c_1025" => self.vm.globals_i32.get(1026usize).copied(),
            "__c_1026" => self.vm.globals_i32.get(1027usize).copied(),
            "__c_1027" => self.vm.globals_i32.get(1028usize).copied(),
            "__c_1028" => self.vm.globals_i32.get(1029usize).copied(),
            "__c_1029" => self.vm.globals_i32.get(1030usize).copied(),
            "__c_1030" => self.vm.globals_i32.get(1031usize).copied(),
            "__c_1031" => self.vm.globals_i32.get(1032usize).copied(),
            "__c_1032" => self.vm.globals_i32.get(1033usize).copied(),
            "__c_1033" => self.vm.globals_i32.get(1034usize).copied(),
            "__c_1034" => self.vm.globals_i32.get(1035usize).copied(),
            "__c_1035" => self.vm.globals_i32.get(1036usize).copied(),
            "__c_1036" => self.vm.globals_i32.get(1037usize).copied(),
            "__c_1037" => self.vm.globals_i32.get(1038usize).copied(),
            "__c_1038" => self.vm.globals_i32.get(1039usize).copied(),
            "__c_1039" => self.vm.globals_i32.get(1040usize).copied(),
            "__c_1040" => self.vm.globals_i32.get(1041usize).copied(),
            "__c_1041" => self.vm.globals_i32.get(1042usize).copied(),
            "__c_1042" => self.vm.globals_i32.get(1043usize).copied(),
            "__c_1043" => self.vm.globals_i32.get(1044usize).copied(),
            "__c_1044" => self.vm.globals_i32.get(1045usize).copied(),
            "__c_1045" => self.vm.globals_i32.get(1046usize).copied(),
            "__c_1046" => self.vm.globals_i32.get(1047usize).copied(),
            "__c_1047" => self.vm.globals_i32.get(1048usize).copied(),
            "__c_1048" => self.vm.globals_i32.get(1049usize).copied(),
            "__c_1049" => self.vm.globals_i32.get(1050usize).copied(),
            "__c_1050" => self.vm.globals_i32.get(1051usize).copied(),
            "__c_1051" => self.vm.globals_i32.get(1052usize).copied(),
            "__c_1052" => self.vm.globals_i32.get(1053usize).copied(),
            "__c_1053" => self.vm.globals_i32.get(1054usize).copied(),
            "__c_1054" => self.vm.globals_i32.get(1055usize).copied(),
            "__c_1055" => self.vm.globals_i32.get(1056usize).copied(),
            "__c_1056" => self.vm.globals_i32.get(1057usize).copied(),
            "__c_1057" => self.vm.globals_i32.get(1058usize).copied(),
            "__c_1058" => self.vm.globals_i32.get(1059usize).copied(),
            "__c_1059" => self.vm.globals_i32.get(1060usize).copied(),
            "__c_1060" => self.vm.globals_i32.get(1061usize).copied(),
            "__c_1061" => self.vm.globals_i32.get(1062usize).copied(),
            "__c_1062" => self.vm.globals_i32.get(1063usize).copied(),
            "__c_1063" => self.vm.globals_i32.get(1064usize).copied(),
            "__c_1064" => self.vm.globals_i32.get(1065usize).copied(),
            "__c_1065" => self.vm.globals_i32.get(1066usize).copied(),
            "__c_1066" => self.vm.globals_i32.get(1067usize).copied(),
            "__c_1067" => self.vm.globals_i32.get(1068usize).copied(),
            "__c_1068" => self.vm.globals_i32.get(1069usize).copied(),
            "__c_1069" => self.vm.globals_i32.get(1070usize).copied(),
            "__c_1070" => self.vm.globals_i32.get(1071usize).copied(),
            "__c_1071" => self.vm.globals_i32.get(1072usize).copied(),
            "__c_1072" => self.vm.globals_i32.get(1073usize).copied(),
            "__c_1073" => self.vm.globals_i32.get(1074usize).copied(),
            "__c_1074" => self.vm.globals_i32.get(1075usize).copied(),
            "__c_1075" => self.vm.globals_i32.get(1076usize).copied(),
            "__c_1076" => self.vm.globals_i32.get(1077usize).copied(),
            "__c_1077" => self.vm.globals_i32.get(1078usize).copied(),
            "__c_1078" => self.vm.globals_i32.get(1079usize).copied(),
            "__c_1079" => self.vm.globals_i32.get(1080usize).copied(),
            "__c_1080" => self.vm.globals_i32.get(1081usize).copied(),
            "__c_1081" => self.vm.globals_i32.get(1082usize).copied(),
            "__c_1082" => self.vm.globals_i32.get(1083usize).copied(),
            "__c_1083" => self.vm.globals_i32.get(1084usize).copied(),
            "__c_1084" => self.vm.globals_i32.get(1085usize).copied(),
            "__c_1085" => self.vm.globals_i32.get(1086usize).copied(),
            "__c_1086" => self.vm.globals_i32.get(1087usize).copied(),
            "__c_1087" => self.vm.globals_i32.get(1088usize).copied(),
            "__c_1088" => self.vm.globals_i32.get(1089usize).copied(),
            "__c_1089" => self.vm.globals_i32.get(1090usize).copied(),
            "__c_1090" => self.vm.globals_i32.get(1091usize).copied(),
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

pub mod desc_1 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize];
const FN_0_CALLEES: &[usize] = &[156usize];
const FN_1_CALLEES: &[usize] = &[0usize, 156usize];
const FN_2_CALLEES: &[usize] = &[0usize, 156usize];
const FN_3_CALLEES: &[usize] = &[0usize, 156usize];
const FN_4_CALLEES: &[usize] = &[0usize, 156usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 156usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 156usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 156usize];
const FN_12_CALLEES: &[usize] = &[0usize, 137usize];
const FN_13_CALLEES: &[usize] = &[0usize, 137usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 156usize];
const FN_19_CALLEES: &[usize] = &[0usize, 156usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 156usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 137usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 156usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 156usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 156usize];
const FN_29_CALLEES: &[usize] = &[0usize, 156usize];
const FN_30_CALLEES: &[usize] = &[0usize, 156usize];
const FN_31_CALLEES: &[usize] = &[0usize, 156usize];
const FN_32_CALLEES: &[usize] = &[0usize, 156usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 138usize, 0usize, 156usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 138usize, 1usize, 156usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 156usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 156usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 138usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 138usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 139usize];
const FN_40_CALLEES: &[usize] = &[0usize, 139usize];
const FN_41_CALLEES: &[usize] = &[0usize, 139usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 138usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 138usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 137usize, 156usize, 2usize, 157usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 140usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 156usize];
const FN_58_CALLEES: &[usize] = &[0usize, 156usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 156usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 156usize];
const FN_64_CALLEES: &[usize] = &[0usize, 156usize];
const FN_65_CALLEES: &[usize] = &[0usize, 156usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 156usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 156usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 156usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 156usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_73_CALLEES: &[usize] = &[0usize, 141usize];
const FN_74_CALLEES: &[usize] = &[0usize, 141usize];
const FN_75_CALLEES: &[usize] = &[0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_81_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_82_GLOBALS: &[usize] = &[15usize];
const FN_82_CALLEES: &[usize] = &[0usize, 45usize];
const FN_83_GLOBALS: &[usize] = &[8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_84_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 141usize, 156usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 141usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 141usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 156usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 156usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 156usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 141usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 141usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 156usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 156usize];
const FN_96_CALLEES: &[usize] = &[0usize, 156usize];
const FN_97_CALLEES: &[usize] = &[0usize, 156usize];
const FN_98_CALLEES: &[usize] = &[0usize, 156usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 138usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 141usize];
const FN_105_CALLEES: &[usize] = &[0usize, 27usize];
const FN_106_CALLEES: &[usize] = &[0usize, 51usize];
const FN_107_CALLEES: &[usize] = &[0usize, 52usize];
const FN_108_CALLEES: &[usize] = &[0usize, 53usize];
const FN_109_CALLEES: &[usize] = &[0usize, 54usize];
const FN_110_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 55usize];
const FN_112_CALLEES: &[usize] = &[0usize, 56usize];
const FN_113_CALLEES: &[usize] = &[0usize, 60usize];
const FN_114_CALLEES: &[usize] = &[0usize, 61usize];
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 16usize, 5usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 156usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 156usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 156usize, 16usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 156usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 156usize, 0usize, 137usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 17usize, 1usize, 8usize, 0usize, 0usize, 1usize, 158usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 159usize];
const FN_136_CALLEES: &[usize] = &[0usize, 142usize];
const FN_137_CALLEES: &[usize] = &[0usize, 142usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 156usize];
const FN_143_CALLEES: &[usize] = &[0usize, 156usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 16usize, 8usize, 1usize, 0usize, 158usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 16usize, 1usize, 2usize, 8usize, 1usize, 158usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 18usize, 16usize, 17usize, 0usize, 8usize, 0usize, 0usize, 158usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 17usize, 2usize, 16usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 156usize, 16usize, 18usize, 2usize, 1usize, 8usize, 0usize, 158usize, 34usize, 1usize, 138usize, 0usize, 0usize, 144usize, 17usize, 145usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 156usize];
const FN_155_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_CALLEES: &[usize] = &[0usize, 35usize];
const FN_161_CALLEES: &[usize] = &[0usize, 89usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_CALLEES: &[usize] = &[0usize, 91usize];
const FN_165_CALLEES: &[usize] = &[0usize, 156usize];
const FN_166_CALLEES: &[usize] = &[0usize, 156usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_170_CALLEES: &[usize] = &[0usize, 156usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 138usize, 139usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 146usize, 0usize, 138usize, 139usize, 53usize, 9usize, 20usize, 160usize, 147usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 158usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 158usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 19usize, 148usize, 1usize, 149usize, 150usize, 151usize, 0usize, 19usize, 17usize, 146usize, 139usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 19usize, 148usize, 156usize, 3usize, 152usize, 153usize, 150usize, 1usize, 0usize, 158usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 156usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 156usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 19usize, 56usize, 59usize, 60usize, 158usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 158usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 137usize, 54usize, 55usize, 156usize, 13usize, 3usize, 12usize, 8usize, 139usize, 1usize, 20usize, 2usize, 17usize, 158usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 19usize, 151usize, 139usize, 147usize, 2usize, 158usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 20usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 20usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 7usize, 1usize, 158usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 156usize, 20usize, 59usize, 13usize, 158usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 20usize, 59usize, 60usize, 61usize, 7usize, 158usize, 138usize, 160usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 156usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 1usize, 5usize, 69usize, 7usize, 158usize, 138usize, 160usize, 147usize, 151usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 19usize, 148usize, 149usize, 150usize, 151usize];
const FN_200_CALLEES: &[usize] = &[0usize, 156usize, 6usize, 154usize, 155usize, 7usize, 19usize, 5usize, 0usize, 158usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 7usize, 156usize];
const FN_204_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 20usize, 3usize, 1usize, 158usize, 2usize, 7usize, 156usize];
const FN_205_CALLEES: &[usize] = &[0usize, 156usize, 2usize, 0usize, 1usize, 13usize, 4usize, 20usize, 158usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_GLOBALS: &[usize] = &[24usize, 25usize, 26usize];
const FN_207_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_208_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 73usize, 2usize, 3usize, 75usize, 105usize, 158usize];
const FN_209_CALLEES: &[usize] = &[0usize, 160usize, 156usize];
const FN_210_CALLEES: &[usize] = &[0usize, 156usize, 144usize];
const FN_211_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 157usize, 3usize, 158usize, 74usize];
const FN_212_CALLEES: &[usize] = &[0usize];
const FN_213_CALLEES: &[usize] = &[0usize];
const FN_214_CALLEES: &[usize] = &[0usize];
const FN_215_CALLEES: &[usize] = &[0usize];
const FN_216_CALLEES: &[usize] = &[0usize];
const FN_217_CALLEES: &[usize] = &[0usize];
const FN_218_CALLEES: &[usize] = &[0usize, 152usize, 153usize, 149usize];
const FN_219_CALLEES: &[usize] = &[0usize, 59usize];
const FN_220_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 1usize, 20usize, 59usize];
const FN_221_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize, 1usize, 8usize];
const FN_222_GLOBALS: &[usize] = &[5usize];
const FN_222_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 156usize, 3usize, 2usize, 7usize, 4usize, 158usize];
const FN_223_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 3usize, 54usize, 2usize, 7usize, 4usize, 158usize];
const FN_224_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 7usize, 3usize, 8usize, 156usize, 158usize];
const FN_225_CALLEES: &[usize] = &[0usize, 20usize, 1usize, 13usize, 4usize, 158usize];
const FN_226_CALLEES: &[usize] = &[0usize, 84usize, 13usize, 2usize, 1usize, 3usize, 158usize, 1usize, 7usize, 158usize, 156usize];
const FN_227_CALLEES: &[usize] = &[0usize, 104usize];
const FN_228_CALLEES: &[usize] = &[0usize];
const FN_229_GLOBALS: &[usize] = &[5usize];
const FN_229_CALLEES: &[usize] = &[0usize, 63usize, 161usize, 64usize, 156usize, 82usize];
const FN_230_CALLEES: &[usize] = &[0usize, 161usize];
const FN_231_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 20usize, 59usize, 1usize, 81usize, 0usize, 0usize, 2usize];
const FN_232_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize, 3usize, 7usize];
const FN_233_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize];
const FN_234_CALLEES: &[usize] = &[0usize, 88usize, 156usize];
const FN_235_CALLEES: &[usize] = &[0usize, 88usize, 156usize];
const FN_236_CALLEES: &[usize] = &[0usize, 88usize, 156usize];
const FN_237_CALLEES: &[usize] = &[0usize, 88usize, 156usize];
const FN_238_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 156usize];
const FN_239_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 72usize];
const FN_240_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 13usize, 72usize];
const FN_241_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 6usize, 72usize];
const FN_242_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_243_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_244_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 156usize, 3usize, 158usize];
const FN_245_CALLEES: &[usize] = &[0usize, 156usize, 137usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 158usize, 98usize];
const FN_246_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 13usize, 0usize, 3usize, 158usize, 98usize];
const FN_247_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 137usize, 9usize, 4usize, 3usize];
const FN_248_CALLEES: &[usize] = &[0usize, 85usize, 101usize];
const FN_249_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 99usize, 159usize, 83usize];
const FN_250_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 137usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_251_CALLEES: &[usize] = &[0usize, 85usize, 104usize];
const FN_252_CALLEES: &[usize] = &[0usize, 88usize, 156usize, 100usize, 159usize, 0usize, 99usize, 83usize];
const FN_253_CALLEES: &[usize] = &[0usize, 156usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize];
const FN_256_CALLEES: &[usize] = &[0usize, 63usize];
const FN_257_CALLEES: &[usize] = &[0usize, 64usize, 156usize];
const FN_258_CALLEES: &[usize] = &[0usize, 20usize, 156usize];
const FN_259_CALLEES: &[usize] = &[0usize, 19usize, 156usize];
const FN_260_CALLEES: &[usize] = &[0usize, 13usize, 95usize, 3usize, 158usize];
const FN_261_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 157usize];
const FN_262_CALLEES: &[usize] = &[0usize, 1usize, 150usize];
const FN_263_CALLEES: &[usize] = &[0usize, 137usize];
const FN_264_CALLEES: &[usize] = &[0usize, 113usize, 13usize, 4usize, 3usize, 158usize];
const FN_265_CALLEES: &[usize] = &[0usize, 157usize];
const FN_266_CALLEES: &[usize] = &[0usize, 112usize];
const FN_267_GLOBALS: &[usize] = &[29usize, 30usize];
const FN_267_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_268_CALLEES: &[usize] = &[0usize, 156usize, 137usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 158usize, 1usize];
const FN_269_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 5usize, 7usize, 2usize, 114usize, 5usize, 158usize, 7usize];
const FN_270_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_271_CALLEES: &[usize] = &[0usize, 0usize];
const FN_272_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_273_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize];
const FN_274_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_275_CALLEES: &[usize] = &[0usize, 116usize, 13usize, 4usize, 3usize, 158usize];
const FN_276_GLOBALS: &[usize] = &[27usize];
const FN_276_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 113usize];
const FN_277_GLOBALS: &[usize] = &[29usize, 30usize];
const FN_277_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_278_CALLEES: &[usize] = &[0usize, 1usize, 152usize, 153usize, 149usize];
const FN_279_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize];
const FN_280_CALLEES: &[usize] = &[0usize, 112usize, 13usize, 156usize, 3usize, 157usize, 158usize];
const FN_281_CALLEES: &[usize] = &[0usize, 156usize, 120usize];
const FN_282_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 157usize];
const FN_283_CALLEES: &[usize] = &[0usize, 59usize];
const FN_284_CALLEES: &[usize] = &[0usize, 59usize];
const FN_285_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_286_CALLEES: &[usize] = &[0usize, 2usize, 7usize, 156usize];
const FN_287_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize, 1usize, 149usize, 6usize, 112usize, 108usize];
const FN_288_CALLEES: &[usize] = &[0usize, 156usize, 154usize, 120usize, 0usize, 157usize, 4usize, 13usize, 3usize, 158usize];
const FN_289_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_290_GLOBALS: &[usize] = &[27usize, 32usize];
const FN_290_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_291_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_292_CALLEES: &[usize] = &[0usize, 3usize, 77usize];
const FN_293_GLOBALS: &[usize] = &[27usize];
const FN_293_CALLEES: &[usize] = &[0usize, 59usize, 80usize];
const FN_294_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 157usize, 154usize, 120usize, 71usize, 113usize];
const FN_295_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 129usize];
const FN_296_CALLEES: &[usize] = &[0usize, 125usize, 156usize, 0usize, 59usize];
const FN_297_GLOBALS: &[usize] = &[27usize];
const FN_297_CALLEES: &[usize] = &[0usize, 59usize];
const FN_298_GLOBALS: &[usize] = &[27usize];
const FN_298_CALLEES: &[usize] = &[0usize, 59usize, 156usize, 0usize, 157usize];
const FN_299_CALLEES: &[usize] = &[0usize, 3usize, 78usize];
const FN_300_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_301_GLOBALS: &[usize] = &[27usize];
const FN_301_CALLEES: &[usize] = &[0usize, 59usize, 79usize];
const FN_302_GLOBALS: &[usize] = &[27usize];
const FN_302_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 2usize, 0usize, 106usize, 61usize, 107usize];
const FN_303_CALLEES: &[usize] = &[0usize, 6usize, 156usize, 160usize];
const FN_304_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_305_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_306_CALLEES: &[usize] = &[0usize, 4usize, 156usize, 157usize, 7usize, 71usize, 4usize, 2usize, 4usize, 2usize, 158usize];
const FN_307_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 156usize, 3usize, 158usize];
const FN_308_GLOBALS: &[usize] = &[27usize];
const FN_308_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 120usize, 154usize, 61usize, 13usize, 3usize, 158usize];
const FN_309_GLOBALS: &[usize] = &[28usize];
const FN_309_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_310_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 156usize, 157usize, 3usize, 158usize];
const FN_311_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 157usize];
const FN_312_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 111usize];
const FN_313_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_314_CALLEES: &[usize] = &[0usize, 3usize, 2usize, 156usize, 63usize, 87usize, 160usize, 120usize, 64usize, 122usize, 0usize];
const FN_315_CALLEES: &[usize] = &[0usize, 156usize, 120usize, 0usize, 157usize, 120usize, 71usize];
const FN_316_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 72usize, 157usize, 158usize, 120usize, 0usize, 4usize, 120usize];
const FN_317_GLOBALS: &[usize] = &[27usize];
const FN_317_CALLEES: &[usize] = &[0usize, 117usize, 156usize, 13usize, 0usize, 59usize, 3usize, 116usize, 0usize, 149usize, 4usize, 3usize, 7usize, 4usize, 1usize, 158usize];
const FN_318_CALLEES: &[usize] = &[0usize, 121usize, 150usize, 156usize, 2usize];
const FN_319_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 4usize, 158usize, 120usize, 0usize, 157usize, 154usize, 120usize, 71usize];
const FN_320_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 1usize, 4usize, 158usize, 120usize, 0usize, 157usize, 120usize, 71usize, 154usize, 14usize];
const FN_321_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 0usize];
const FN_322_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_323_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 13usize, 72usize, 3usize, 158usize];
const FN_324_CALLEES: &[usize] = &[0usize, 113usize, 121usize, 149usize, 156usize, 0usize, 157usize, 72usize, 0usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 157usize, 156usize, 71usize, 13usize, 3usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_326_GLOBALS: &[usize] = &[28usize];
const FN_326_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 156usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_327_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 124usize, 71usize, 113usize, 121usize, 149usize, 138usize, 2usize, 133usize, 125usize, 0usize, 59usize];
const FN_328_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 114usize, 3usize, 124usize, 113usize, 15usize, 149usize];
const FN_329_CALLEES: &[usize] = &[0usize, 156usize, 6usize];
const FN_330_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 7usize];
const FN_331_GLOBALS: &[usize] = &[27usize, 34usize, 29usize];
const FN_331_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 77usize, 71usize, 0usize, 149usize, 4usize, 61usize, 78usize, 113usize, 1usize, 5usize, 2usize, 158usize];
const FN_332_CALLEES: &[usize] = &[0usize, 145usize, 156usize, 0usize];
const FN_333_CALLEES: &[usize] = &[0usize, 10usize, 147usize];
const FN_334_GLOBALS: &[usize] = &[27usize, 34usize, 29usize];
const FN_334_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 77usize, 61usize, 78usize, 71usize, 113usize, 5usize, 2usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 72usize, 157usize, 158usize, 63usize, 87usize, 160usize, 120usize, 6usize, 64usize, 154usize, 70usize];
const FN_336_CALLEES: &[usize] = &[0usize, 150usize, 156usize, 64usize, 120usize];
const FN_337_CALLEES: &[usize] = &[0usize, 130usize, 147usize];
const FN_338_CALLEES: &[usize] = &[0usize, 9usize, 147usize];
const FN_339_CALLEES: &[usize] = &[0usize, 87usize, 156usize, 160usize, 120usize, 6usize, 64usize, 154usize, 70usize];
const FN_340_CALLEES: &[usize] = &[0usize, 156usize, 64usize, 120usize];
const FN_341_CALLEES: &[usize] = &[0usize, 156usize, 102usize, 63usize, 7usize, 5usize, 158usize, 130usize];
const FN_342_CALLEES: &[usize] = &[0usize, 136usize, 127usize, 156usize, 63usize, 9usize];
const FN_343_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 0usize, 71usize, 113usize, 122usize, 149usize, 142usize, 118usize];
const FN_344_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 71usize, 113usize, 122usize, 149usize, 142usize, 118usize];
const FN_345_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 3usize, 71usize, 113usize, 122usize, 149usize, 119usize, 112usize];
const FN_346_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 71usize, 113usize, 11usize];
const FN_347_GLOBALS: &[usize] = &[27usize];
const FN_347_CALLEES: &[usize] = &[0usize, 117usize, 156usize, 13usize, 0usize, 59usize, 3usize, 116usize, 71usize, 113usize, 2usize, 149usize, 11usize, 4usize, 158usize];
const FN_348_GLOBALS: &[usize] = &[27usize];
const FN_348_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 61usize, 158usize];
const FN_349_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 121usize, 150usize, 0usize, 59usize, 132usize, 127usize, 140usize, 141usize, 114usize, 13usize, 149usize, 14usize];
const FN_350_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_351_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_352_GLOBALS: &[usize] = &[27usize];
const FN_352_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize, 61usize, 59usize, 0usize];
const FN_353_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize];
const FN_354_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 79usize, 156usize, 121usize, 150usize, 127usize, 140usize, 141usize, 128usize, 114usize, 2usize];
const FN_355_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 71usize, 137usize, 3usize, 158usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 124usize, 71usize, 113usize, 122usize, 149usize, 0usize, 137usize, 3usize, 158usize];
const FN_357_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 123usize, 113usize, 114usize, 72usize, 0usize, 71usize, 122usize, 149usize, 0usize, 157usize, 124usize, 137usize, 3usize, 158usize];
const FN_358_CALLEES: &[usize] = &[0usize, 128usize, 149usize, 156usize, 150usize, 139usize, 64usize, 120usize, 136usize, 2usize, 133usize, 132usize, 134usize, 0usize, 157usize, 6usize];
const FN_359_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 120usize, 126usize, 146usize, 150usize, 114usize, 15usize, 0usize];
const FN_360_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 120usize, 121usize, 149usize, 150usize, 0usize, 59usize, 114usize, 154usize, 126usize, 146usize, 2usize, 15usize, 0usize];
const FN_361_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 120usize, 0usize, 4usize, 154usize, 157usize, 116usize, 71usize, 122usize, 149usize, 127usize, 11usize, 121usize, 59usize, 132usize, 117usize, 2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 125usize, 156usize, 154usize, 120usize, 0usize, 157usize, 71usize, 2usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 144usize, 20usize, 4usize];
const FN_363_GLOBALS: &[usize] = &[25usize, 26usize];
const FN_363_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 5usize, 137usize, 0usize];
const FN_364_CALLEES: &[usize] = &[0usize, 1usize, 149usize];
const FN_365_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 3usize, 71usize, 113usize, 122usize, 149usize, 142usize, 149usize];
const FN_366_GLOBALS: &[usize] = &[24usize];
const FN_366_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 156usize, 5usize, 148usize, 0usize, 113usize, 1usize, 135usize];
const FN_367_CALLEES: &[usize] = &[0usize, 111usize, 153usize, 156usize, 154usize];
const FN_368_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 157usize, 71usize, 73usize, 136usize];
const FN_369_CALLEES: &[usize] = &[0usize, 109usize, 151usize];
const FN_370_CALLEES: &[usize] = &[0usize, 109usize, 151usize, 156usize, 76usize];
const FN_371_CALLEES: &[usize] = &[0usize, 153usize, 67usize, 108usize, 156usize, 154usize, 120usize];
const FN_372_CALLEES: &[usize] = &[0usize, 111usize, 154usize, 110usize, 156usize];
const FN_373_CALLEES: &[usize] = &[156usize];
const FN_395_CALLEES: &[usize] = &[156usize];
const FN_396_CALLEES: &[usize] = &[156usize];
const FN_399_CALLEES: &[usize] = &[156usize];
const FN_402_CALLEES: &[usize] = &[143usize];
const FN_404_CALLEES: &[usize] = &[156usize];
const FN_407_CALLEES: &[usize] = &[156usize];
const FN_416_CALLEES: &[usize] = &[156usize];
const FN_417_CALLEES: &[usize] = &[156usize];
const FN_420_CALLEES: &[usize] = &[156usize];
const FN_422_CALLEES: &[usize] = &[156usize];
const FN_423_CALLEES: &[usize] = &[156usize];
const FN_425_CALLEES: &[usize] = &[156usize];
const FN_426_CALLEES: &[usize] = &[156usize];
const FN_427_CALLEES: &[usize] = &[157usize];
const FN_429_CALLEES: &[usize] = &[156usize];
const FN_430_CALLEES: &[usize] = &[156usize];
const FN_432_CALLEES: &[usize] = &[156usize];
const FN_436_CALLEES: &[usize] = &[0usize, 156usize, 155usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_b817d5743d83, step: None, globals: &[], callees: FN_320_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_91042a9fd245, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_435afa3fa411, step: Some(ctb_wasm_sub_85899_99792_11::ChunkFns::f_435afa3fa411_step), globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_9bdb6ea79e7a, step: None, globals: &[], callees: FN_357_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_269ed3315896, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5b6ec500f6f8, step: None, globals: &[], callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_90e532a43c49, step: Some(ctb_wasm_sub_85899_99792_13::ChunkFns::f_90e532a43c49_step), globals: &[], callees: FN_360_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_7b0537c5e408, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_d415e1a0e1ef, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_0797209896bd, step: None, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_5854868cae17, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_3e8b403bacea, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_3e8b403bacea_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_ce275cd22a80, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_a62a7501dc4c, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_bff74eab5e9d, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_99b30a2f8023, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_7b5065e5ca9e, step: None, globals: &[], callees: FN_358_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_b91d5387f1ea, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_12070b02595d, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7ac76c637f62, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_601ad6c8a246, step: None, globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_3::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85900_45092_3::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_b96fbe172a93, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_32ab3a3df080, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_08eeae167496, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_08eeae167496_step), globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_332ff1f852b1, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_2bee69eae73b, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_24f235dea10b, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_8deab181b043, step: None, globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_97a633bf710f, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_dfff0766e49b, step: None, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_14::ChunkFns::f_6aaeb26bd959, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_402_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_425_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_313_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_e32183a8b946, step: None, globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_312_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_7bf55ae11c57, step: None, globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_63d5328cb85d, step: None, globals: &[], callees: FN_351_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_e3c5746bce6c, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_11::ChunkFns::f_ca2f44c9c36d, step: None, globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_426_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_199_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_1520f078f33c, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_12::ChunkFns::f_2dbdaa9f22ef, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_226d7b6fab88, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_63d63a138a99, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_ed0cd21837b5, step: None, globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_d34b5319eb40, step: None, globals: &[], callees: FN_285_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ccdb77462f68, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_2c4dd4deba78, step: None, globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_a633aa78ba0f, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_5c11e72c9404, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_4f10f66c4ee0, step: Some(ctb_wasm_sub_85900_15192_6::ChunkFns::f_4f10f66c4ee0_step), globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_ef343691739d, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_95410fcf1b60, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4526cf51de46, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_229_GLOBALS, callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_68399f191b75, step: None, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_39a5a4c96503_step), globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_277_GLOBALS, callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_c5cf3b94cb66, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_b7ba489a6aae, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_8f78088c7159, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_a6b6e44380da, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_98d4f7574afc, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_2e3c70c83131, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db_step), globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_898733027aaf, step: Some(ctb_wasm_sub_85899_99792_13::ChunkFns::f_898733027aaf_step), globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_49acadc9945d, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_d7254f2bac24, step: None, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db_step), globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_e7832223903b, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_9d4377adb44a, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_5030769180d2, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_9::ChunkFns::f_754b80282c2c, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_10::ChunkFns::f_ab09ab8e028e, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7e56b8999f70, step: None, globals: &[], callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_13::ChunkFns::f_30ba28b0780c, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_b1fe8061a79c, step: None, globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_a22b85ae0512, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_32405dfc774f, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_6f22b893bf56, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_69e2bd0846c6, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_0d68db665d42, step: Some(ctb_wasm_sub_85900_15192_6::ChunkFns::f_0d68db665d42_step), globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85900_43292_2::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_430_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_416_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_54f14a3913fb, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_436_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_2b198fe138b4, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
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
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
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
    (8590015101u128, [0x26, 0xa3, 0xfa, 0x60, 0xab, 0x5b, 0xdd, 0x6a, 0x6f, 0xed, 0x4e, 0x87, 0xf7, 0x31, 0xfe, 0xad, 0xdf, 0xc4, 0xd3, 0xcc, 0x55, 0x68, 0xb1, 0xcb, 0xcb, 0xee, 0x3e, 0xfe, 0xf1, 0x20, 0x09, 0x5a]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_15192/l8590015101@l8590015381",
    accounting_version: 2u32,
    wasm_sha256: [0xfd, 0x60, 0x52, 0xda, 0x35, 0x3b, 0x01, 0x2f, 0x9d, 0xf9, 0x05, 0x65, 0x10, 0x07, 0x45, 0x8f, 0x24, 0xa1, 0x8a, 0x65, 0xa1, 0xb1, 0xd5, 0x42, 0xca, 0xc7, 0x0e, 0x32, 0xab, 0xd5, 0x6a, 0x36],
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
    let g37: i32 = 256i32;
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
    vm.heap_ptr = g37;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36];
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
            "__c_23" => self.vm.globals_i32.get(24usize).copied(),
            "__c_24" => self.vm.globals_i32.get(25usize).copied(),
            "__c_25" => self.vm.globals_i32.get(26usize).copied(),
            "__c_26" => self.vm.globals_i32.get(27usize).copied(),
            "__c_27" => self.vm.globals_i32.get(28usize).copied(),
            "__c_28" => self.vm.globals_i32.get(29usize).copied(),
            "__c_29" => self.vm.globals_i32.get(30usize).copied(),
            "__c_30" => self.vm.globals_i32.get(31usize).copied(),
            "__c_31" => self.vm.globals_i32.get(32usize).copied(),
            "__c_32" => self.vm.globals_i32.get(33usize).copied(),
            "__c_33" => self.vm.globals_i32.get(34usize).copied(),
            "__c_34" => self.vm.globals_i32.get(35usize).copied(),
            "__c_35" => self.vm.globals_i32.get(36usize).copied(),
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

pub mod desc_2 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 49usize, 50usize, 51usize, 52usize, 53usize, 54usize, 55usize, 56usize, 57usize, 58usize, 59usize, 60usize, 61usize, 62usize, 63usize, 64usize, 65usize, 66usize, 67usize, 68usize, 69usize, 70usize, 71usize, 72usize, 73usize, 74usize, 75usize, 76usize, 77usize, 78usize, 79usize, 80usize, 81usize, 82usize, 83usize, 84usize, 85usize, 86usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 93usize, 94usize, 95usize, 96usize, 97usize, 98usize, 99usize, 100usize, 101usize, 102usize, 103usize, 104usize, 105usize, 106usize, 107usize, 108usize, 109usize, 110usize, 111usize, 112usize, 113usize, 114usize, 115usize, 116usize, 117usize, 118usize, 119usize, 120usize, 121usize, 122usize, 123usize, 124usize, 125usize, 126usize, 127usize, 128usize, 129usize, 130usize, 131usize, 132usize, 133usize, 134usize, 135usize, 136usize, 137usize, 138usize, 139usize, 140usize, 141usize, 142usize, 143usize, 144usize, 145usize, 146usize, 147usize, 148usize, 149usize, 150usize, 151usize, 152usize, 153usize, 154usize, 155usize, 156usize, 157usize, 158usize, 159usize, 160usize, 161usize, 162usize, 163usize, 164usize, 165usize, 166usize, 167usize, 168usize, 169usize, 170usize, 171usize, 172usize, 173usize, 174usize, 175usize, 176usize, 177usize, 178usize, 179usize, 180usize, 181usize, 182usize, 183usize, 184usize, 185usize, 186usize, 187usize, 188usize, 189usize, 190usize, 191usize, 192usize, 193usize, 194usize, 195usize, 196usize, 197usize, 198usize, 199usize, 200usize, 201usize, 202usize, 203usize, 204usize, 205usize, 206usize, 207usize, 208usize, 209usize, 210usize, 211usize, 212usize, 213usize, 214usize, 215usize, 216usize, 217usize, 218usize, 219usize, 220usize, 221usize, 222usize, 223usize, 224usize, 225usize, 226usize, 227usize, 228usize, 229usize, 230usize, 231usize, 232usize, 233usize, 234usize, 235usize, 236usize, 237usize, 238usize, 239usize, 240usize, 241usize, 242usize, 243usize, 244usize, 245usize, 246usize, 247usize, 248usize, 249usize, 250usize, 251usize, 252usize, 253usize, 254usize, 255usize, 256usize, 257usize, 258usize, 259usize, 260usize, 261usize, 262usize, 263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 269usize, 270usize, 271usize, 272usize, 273usize, 274usize, 275usize, 276usize, 277usize, 278usize, 279usize, 280usize, 281usize, 282usize, 283usize, 284usize, 285usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 292usize, 293usize, 294usize, 295usize, 296usize, 297usize, 298usize, 299usize, 300usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 311usize, 312usize, 313usize, 314usize, 315usize, 316usize, 317usize, 318usize, 319usize, 320usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 327usize, 328usize, 329usize, 330usize, 331usize, 332usize, 333usize, 334usize, 335usize, 336usize, 337usize, 338usize, 339usize, 340usize, 341usize, 342usize, 343usize, 344usize, 345usize, 346usize, 347usize, 348usize, 349usize, 350usize, 351usize, 352usize, 353usize, 354usize, 355usize, 356usize, 357usize, 358usize, 359usize, 360usize, 361usize, 362usize, 363usize, 364usize, 365usize, 366usize, 367usize, 368usize, 369usize, 370usize, 371usize, 372usize, 373usize, 374usize, 375usize, 376usize, 377usize, 378usize, 379usize, 380usize, 381usize, 382usize, 383usize, 384usize, 385usize, 386usize, 387usize, 388usize, 389usize, 390usize, 391usize, 392usize, 393usize, 394usize, 395usize, 396usize, 397usize, 398usize, 399usize, 400usize, 401usize, 402usize, 403usize, 404usize, 405usize, 406usize, 407usize, 408usize, 409usize, 410usize, 411usize, 412usize, 413usize, 414usize, 415usize, 416usize, 417usize, 418usize, 419usize, 420usize, 421usize, 422usize, 423usize, 424usize, 425usize, 426usize, 427usize, 428usize, 429usize, 430usize, 431usize, 432usize, 433usize, 434usize, 435usize, 436usize, 437usize, 438usize, 439usize, 440usize, 441usize, 442usize, 443usize, 444usize, 445usize, 446usize, 447usize, 448usize, 449usize, 450usize, 451usize, 452usize, 453usize, 454usize, 455usize, 456usize, 457usize, 458usize, 459usize, 460usize, 461usize, 462usize, 463usize, 464usize, 465usize, 466usize, 467usize, 468usize, 469usize, 470usize, 471usize, 472usize, 473usize, 474usize, 475usize, 476usize, 477usize, 478usize, 479usize, 480usize, 481usize, 482usize, 483usize, 484usize, 485usize, 486usize, 487usize, 488usize, 489usize, 490usize, 491usize, 492usize, 493usize, 494usize, 495usize, 496usize, 497usize, 498usize, 499usize, 500usize, 501usize, 502usize, 503usize, 504usize, 505usize, 506usize, 507usize, 508usize, 509usize, 510usize, 511usize, 512usize, 513usize, 514usize, 515usize, 516usize, 517usize, 518usize, 519usize, 520usize, 521usize, 522usize, 523usize, 524usize, 525usize, 526usize, 527usize, 528usize, 529usize, 530usize, 531usize, 532usize, 533usize, 534usize, 535usize, 536usize, 537usize, 538usize, 539usize, 540usize, 541usize, 542usize, 543usize, 544usize, 545usize, 546usize, 547usize, 548usize, 549usize, 550usize, 551usize, 552usize, 553usize, 554usize, 555usize, 556usize, 557usize, 558usize, 559usize, 560usize, 561usize, 562usize, 563usize, 564usize, 565usize, 566usize, 567usize, 568usize, 569usize, 570usize, 571usize, 572usize, 573usize, 574usize, 575usize, 576usize, 577usize, 578usize, 579usize, 580usize, 581usize, 582usize, 583usize, 584usize, 585usize, 586usize, 587usize, 588usize, 589usize, 590usize, 591usize, 592usize, 593usize, 594usize, 595usize, 596usize, 597usize, 598usize, 599usize, 600usize, 601usize, 602usize, 603usize, 604usize, 605usize, 606usize, 607usize, 608usize, 609usize, 610usize, 611usize, 612usize, 613usize, 614usize, 615usize, 616usize, 617usize, 618usize, 619usize, 620usize, 621usize, 622usize, 623usize, 624usize, 625usize, 626usize, 627usize, 628usize, 629usize, 630usize, 631usize, 632usize, 633usize, 634usize, 635usize, 636usize, 637usize, 638usize, 639usize, 640usize, 641usize, 642usize, 643usize, 644usize, 645usize, 646usize, 647usize, 648usize, 649usize, 650usize, 651usize, 652usize, 653usize, 654usize, 655usize, 656usize, 657usize, 658usize, 659usize, 660usize, 661usize, 662usize, 663usize, 664usize, 665usize, 666usize, 667usize, 668usize, 669usize, 670usize, 671usize, 672usize, 673usize, 674usize, 675usize, 676usize, 677usize, 678usize, 679usize, 680usize, 681usize, 682usize, 683usize, 684usize, 685usize, 686usize, 687usize, 688usize, 689usize, 690usize, 691usize, 692usize, 693usize, 694usize, 695usize, 696usize, 697usize, 698usize, 699usize, 700usize, 701usize, 702usize, 703usize, 704usize, 705usize, 706usize, 707usize, 708usize, 709usize, 710usize, 711usize, 712usize, 713usize, 714usize, 715usize, 716usize, 717usize, 718usize, 719usize, 720usize, 721usize, 722usize, 723usize, 724usize, 725usize, 726usize, 727usize, 728usize, 729usize, 730usize, 731usize, 732usize, 733usize, 734usize, 735usize, 736usize, 737usize, 738usize, 739usize, 740usize, 741usize, 742usize, 743usize, 744usize, 745usize, 746usize, 747usize, 748usize, 749usize, 750usize, 751usize, 752usize, 753usize, 754usize, 755usize, 756usize, 757usize, 758usize, 759usize, 760usize, 761usize, 762usize, 763usize, 764usize, 765usize, 766usize, 767usize, 768usize, 769usize, 770usize, 771usize, 772usize, 773usize, 774usize, 775usize, 776usize, 777usize, 778usize, 779usize, 780usize, 781usize, 782usize, 783usize, 784usize, 785usize, 786usize, 787usize, 788usize, 789usize, 790usize, 791usize, 792usize, 793usize, 794usize, 795usize, 796usize, 797usize, 798usize, 799usize, 800usize, 801usize, 802usize, 803usize, 804usize, 805usize, 806usize, 807usize, 808usize, 809usize, 810usize, 811usize, 812usize, 813usize, 814usize, 815usize, 816usize, 817usize, 818usize, 819usize, 820usize, 821usize, 822usize, 823usize, 824usize, 825usize, 826usize, 827usize, 828usize, 829usize, 830usize, 831usize, 832usize, 833usize, 834usize, 835usize, 836usize, 837usize, 838usize, 839usize, 840usize, 841usize, 842usize, 843usize, 844usize, 845usize, 846usize, 847usize, 848usize, 849usize, 850usize, 851usize, 852usize, 853usize, 854usize, 855usize, 856usize, 857usize, 858usize, 859usize, 860usize, 861usize, 862usize, 863usize, 864usize, 865usize, 866usize, 867usize, 868usize, 869usize, 870usize, 871usize, 872usize, 873usize, 874usize, 875usize, 876usize, 877usize, 878usize, 879usize, 880usize, 881usize, 882usize, 883usize, 884usize, 885usize, 886usize, 887usize, 888usize, 889usize, 890usize, 891usize, 892usize, 893usize, 894usize, 895usize, 896usize, 897usize, 898usize, 899usize, 900usize, 901usize, 902usize, 903usize, 904usize, 905usize, 906usize, 907usize, 908usize, 909usize, 910usize, 911usize, 912usize, 913usize, 914usize, 915usize, 916usize, 917usize, 918usize, 919usize, 920usize, 921usize, 922usize, 923usize, 924usize, 925usize, 926usize, 927usize, 928usize, 929usize, 930usize, 931usize, 932usize, 933usize, 934usize, 935usize, 936usize, 937usize, 938usize, 939usize, 940usize, 941usize, 942usize, 943usize, 944usize, 945usize, 946usize, 947usize, 948usize, 949usize, 950usize, 951usize, 952usize, 953usize, 954usize, 955usize, 956usize, 957usize, 958usize, 959usize, 960usize, 961usize, 962usize, 963usize, 964usize, 965usize, 966usize, 967usize, 968usize, 969usize, 970usize, 971usize, 972usize, 973usize, 974usize, 975usize, 976usize, 977usize, 978usize, 979usize, 980usize, 981usize, 982usize, 983usize, 984usize, 985usize, 986usize, 987usize, 988usize, 989usize, 990usize, 991usize, 992usize, 993usize, 994usize, 995usize, 996usize, 997usize, 998usize, 999usize, 1000usize, 1001usize, 1002usize, 1003usize, 1004usize, 1005usize, 1006usize, 1007usize, 1008usize, 1009usize, 1010usize, 1011usize, 1012usize, 1013usize, 1014usize, 1015usize, 1016usize, 1017usize, 1018usize, 1019usize, 1020usize, 1021usize, 1022usize, 1023usize, 1024usize, 1025usize, 1026usize, 1027usize, 1028usize, 1029usize, 1030usize, 1031usize, 1032usize, 1033usize, 1034usize, 1035usize, 1036usize, 1037usize, 1038usize, 1039usize, 1040usize, 1041usize, 1042usize, 1043usize, 1044usize, 1045usize, 1046usize, 1047usize, 1048usize, 1049usize, 1050usize, 1051usize, 1052usize, 1053usize, 1054usize, 1055usize, 1056usize, 1057usize, 1058usize, 1059usize, 1060usize, 1061usize, 1062usize, 1063usize, 1064usize, 1065usize, 1066usize, 1067usize, 1068usize, 1069usize, 1070usize, 1071usize, 1072usize, 1073usize, 1074usize, 1075usize, 1076usize, 1077usize, 1078usize, 1079usize, 1080usize, 1081usize, 1082usize, 1083usize, 1084usize, 1085usize, 1086usize, 1087usize, 1088usize, 1089usize, 1090usize, 1091usize, 1092usize, 1093usize];
const FN_0_CALLEES: &[usize] = &[159usize];
const FN_1_CALLEES: &[usize] = &[0usize, 159usize];
const FN_2_CALLEES: &[usize] = &[0usize, 159usize];
const FN_3_CALLEES: &[usize] = &[0usize, 159usize];
const FN_4_CALLEES: &[usize] = &[0usize, 159usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 159usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 159usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 159usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 159usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 159usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 159usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 159usize];
const FN_12_CALLEES: &[usize] = &[0usize, 140usize];
const FN_13_CALLEES: &[usize] = &[0usize, 140usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 159usize];
const FN_19_CALLEES: &[usize] = &[0usize, 159usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 159usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 159usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 140usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 159usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 159usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 159usize];
const FN_29_CALLEES: &[usize] = &[0usize, 159usize];
const FN_30_CALLEES: &[usize] = &[0usize, 159usize];
const FN_31_CALLEES: &[usize] = &[0usize, 159usize];
const FN_32_CALLEES: &[usize] = &[0usize, 159usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 141usize, 0usize, 159usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 141usize, 1usize, 159usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 159usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 159usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 141usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 141usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 142usize];
const FN_40_CALLEES: &[usize] = &[0usize, 142usize];
const FN_41_CALLEES: &[usize] = &[0usize, 142usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 141usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 159usize, 141usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 140usize, 159usize, 2usize, 160usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 143usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 159usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 159usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 159usize];
const FN_58_CALLEES: &[usize] = &[0usize, 159usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 159usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 159usize];
const FN_64_CALLEES: &[usize] = &[0usize, 159usize];
const FN_65_CALLEES: &[usize] = &[0usize, 159usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 159usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 159usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 159usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 159usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 159usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 159usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 159usize];
const FN_73_CALLEES: &[usize] = &[0usize, 144usize];
const FN_74_CALLEES: &[usize] = &[0usize, 144usize];
const FN_75_CALLEES: &[usize] = &[0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_81_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_82_GLOBALS: &[usize] = &[15usize];
const FN_82_CALLEES: &[usize] = &[0usize, 45usize];
const FN_83_GLOBALS: &[usize] = &[8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_84_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 144usize, 159usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 144usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 144usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 159usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 159usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 159usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 144usize, 159usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 144usize, 159usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 159usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 159usize];
const FN_96_CALLEES: &[usize] = &[0usize, 159usize];
const FN_97_CALLEES: &[usize] = &[0usize, 159usize];
const FN_98_CALLEES: &[usize] = &[0usize, 159usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 159usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 141usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 144usize];
const FN_105_CALLEES: &[usize] = &[0usize, 27usize];
const FN_106_CALLEES: &[usize] = &[0usize, 51usize];
const FN_107_CALLEES: &[usize] = &[0usize, 52usize];
const FN_108_CALLEES: &[usize] = &[0usize, 53usize];
const FN_109_CALLEES: &[usize] = &[0usize, 54usize];
const FN_110_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 55usize];
const FN_112_CALLEES: &[usize] = &[0usize, 56usize];
const FN_113_CALLEES: &[usize] = &[0usize, 60usize];
const FN_114_CALLEES: &[usize] = &[0usize, 61usize];
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 16usize, 5usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 159usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 159usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 159usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 159usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 159usize, 16usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 159usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 159usize, 0usize, 140usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 159usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 159usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 159usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 159usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 159usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 17usize, 1usize, 8usize, 0usize, 0usize, 1usize, 161usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 162usize];
const FN_136_CALLEES: &[usize] = &[0usize, 145usize];
const FN_137_CALLEES: &[usize] = &[0usize, 145usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 159usize];
const FN_143_CALLEES: &[usize] = &[0usize, 159usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 16usize, 8usize, 1usize, 0usize, 161usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 16usize, 1usize, 2usize, 8usize, 1usize, 161usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 159usize, 1usize, 18usize, 16usize, 17usize, 0usize, 8usize, 0usize, 0usize, 161usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 17usize, 2usize, 16usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 159usize, 16usize, 18usize, 2usize, 1usize, 8usize, 0usize, 161usize, 34usize, 1usize, 141usize, 0usize, 0usize, 147usize, 17usize, 148usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 159usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 159usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 159usize];
const FN_155_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_CALLEES: &[usize] = &[0usize, 35usize];
const FN_161_CALLEES: &[usize] = &[0usize, 89usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_CALLEES: &[usize] = &[0usize, 91usize];
const FN_165_CALLEES: &[usize] = &[0usize, 159usize];
const FN_166_CALLEES: &[usize] = &[0usize, 159usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 159usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 159usize];
const FN_170_CALLEES: &[usize] = &[0usize, 159usize];
const FN_171_GLOBALS: &[usize] = &[97usize, 98usize];
const FN_171_CALLEES: &[usize] = &[0usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[1081usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[1081usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 141usize, 142usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 149usize, 0usize, 141usize, 142usize, 53usize, 9usize, 20usize, 163usize, 150usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 161usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 161usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 159usize, 19usize, 151usize, 1usize, 152usize, 153usize, 154usize, 0usize, 19usize, 17usize, 149usize, 142usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 19usize, 151usize, 159usize, 3usize, 155usize, 156usize, 153usize, 1usize, 0usize, 161usize];
const FN_182_GLOBALS: &[usize] = &[33usize, 45usize, 174usize, 266usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 159usize];
const FN_183_GLOBALS: &[usize] = &[79usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 159usize];
const FN_184_GLOBALS: &[usize] = &[56usize, 45usize, 57usize, 51usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 3usize, 19usize, 56usize, 59usize, 60usize, 161usize];
const FN_185_GLOBALS: &[usize] = &[49usize, 51usize, 52usize, 50usize, 45usize, 266usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 3usize, 59usize, 161usize];
const FN_186_GLOBALS: &[usize] = &[8usize, 24usize, 28usize, 25usize, 27usize];
const FN_186_CALLEES: &[usize] = &[0usize, 140usize, 55usize, 159usize, 13usize, 3usize, 12usize, 8usize, 59usize, 142usize, 1usize, 20usize, 2usize, 17usize, 54usize, 161usize];
const FN_187_GLOBALS: &[usize] = &[598usize];
const FN_187_CALLEES: &[usize] = &[0usize, 61usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_GLOBALS: &[usize] = &[28usize, 33usize, 32usize, 34usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 59usize, 3usize, 6usize, 4usize, 19usize, 154usize, 142usize, 54usize, 150usize, 2usize, 161usize];
const FN_190_GLOBALS: &[usize] = &[39usize, 40usize, 42usize, 43usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_GLOBALS: &[usize] = &[39usize, 40usize, 41usize, 44usize, 45usize];
const FN_191_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 20usize, 68usize, 0usize];
const FN_193_GLOBALS: &[usize] = &[266usize, 45usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 159usize, 20usize, 59usize, 1usize];
const FN_194_GLOBALS: &[usize] = &[56usize, 57usize, 266usize, 45usize];
const FN_194_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 159usize, 7usize, 1usize, 161usize, 9usize, 2usize];
const FN_195_GLOBALS: &[usize] = &[49usize, 51usize, 52usize, 50usize, 266usize, 45usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 159usize, 20usize, 59usize, 13usize, 161usize, 3usize];
const FN_196_GLOBALS: &[usize] = &[24usize, 27usize, 28usize, 29usize, 25usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 159usize, 20usize, 59usize, 60usize, 61usize, 7usize, 161usize, 141usize, 163usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 159usize, 19usize, 0usize, 17usize];
const FN_198_GLOBALS: &[usize] = &[33usize, 598usize, 28usize, 29usize, 32usize, 34usize];
const FN_198_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 159usize, 1usize, 5usize, 61usize, 69usize, 7usize, 161usize, 141usize, 163usize, 150usize, 154usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 19usize, 151usize, 152usize, 153usize, 154usize];
const FN_200_CALLEES: &[usize] = &[0usize, 159usize, 6usize, 157usize, 158usize, 7usize, 19usize, 5usize, 0usize, 161usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 20usize, 159usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 7usize, 159usize];
const FN_204_CALLEES: &[usize] = &[0usize, 159usize, 13usize, 20usize, 3usize, 1usize, 161usize, 2usize, 7usize, 159usize];
const FN_205_CALLEES: &[usize] = &[0usize, 159usize, 2usize, 0usize, 1usize, 13usize, 4usize, 20usize, 161usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_GLOBALS: &[usize] = &[205usize, 211usize, 46usize, 49usize, 52usize, 54usize, 59usize, 60usize, 62usize, 63usize, 375usize, 73usize, 75usize, 79usize, 94usize, 95usize, 101usize, 102usize, 120usize, 121usize, 123usize, 142usize, 143usize, 168usize, 174usize, 196usize, 266usize];
const FN_207_CALLEES: &[usize] = &[0usize, 59usize];
const FN_208_GLOBALS: &[usize] = &[598usize, 602usize, 606usize, 611usize, 613usize, 614usize, 1073usize, 1074usize, 1075usize];
const FN_208_CALLEES: &[usize] = &[0usize, 61usize];
const FN_209_GLOBALS: &[usize] = &[142usize, 144usize, 168usize, 204usize];
const FN_209_CALLEES: &[usize] = &[0usize, 59usize];
const FN_210_GLOBALS: &[usize] = &[282usize, 316usize, 347usize, 352usize, 361usize];
const FN_210_CALLEES: &[usize] = &[0usize, 59usize];
const FN_211_GLOBALS: &[usize] = &[248usize, 265usize, 278usize, 281usize, 319usize, 342usize, 354usize, 360usize, 364usize, 369usize, 53usize, 58usize, 198usize, 49usize];
const FN_211_CALLEES: &[usize] = &[0usize, 59usize];
const FN_212_GLOBALS: &[usize] = &[610usize, 611usize, 744usize, 883usize, 598usize];
const FN_212_CALLEES: &[usize] = &[0usize, 61usize];
const FN_213_CALLEES: &[usize] = &[0usize, 155usize, 156usize, 152usize];
const FN_214_GLOBALS: &[usize] = &[32usize, 28usize, 29usize];
const FN_214_CALLEES: &[usize] = &[0usize, 59usize];
const FN_215_GLOBALS: &[usize] = &[34usize];
const FN_215_CALLEES: &[usize] = &[0usize, 2usize, 159usize, 1usize, 20usize, 59usize];
const FN_216_GLOBALS: &[usize] = &[45usize, 33usize];
const FN_216_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize, 1usize, 8usize];
const FN_217_GLOBALS: &[usize] = &[45usize, 5usize, 33usize, 34usize];
const FN_217_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 159usize, 3usize, 2usize, 7usize, 4usize, 161usize];
const FN_218_GLOBALS: &[usize] = &[45usize, 33usize, 34usize];
const FN_218_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 3usize, 2usize, 7usize, 4usize, 161usize];
const FN_219_GLOBALS: &[usize] = &[45usize, 33usize];
const FN_219_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 7usize, 3usize, 8usize, 159usize, 161usize];
const FN_220_CALLEES: &[usize] = &[0usize, 20usize, 1usize, 13usize, 4usize, 161usize];
const FN_221_CALLEES: &[usize] = &[0usize, 80usize, 13usize, 2usize, 1usize, 3usize, 161usize, 1usize, 7usize, 161usize, 159usize];
const FN_222_CALLEES: &[usize] = &[0usize, 104usize];
const FN_223_CALLEES: &[usize] = &[0usize];
const FN_224_GLOBALS: &[usize] = &[5usize];
const FN_224_CALLEES: &[usize] = &[0usize, 63usize, 164usize, 64usize, 159usize, 78usize];
const FN_225_CALLEES: &[usize] = &[0usize, 164usize];
const FN_226_GLOBALS: &[usize] = &[34usize, 45usize, 33usize, 32usize];
const FN_226_CALLEES: &[usize] = &[0usize, 159usize, 1usize, 20usize, 59usize, 1usize, 77usize, 0usize, 0usize, 2usize];
const FN_227_GLOBALS: &[usize] = &[1083usize, 1084usize, 1085usize];
const FN_227_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_228_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 84usize, 2usize, 3usize, 86usize, 110usize, 161usize];
const FN_229_CALLEES: &[usize] = &[0usize, 163usize, 159usize];
const FN_230_CALLEES: &[usize] = &[0usize, 159usize, 147usize];
const FN_231_CALLEES: &[usize] = &[0usize, 13usize, 159usize, 160usize, 3usize, 161usize, 85usize];
const FN_232_CALLEES: &[usize] = &[0usize, 71usize, 159usize, 3usize, 3usize, 7usize];
const FN_233_CALLEES: &[usize] = &[0usize, 71usize, 159usize, 3usize];
const FN_234_CALLEES: &[usize] = &[0usize, 88usize, 159usize];
const FN_235_CALLEES: &[usize] = &[0usize, 88usize, 159usize];
const FN_236_CALLEES: &[usize] = &[0usize, 88usize, 159usize];
const FN_237_CALLEES: &[usize] = &[0usize, 88usize, 159usize];
const FN_238_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 159usize];
const FN_239_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 72usize];
const FN_240_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 13usize, 72usize];
const FN_241_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 6usize, 72usize];
const FN_242_CALLEES: &[usize] = &[0usize, 159usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_243_CALLEES: &[usize] = &[0usize, 159usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_244_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 159usize, 3usize, 161usize];
const FN_245_CALLEES: &[usize] = &[0usize, 159usize, 140usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 161usize, 98usize];
const FN_246_CALLEES: &[usize] = &[0usize, 159usize, 72usize, 13usize, 0usize, 3usize, 161usize, 98usize];
const FN_247_CALLEES: &[usize] = &[0usize, 7usize, 159usize, 71usize, 140usize, 9usize, 4usize, 3usize];
const FN_248_CALLEES: &[usize] = &[0usize, 81usize, 101usize];
const FN_249_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 99usize, 162usize, 79usize];
const FN_250_CALLEES: &[usize] = &[0usize, 7usize, 159usize, 71usize, 140usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_251_CALLEES: &[usize] = &[0usize, 81usize, 104usize];
const FN_252_CALLEES: &[usize] = &[0usize, 88usize, 159usize, 100usize, 162usize, 0usize, 99usize, 79usize];
const FN_253_CALLEES: &[usize] = &[0usize, 159usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize];
const FN_256_CALLEES: &[usize] = &[0usize, 63usize];
const FN_257_CALLEES: &[usize] = &[0usize, 64usize, 159usize];
const FN_258_CALLEES: &[usize] = &[0usize, 159usize, 109usize];
const FN_259_CALLEES: &[usize] = &[0usize, 159usize, 104usize];
const FN_260_CALLEES: &[usize] = &[0usize, 159usize, 7usize, 5usize, 20usize, 1usize, 161usize];
const FN_261_CALLEES: &[usize] = &[0usize, 20usize, 159usize];
const FN_262_CALLEES: &[usize] = &[0usize, 19usize, 159usize];
const FN_263_CALLEES: &[usize] = &[0usize, 13usize, 95usize, 3usize, 161usize];
const FN_264_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 160usize];
const FN_265_CALLEES: &[usize] = &[0usize, 1usize, 153usize];
const FN_266_CALLEES: &[usize] = &[0usize, 140usize];
const FN_267_CALLEES: &[usize] = &[0usize, 113usize, 13usize, 4usize, 3usize, 161usize];
const FN_268_CALLEES: &[usize] = &[0usize, 160usize];
const FN_269_CALLEES: &[usize] = &[0usize, 112usize];
const FN_270_GLOBALS: &[usize] = &[1087usize, 1088usize];
const FN_270_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_271_CALLEES: &[usize] = &[0usize, 159usize, 140usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 161usize, 1usize];
const FN_272_CALLEES: &[usize] = &[0usize, 71usize, 159usize, 5usize, 7usize, 2usize, 117usize, 5usize, 161usize, 7usize];
const FN_273_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 0usize];
const FN_275_CALLEES: &[usize] = &[0usize, 159usize, 13usize, 3usize, 161usize];
const FN_276_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 159usize, 113usize];
const FN_277_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 159usize, 113usize, 13usize, 4usize, 3usize, 161usize, 1usize];
const FN_278_CALLEES: &[usize] = &[0usize, 116usize, 13usize, 4usize, 3usize, 161usize];
const FN_279_GLOBALS: &[usize] = &[1082usize];
const FN_279_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 116usize];
const FN_280_GLOBALS: &[usize] = &[1087usize, 1088usize];
const FN_280_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 155usize, 156usize, 152usize];
const FN_282_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 159usize, 4usize, 4usize, 2usize, 161usize];
const FN_283_GLOBALS: &[usize] = &[113usize, 45usize, 114usize];
const FN_283_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 3usize, 160usize, 161usize];
const FN_284_CALLEES: &[usize] = &[0usize, 159usize, 123usize];
const FN_285_GLOBALS: &[usize] = &[113usize];
const FN_285_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 160usize];
const FN_286_GLOBALS: &[usize] = &[39usize, 40usize];
const FN_286_CALLEES: &[usize] = &[0usize, 59usize];
const FN_287_GLOBALS: &[usize] = &[42usize, 43usize];
const FN_287_CALLEES: &[usize] = &[0usize, 59usize];
const FN_288_GLOBALS: &[usize] = &[39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 266usize];
const FN_288_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize];
const FN_289_CALLEES: &[usize] = &[0usize, 2usize, 7usize, 159usize];
const FN_290_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 159usize, 4usize, 4usize, 2usize, 161usize, 1usize, 152usize, 6usize, 112usize, 107usize];
const FN_291_GLOBALS: &[usize] = &[49usize, 51usize, 53usize, 50usize, 266usize, 45usize];
const FN_291_CALLEES: &[usize] = &[0usize, 159usize, 157usize, 123usize, 0usize, 160usize, 4usize, 13usize, 3usize, 161usize];
const FN_292_GLOBALS: &[usize] = &[49usize, 45usize, 50usize];
const FN_292_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize];
const FN_293_GLOBALS: &[usize] = &[1082usize, 1090usize];
const FN_293_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_294_GLOBALS: &[usize] = &[49usize, 51usize, 63usize, 45usize, 50usize];
const FN_294_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize];
const FN_295_CALLEES: &[usize] = &[0usize, 3usize, 73usize];
const FN_296_GLOBALS: &[usize] = &[1082usize];
const FN_296_CALLEES: &[usize] = &[0usize, 59usize, 76usize];
const FN_297_GLOBALS: &[usize] = &[199usize, 45usize, 266usize, 33usize, 174usize];
const FN_297_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 160usize, 157usize, 123usize, 71usize, 116usize];
const FN_298_GLOBALS: &[usize] = &[210usize];
const FN_298_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize, 132usize];
const FN_299_GLOBALS: &[usize] = &[219usize, 248usize, 230usize, 267usize, 244usize, 250usize, 251usize, 257usize, 226usize, 227usize];
const FN_299_CALLEES: &[usize] = &[0usize, 128usize, 159usize, 0usize, 59usize];
const FN_300_GLOBALS: &[usize] = &[1082usize, 205usize, 211usize];
const FN_300_CALLEES: &[usize] = &[0usize, 59usize];
const FN_301_GLOBALS: &[usize] = &[1082usize, 49usize, 56usize, 45usize, 266usize, 33usize, 34usize, 39usize, 40usize, 42usize, 43usize, 50usize, 57usize];
const FN_301_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 159usize, 0usize, 2usize, 160usize];
const FN_302_CALLEES: &[usize] = &[0usize, 3usize, 74usize];
const FN_303_GLOBALS: &[usize] = &[210usize, 120usize, 121usize, 211usize];
const FN_303_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize];
const FN_304_GLOBALS: &[usize] = &[1082usize];
const FN_304_CALLEES: &[usize] = &[0usize, 59usize, 75usize];
const FN_305_GLOBALS: &[usize] = &[45usize, 266usize, 39usize, 40usize, 42usize, 43usize, 33usize, 34usize, 56usize, 57usize, 49usize, 50usize, 1082usize, 24usize];
const FN_305_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize, 2usize, 0usize, 105usize, 61usize, 106usize];
const FN_306_CALLEES: &[usize] = &[0usize, 6usize, 159usize, 163usize];
const FN_307_GLOBALS: &[usize] = &[39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize];
const FN_307_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize];
const FN_308_GLOBALS: &[usize] = &[56usize, 45usize, 57usize];
const FN_308_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize];
const FN_309_GLOBALS: &[usize] = &[53usize];
const FN_309_CALLEES: &[usize] = &[0usize, 4usize, 160usize, 7usize, 71usize, 159usize, 4usize, 2usize, 4usize, 2usize, 161usize];
const FN_310_GLOBALS: &[usize] = &[45usize, 33usize, 34usize];
const FN_310_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 3usize, 161usize];
const FN_311_GLOBALS: &[usize] = &[56usize, 51usize, 45usize, 52usize, 1082usize, 57usize, 266usize];
const FN_311_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize, 123usize, 157usize, 61usize, 13usize, 3usize, 161usize];
const FN_312_GLOBALS: &[usize] = &[45usize, 266usize];
const FN_312_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize];
const FN_313_GLOBALS: &[usize] = &[1086usize];
const FN_313_CALLEES: &[usize] = &[0usize, 159usize, 13usize, 3usize, 161usize];
const FN_314_GLOBALS: &[usize] = &[33usize, 45usize, 174usize, 266usize, 158usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 160usize, 3usize, 161usize];
const FN_315_GLOBALS: &[usize] = &[45usize, 266usize];
const FN_315_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 160usize];
const FN_316_CALLEES: &[usize] = &[0usize, 20usize, 159usize, 111usize];
const FN_317_CALLEES: &[usize] = &[0usize, 20usize, 159usize, 13usize, 4usize, 3usize, 161usize, 1usize];
const FN_318_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 159usize, 63usize, 83usize, 163usize, 123usize, 64usize, 125usize, 0usize];
const FN_319_GLOBALS: &[usize] = &[215usize, 199usize, 158usize, 79usize];
const FN_319_CALLEES: &[usize] = &[0usize, 159usize, 120usize, 0usize, 160usize, 123usize, 71usize];
const FN_320_GLOBALS: &[usize] = &[215usize, 175usize, 33usize, 45usize, 174usize, 158usize, 176usize, 79usize, 53usize];
const FN_320_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 72usize, 160usize, 161usize, 120usize, 159usize, 0usize, 4usize, 123usize];
const FN_321_GLOBALS: &[usize] = &[1082usize, 45usize, 266usize, 57usize, 50usize, 174usize, 198usize, 39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 56usize, 49usize, 51usize, 63usize, 73usize, 52usize];
const FN_321_CALLEES: &[usize] = &[0usize, 120usize, 159usize, 13usize, 0usize, 59usize, 3usize, 119usize, 0usize, 152usize, 4usize, 3usize, 7usize, 4usize, 1usize, 161usize];
const FN_322_CALLEES: &[usize] = &[0usize, 121usize, 153usize, 159usize, 2usize];
const FN_323_GLOBALS: &[usize] = &[215usize, 175usize, 158usize, 176usize, 73usize, 74usize, 75usize];
const FN_323_CALLEES: &[usize] = &[0usize, 159usize, 13usize, 3usize, 4usize, 161usize, 120usize, 0usize, 160usize, 157usize, 123usize, 71usize];
const FN_324_GLOBALS: &[usize] = &[215usize, 158usize, 73usize, 74usize, 175usize, 176usize, 75usize];
const FN_324_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 159usize, 1usize, 4usize, 161usize, 120usize, 0usize, 160usize, 123usize, 71usize, 157usize, 14usize];
const FN_325_GLOBALS: &[usize] = &[204usize];
const FN_325_CALLEES: &[usize] = &[0usize, 72usize, 159usize, 0usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 159usize];
const FN_327_GLOBALS: &[usize] = &[142usize, 168usize];
const FN_327_CALLEES: &[usize] = &[0usize, 0usize, 159usize, 13usize, 72usize, 3usize, 161usize];
const FN_328_GLOBALS: &[usize] = &[144usize, 173usize];
const FN_328_CALLEES: &[usize] = &[0usize, 116usize, 121usize, 152usize, 159usize, 0usize, 160usize, 72usize, 0usize, 0usize];
const FN_329_CALLEES: &[usize] = &[0usize, 160usize, 159usize, 71usize, 13usize, 3usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_330_GLOBALS: &[usize] = &[1086usize];
const FN_330_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 159usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_331_GLOBALS: &[usize] = &[169usize, 129usize, 172usize, 267usize];
const FN_331_CALLEES: &[usize] = &[0usize, 159usize, 3usize, 124usize, 71usize, 116usize, 121usize, 152usize, 141usize, 2usize, 136usize, 128usize, 0usize, 59usize];
const FN_332_GLOBALS: &[usize] = &[169usize, 129usize, 172usize];
const FN_332_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 159usize, 114usize, 3usize, 124usize, 116usize, 15usize, 152usize];
const FN_333_CALLEES: &[usize] = &[0usize, 159usize, 6usize];
const FN_334_GLOBALS: &[usize] = &[210usize, 211usize];
const FN_334_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize, 7usize];
const FN_335_GLOBALS: &[usize] = &[45usize, 266usize, 33usize, 24usize, 34usize, 25usize, 56usize, 57usize, 1082usize, 210usize, 49usize, 211usize, 50usize, 1092usize, 1087usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 159usize, 0usize, 59usize, 3usize, 73usize, 71usize, 0usize, 152usize, 4usize, 61usize, 74usize, 116usize, 1usize, 5usize, 2usize, 161usize];
const FN_336_CALLEES: &[usize] = &[0usize, 148usize, 159usize, 0usize];
const FN_337_CALLEES: &[usize] = &[0usize, 10usize, 150usize];
const FN_338_GLOBALS: &[usize] = &[45usize, 266usize, 33usize, 34usize, 24usize, 25usize, 56usize, 57usize, 1082usize, 1092usize, 1087usize];
const FN_338_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize, 73usize, 61usize, 74usize, 71usize, 116usize, 5usize, 2usize];
const FN_339_GLOBALS: &[usize] = &[215usize, 175usize, 33usize, 45usize, 174usize, 158usize, 176usize];
const FN_339_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 72usize, 160usize, 161usize, 137usize, 63usize, 83usize, 159usize, 163usize, 123usize, 6usize, 64usize, 157usize, 70usize];
const FN_340_CALLEES: &[usize] = &[0usize, 153usize, 159usize, 64usize, 123usize];
const FN_341_CALLEES: &[usize] = &[0usize, 130usize, 150usize];
const FN_342_CALLEES: &[usize] = &[0usize, 9usize, 150usize];
const FN_343_CALLEES: &[usize] = &[0usize, 83usize, 159usize, 163usize, 123usize, 6usize, 64usize, 157usize, 70usize];
const FN_344_CALLEES: &[usize] = &[0usize, 159usize, 64usize, 123usize];
const FN_345_GLOBALS: &[usize] = &[53usize, 214usize, 199usize, 33usize, 45usize, 174usize, 266usize];
const FN_345_CALLEES: &[usize] = &[0usize, 102usize, 63usize, 159usize, 72usize, 13usize, 3usize, 160usize, 161usize, 7usize, 5usize, 130usize];
const FN_346_CALLEES: &[usize] = &[0usize, 139usize, 127usize, 159usize, 63usize, 9usize];
const FN_347_GLOBALS: &[usize] = &[168usize];
const FN_347_CALLEES: &[usize] = &[0usize, 72usize, 159usize, 0usize, 71usize, 116usize, 122usize, 152usize, 145usize, 121usize];
const FN_348_GLOBALS: &[usize] = &[132usize];
const FN_348_CALLEES: &[usize] = &[0usize, 3usize, 159usize, 71usize, 116usize, 122usize, 152usize, 145usize, 121usize];
const FN_349_GLOBALS: &[usize] = &[130usize];
const FN_349_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 159usize, 71usize, 116usize, 122usize, 152usize, 122usize, 112usize];
const FN_350_GLOBALS: &[usize] = &[144usize];
const FN_350_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 71usize, 116usize, 11usize];
const FN_351_GLOBALS: &[usize] = &[45usize, 266usize, 1082usize, 49usize, 50usize];
const FN_351_CALLEES: &[usize] = &[0usize, 120usize, 159usize, 13usize, 0usize, 59usize, 3usize, 119usize, 71usize, 113usize, 2usize, 152usize, 11usize, 4usize, 161usize];
const FN_352_GLOBALS: &[usize] = &[266usize, 45usize, 1082usize, 51usize];
const FN_352_CALLEES: &[usize] = &[0usize, 13usize, 159usize, 0usize, 59usize, 3usize, 61usize, 161usize];
const FN_353_GLOBALS: &[usize] = &[142usize, 151usize, 168usize, 185usize, 196usize, 203usize, 204usize, 219usize, 248usize, 230usize, 267usize, 233usize, 244usize, 250usize, 251usize, 257usize, 226usize, 227usize];
const FN_353_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 159usize, 121usize, 153usize, 0usize, 59usize, 135usize, 130usize, 143usize, 144usize, 114usize, 13usize, 152usize, 14usize];
const FN_354_GLOBALS: &[usize] = &[45usize];
const FN_354_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize];
const FN_355_GLOBALS: &[usize] = &[45usize, 51usize, 52usize];
const FN_355_CALLEES: &[usize] = &[0usize, 159usize, 0usize, 59usize];
const FN_356_GLOBALS: &[usize] = &[57usize, 1082usize, 51usize, 52usize];
const FN_356_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 159usize, 0usize, 61usize, 0usize];
const FN_357_GLOBALS: &[usize] = &[50usize];
const FN_357_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 159usize, 0usize];
const FN_358_GLOBALS: &[usize] = &[174usize];
const FN_358_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 59usize, 75usize, 159usize, 121usize, 153usize, 130usize, 143usize, 144usize, 131usize, 114usize, 2usize];
const FN_359_GLOBALS: &[usize] = &[143usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 159usize, 0usize, 71usize, 140usize, 3usize, 161usize];
const FN_360_GLOBALS: &[usize] = &[169usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 159usize, 124usize, 71usize, 116usize, 122usize, 152usize, 0usize, 140usize, 3usize, 161usize];
const FN_361_GLOBALS: &[usize] = &[168usize, 142usize, 169usize];
const FN_361_CALLEES: &[usize] = &[0usize, 13usize, 159usize, 123usize, 116usize, 114usize, 72usize, 0usize, 71usize, 122usize, 152usize, 0usize, 160usize, 124usize, 140usize, 3usize, 161usize];
const FN_362_GLOBALS: &[usize] = &[49usize];
const FN_362_CALLEES: &[usize] = &[0usize, 128usize, 152usize, 159usize, 153usize, 142usize, 64usize, 123usize, 139usize, 2usize, 136usize, 135usize, 137usize, 0usize, 160usize, 6usize];
const FN_363_CALLEES: &[usize] = &[0usize, 113usize, 159usize, 123usize, 126usize, 149usize, 153usize, 114usize, 15usize, 0usize];
const FN_364_GLOBALS: &[usize] = &[144usize, 173usize];
const FN_364_CALLEES: &[usize] = &[0usize, 113usize, 159usize, 123usize, 121usize, 152usize, 153usize, 0usize, 59usize, 114usize, 157usize, 126usize, 149usize, 2usize, 15usize, 0usize];
const FN_365_GLOBALS: &[usize] = &[353usize, 47usize, 48usize, 142usize, 151usize, 168usize, 185usize, 196usize, 203usize, 204usize];
const FN_365_CALLEES: &[usize] = &[0usize, 2usize, 159usize, 123usize, 0usize, 4usize, 157usize, 160usize, 119usize, 71usize, 122usize, 152usize, 130usize, 11usize, 121usize, 59usize, 135usize, 120usize, 2usize];
const FN_366_GLOBALS: &[usize] = &[199usize];
const FN_366_CALLEES: &[usize] = &[0usize, 128usize, 159usize, 157usize, 123usize, 0usize, 160usize, 71usize, 2usize, 4usize, 13usize, 3usize, 7usize, 4usize, 161usize, 12usize, 138usize];
const FN_367_GLOBALS: &[usize] = &[1084usize, 1085usize];
const FN_367_CALLEES: &[usize] = &[0usize, 159usize, 3usize, 5usize, 140usize, 0usize];
const FN_368_CALLEES: &[usize] = &[0usize, 1usize, 152usize];
const FN_369_GLOBALS: &[usize] = &[132usize];
const FN_369_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 159usize, 71usize, 116usize, 122usize, 152usize, 145usize, 152usize];
const FN_370_GLOBALS: &[usize] = &[1083usize, 144usize, 141usize, 166usize];
const FN_370_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 159usize, 5usize, 151usize, 0usize, 116usize, 1usize, 124usize, 135usize];
const FN_371_GLOBALS: &[usize] = &[214usize, 199usize, 33usize, 45usize, 174usize, 266usize];
const FN_371_CALLEES: &[usize] = &[0usize, 72usize, 13usize, 3usize, 160usize, 4usize, 161usize];
const FN_372_CALLEES: &[usize] = &[0usize, 116usize, 159usize, 157usize, 123usize, 147usize, 20usize, 4usize, 140usize];
const FN_373_CALLEES: &[usize] = &[0usize, 159usize];
const FN_374_CALLEES: &[usize] = &[0usize, 111usize, 156usize, 159usize, 157usize];
const FN_375_CALLEES: &[usize] = &[0usize, 1usize, 159usize, 160usize, 71usize, 84usize, 136usize];
const FN_376_CALLEES: &[usize] = &[0usize, 109usize, 154usize];
const FN_377_CALLEES: &[usize] = &[0usize, 109usize, 154usize, 159usize, 87usize];
const FN_378_CALLEES: &[usize] = &[0usize, 156usize, 67usize, 108usize, 159usize, 157usize, 123usize];
const FN_379_CALLEES: &[usize] = &[0usize, 111usize, 157usize, 110usize, 159usize];
const FN_380_CALLEES: &[usize] = &[159usize];
const FN_402_CALLEES: &[usize] = &[159usize];
const FN_403_CALLEES: &[usize] = &[159usize];
const FN_406_CALLEES: &[usize] = &[159usize];
const FN_409_CALLEES: &[usize] = &[146usize];
const FN_411_CALLEES: &[usize] = &[159usize];
const FN_414_CALLEES: &[usize] = &[159usize];
const FN_423_CALLEES: &[usize] = &[159usize];
const FN_424_CALLEES: &[usize] = &[159usize];
const FN_427_CALLEES: &[usize] = &[159usize];
const FN_429_CALLEES: &[usize] = &[159usize];
const FN_430_CALLEES: &[usize] = &[159usize];
const FN_432_CALLEES: &[usize] = &[159usize];
const FN_433_CALLEES: &[usize] = &[159usize];
const FN_434_CALLEES: &[usize] = &[160usize];
const FN_436_CALLEES: &[usize] = &[159usize];
const FN_437_CALLEES: &[usize] = &[159usize];
const FN_439_CALLEES: &[usize] = &[159usize];
const FN_443_CALLEES: &[usize] = &[0usize, 159usize, 158usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_6ba0432cd7cf, step: None, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_dc61069ab2fe, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_5b29f72f59cd, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_5b29f72f59cd_step), globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_44293698fb63, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_612c7c601260, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_612c7c601260_step), globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_f22b62fd6d8e, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_b646317657ab, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_4df58cab0814, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_4df58cab0814_step), globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e1c98390d4f0, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_bdfdb379f4f0, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_832c961a23b4, step: None, globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_b92acb3dceb9, step: None, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_449026915b15, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_85ed755433d7, step: None, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_e5a38c894280, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_e5a38c894280_step), globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_c0902ba29c11, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_c9b21b4e896d, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_4dc1fa60cdf9, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_e382a9ca6fc8, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_18e17033d154, step: None, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_bf024d5112c3, step: None, globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_50976d94c05d, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_50976d94c05d_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8f6b9d358214, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_6bee46ec6726, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_ae224ab67846, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_12070b02595d, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_6bc112fd1abb, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_0d972a01a64d, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_3::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85900_45092_3::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_348f4f239ee8, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_3b8f06cfe4fe, step: None, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_b322c7d3ae59, step: None, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_08eeae167496, step: Some(ctb_wasm_sub_85900_43292_1::ChunkFns::f_08eeae167496_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_332ff1f852b1, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_774cb8cfe141, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_3::ChunkFns::f_d2ff3bad6aab, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_fb1ad65b2f5b, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_aff5cf9b4f39, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_2a08715399ac, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_169bfa658ff4, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_479644712411, step: None, globals: FN_371_GLOBALS, callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_991400c9c88c, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_9817a965a0ec, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_409_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_430_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_432_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_317_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_cbafb532cca0, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_cbafb532cca0_step), globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_00d25e39b88f, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_76cbde9a8b23, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_ece00e361bb4, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_a7d19e3810df, step: None, globals: FN_226_GLOBALS, callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_e13b809af8b1, step: None, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_56b27a332ff4, step: None, globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_433_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_199_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_fd9e0409c980, step: None, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_6362e11bfafa, step: None, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4ef3e3b8ebd8, step: None, globals: FN_195_GLOBALS, callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_fa43c9438152, step: None, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e7e883fa05d8, step: None, globals: FN_198_GLOBALS, callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_4479fda59898, step: None, globals: FN_215_GLOBALS, callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2e5391ad1289, step: None, globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_f45c77f4909a, step: None, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_2a2b0cd219a0, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_499785e7ae25, step: None, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_8508f495a593, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_05a0c0f4986b, step: None, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4b27aea61af1, step: None, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4e7126919961, step: None, globals: FN_171_GLOBALS, callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_3fb01d50efd9, step: None, globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d245ab493741, step: None, globals: FN_184_GLOBALS, callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0163ed8896fd, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_eeae4baea0c1, step: None, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_c1d1e315a1d9, step: None, globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2e175cfd2438, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_2::ChunkFns::f_ff8cce07e6e3, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_92defd2c8a24, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_02c14a525d55, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_2346723b447d, step: None, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_30baa171d09b, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_57f81e354adb, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_2c4dd4deba78, step: None, globals: FN_227_GLOBALS, callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_a633aa78ba0f, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_5c11e72c9404, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_4f10f66c4ee0, step: Some(ctb_wasm_sub_85900_15192_6::ChunkFns::f_4f10f66c4ee0_step), globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_6475fa024a46, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_68399f191b75, step: None, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_39a5a4c96503_step), globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_c5cf3b94cb66, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_e5b26d426dbc, step: None, globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_0896555f96e7, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d48593e491cb, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d48593e491cb, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_955d96cdd7c8, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_98d4f7574afc, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_e229e76db7ae, step: None, globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db_step), globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ec47cfe5c291, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_ec47cfe5c291_step), globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_d1715351e030, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_35e5a0863ba9, step: None, globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_0b4bb018ead0, step: None, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85900_43292::ChunkFns::f_8c824ccff6db_step), globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_be1ad7e373d1, step: None, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_5366ab87db95, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_51fd3caf619d, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_b082e27d0deb, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_d281692b140c, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_c322004ea546, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_597424b3b38b, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_b1fe8061a79c, step: None, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_a22b85ae0512, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_32405dfc774f, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_6f22b893bf56, step: None, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_69e2bd0846c6, step: None, globals: &[], callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_15192_6::ChunkFns::f_0d68db665d42, step: Some(ctb_wasm_sub_85900_15192_6::ChunkFns::f_0d68db665d42_step), globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_43292_2::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85900_43292_2::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8eedf44d32e7, step: None, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d29ee71b9e66, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_d29ee71b9e66_step), globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_423_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_43292::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_43292_1::ChunkFns::f_ef50be3052ea, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_443_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_04292_3::ChunkFns::f_3327380ff7c1, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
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
    (8590015101u128, [0x93, 0x08, 0xe6, 0x23, 0x7e, 0xc5, 0xcd, 0x03, 0x28, 0xed, 0x60, 0xbf, 0x04, 0x39, 0xe2, 0x89, 0x9b, 0x3a, 0xe5, 0x56, 0xeb, 0xdc, 0xaf, 0x92, 0x61, 0x0a, 0x47, 0x3b, 0x3e, 0x9b, 0x85, 0xa4]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_15192/l8590015101@l8590046253",
    accounting_version: 2u32,
    wasm_sha256: [0xef, 0xc4, 0x4f, 0xa9, 0x8f, 0x75, 0xee, 0x8d, 0xf5, 0x26, 0x7c, 0x85, 0x93, 0x5a, 0x19, 0x1d, 0xf0, 0x4f, 0xcc, 0x32, 0xda, 0xbf, 0x82, 0x7b, 0xf9, 0x05, 0x5f, 0x2c, 0x69, 0xa8, 0x16, 0x2f],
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
    let g1094: i32 = 256i32;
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
    vm.heap_ptr = g1094;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39, g40, g41, g42, g43, g44, g45, g46, g47, g48, g49, g50, g51, g52, g53, g54, g55, g56, g57, g58, g59, g60, g61, g62, g63, g64, g65, g66, g67, g68, g69, g70, g71, g72, g73, g74, g75, g76, g77, g78, g79, g80, g81, g82, g83, g84, g85, g86, g87, g88, g89, g90, g91, g92, g93, g94, g95, g96, g97, g98, g99, g100, g101, g102, g103, g104, g105, g106, g107, g108, g109, g110, g111, g112, g113, g114, g115, g116, g117, g118, g119, g120, g121, g122, g123, g124, g125, g126, g127, g128, g129, g130, g131, g132, g133, g134, g135, g136, g137, g138, g139, g140, g141, g142, g143, g144, g145, g146, g147, g148, g149, g150, g151, g152, g153, g154, g155, g156, g157, g158, g159, g160, g161, g162, g163, g164, g165, g166, g167, g168, g169, g170, g171, g172, g173, g174, g175, g176, g177, g178, g179, g180, g181, g182, g183, g184, g185, g186, g187, g188, g189, g190, g191, g192, g193, g194, g195, g196, g197, g198, g199, g200, g201, g202, g203, g204, g205, g206, g207, g208, g209, g210, g211, g212, g213, g214, g215, g216, g217, g218, g219, g220, g221, g222, g223, g224, g225, g226, g227, g228, g229, g230, g231, g232, g233, g234, g235, g236, g237, g238, g239, g240, g241, g242, g243, g244, g245, g246, g247, g248, g249, g250, g251, g252, g253, g254, g255, g256, g257, g258, g259, g260, g261, g262, g263, g264, g265, g266, g267, g268, g269, g270, g271, g272, g273, g274, g275, g276, g277, g278, g279, g280, g281, g282, g283, g284, g285, g286, g287, g288, g289, g290, g291, g292, g293, g294, g295, g296, g297, g298, g299, g300, g301, g302, g303, g304, g305, g306, g307, g308, g309, g310, g311, g312, g313, g314, g315, g316, g317, g318, g319, g320, g321, g322, g323, g324, g325, g326, g327, g328, g329, g330, g331, g332, g333, g334, g335, g336, g337, g338, g339, g340, g341, g342, g343, g344, g345, g346, g347, g348, g349, g350, g351, g352, g353, g354, g355, g356, g357, g358, g359, g360, g361, g362, g363, g364, g365, g366, g367, g368, g369, g370, g371, g372, g373, g374, g375, g376, g377, g378, g379, g380, g381, g382, g383, g384, g385, g386, g387, g388, g389, g390, g391, g392, g393, g394, g395, g396, g397, g398, g399, g400, g401, g402, g403, g404, g405, g406, g407, g408, g409, g410, g411, g412, g413, g414, g415, g416, g417, g418, g419, g420, g421, g422, g423, g424, g425, g426, g427, g428, g429, g430, g431, g432, g433, g434, g435, g436, g437, g438, g439, g440, g441, g442, g443, g444, g445, g446, g447, g448, g449, g450, g451, g452, g453, g454, g455, g456, g457, g458, g459, g460, g461, g462, g463, g464, g465, g466, g467, g468, g469, g470, g471, g472, g473, g474, g475, g476, g477, g478, g479, g480, g481, g482, g483, g484, g485, g486, g487, g488, g489, g490, g491, g492, g493, g494, g495, g496, g497, g498, g499, g500, g501, g502, g503, g504, g505, g506, g507, g508, g509, g510, g511, g512, g513, g514, g515, g516, g517, g518, g519, g520, g521, g522, g523, g524, g525, g526, g527, g528, g529, g530, g531, g532, g533, g534, g535, g536, g537, g538, g539, g540, g541, g542, g543, g544, g545, g546, g547, g548, g549, g550, g551, g552, g553, g554, g555, g556, g557, g558, g559, g560, g561, g562, g563, g564, g565, g566, g567, g568, g569, g570, g571, g572, g573, g574, g575, g576, g577, g578, g579, g580, g581, g582, g583, g584, g585, g586, g587, g588, g589, g590, g591, g592, g593, g594, g595, g596, g597, g598, g599, g600, g601, g602, g603, g604, g605, g606, g607, g608, g609, g610, g611, g612, g613, g614, g615, g616, g617, g618, g619, g620, g621, g622, g623, g624, g625, g626, g627, g628, g629, g630, g631, g632, g633, g634, g635, g636, g637, g638, g639, g640, g641, g642, g643, g644, g645, g646, g647, g648, g649, g650, g651, g652, g653, g654, g655, g656, g657, g658, g659, g660, g661, g662, g663, g664, g665, g666, g667, g668, g669, g670, g671, g672, g673, g674, g675, g676, g677, g678, g679, g680, g681, g682, g683, g684, g685, g686, g687, g688, g689, g690, g691, g692, g693, g694, g695, g696, g697, g698, g699, g700, g701, g702, g703, g704, g705, g706, g707, g708, g709, g710, g711, g712, g713, g714, g715, g716, g717, g718, g719, g720, g721, g722, g723, g724, g725, g726, g727, g728, g729, g730, g731, g732, g733, g734, g735, g736, g737, g738, g739, g740, g741, g742, g743, g744, g745, g746, g747, g748, g749, g750, g751, g752, g753, g754, g755, g756, g757, g758, g759, g760, g761, g762, g763, g764, g765, g766, g767, g768, g769, g770, g771, g772, g773, g774, g775, g776, g777, g778, g779, g780, g781, g782, g783, g784, g785, g786, g787, g788, g789, g790, g791, g792, g793, g794, g795, g796, g797, g798, g799, g800, g801, g802, g803, g804, g805, g806, g807, g808, g809, g810, g811, g812, g813, g814, g815, g816, g817, g818, g819, g820, g821, g822, g823, g824, g825, g826, g827, g828, g829, g830, g831, g832, g833, g834, g835, g836, g837, g838, g839, g840, g841, g842, g843, g844, g845, g846, g847, g848, g849, g850, g851, g852, g853, g854, g855, g856, g857, g858, g859, g860, g861, g862, g863, g864, g865, g866, g867, g868, g869, g870, g871, g872, g873, g874, g875, g876, g877, g878, g879, g880, g881, g882, g883, g884, g885, g886, g887, g888, g889, g890, g891, g892, g893, g894, g895, g896, g897, g898, g899, g900, g901, g902, g903, g904, g905, g906, g907, g908, g909, g910, g911, g912, g913, g914, g915, g916, g917, g918, g919, g920, g921, g922, g923, g924, g925, g926, g927, g928, g929, g930, g931, g932, g933, g934, g935, g936, g937, g938, g939, g940, g941, g942, g943, g944, g945, g946, g947, g948, g949, g950, g951, g952, g953, g954, g955, g956, g957, g958, g959, g960, g961, g962, g963, g964, g965, g966, g967, g968, g969, g970, g971, g972, g973, g974, g975, g976, g977, g978, g979, g980, g981, g982, g983, g984, g985, g986, g987, g988, g989, g990, g991, g992, g993, g994, g995, g996, g997, g998, g999, g1000, g1001, g1002, g1003, g1004, g1005, g1006, g1007, g1008, g1009, g1010, g1011, g1012, g1013, g1014, g1015, g1016, g1017, g1018, g1019, g1020, g1021, g1022, g1023, g1024, g1025, g1026, g1027, g1028, g1029, g1030, g1031, g1032, g1033, g1034, g1035, g1036, g1037, g1038, g1039, g1040, g1041, g1042, g1043, g1044, g1045, g1046, g1047, g1048, g1049, g1050, g1051, g1052, g1053, g1054, g1055, g1056, g1057, g1058, g1059, g1060, g1061, g1062, g1063, g1064, g1065, g1066, g1067, g1068, g1069, g1070, g1071, g1072, g1073, g1074, g1075, g1076, g1077, g1078, g1079, g1080, g1081, g1082, g1083, g1084, g1085, g1086, g1087, g1088, g1089, g1090, g1091, g1092, g1093];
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
            "__c_23" => self.vm.globals_i32.get(24usize).copied(),
            "__c_24" => self.vm.globals_i32.get(25usize).copied(),
            "__c_25" => self.vm.globals_i32.get(26usize).copied(),
            "__c_26" => self.vm.globals_i32.get(27usize).copied(),
            "__c_27" => self.vm.globals_i32.get(28usize).copied(),
            "__c_28" => self.vm.globals_i32.get(29usize).copied(),
            "__c_29" => self.vm.globals_i32.get(30usize).copied(),
            "__c_30" => self.vm.globals_i32.get(31usize).copied(),
            "__c_31" => self.vm.globals_i32.get(32usize).copied(),
            "__c_32" => self.vm.globals_i32.get(33usize).copied(),
            "__c_33" => self.vm.globals_i32.get(34usize).copied(),
            "__c_34" => self.vm.globals_i32.get(35usize).copied(),
            "__c_35" => self.vm.globals_i32.get(36usize).copied(),
            "__c_36" => self.vm.globals_i32.get(37usize).copied(),
            "__c_37" => self.vm.globals_i32.get(38usize).copied(),
            "__c_38" => self.vm.globals_i32.get(39usize).copied(),
            "__c_39" => self.vm.globals_i32.get(40usize).copied(),
            "__c_40" => self.vm.globals_i32.get(41usize).copied(),
            "__c_41" => self.vm.globals_i32.get(42usize).copied(),
            "__c_42" => self.vm.globals_i32.get(43usize).copied(),
            "__c_43" => self.vm.globals_i32.get(44usize).copied(),
            "__c_44" => self.vm.globals_i32.get(45usize).copied(),
            "__c_45" => self.vm.globals_i32.get(46usize).copied(),
            "__c_46" => self.vm.globals_i32.get(47usize).copied(),
            "__c_47" => self.vm.globals_i32.get(48usize).copied(),
            "__c_48" => self.vm.globals_i32.get(49usize).copied(),
            "__c_49" => self.vm.globals_i32.get(50usize).copied(),
            "__c_50" => self.vm.globals_i32.get(51usize).copied(),
            "__c_51" => self.vm.globals_i32.get(52usize).copied(),
            "__c_52" => self.vm.globals_i32.get(53usize).copied(),
            "__c_53" => self.vm.globals_i32.get(54usize).copied(),
            "__c_54" => self.vm.globals_i32.get(55usize).copied(),
            "__c_55" => self.vm.globals_i32.get(56usize).copied(),
            "__c_56" => self.vm.globals_i32.get(57usize).copied(),
            "__c_57" => self.vm.globals_i32.get(58usize).copied(),
            "__c_58" => self.vm.globals_i32.get(59usize).copied(),
            "__c_59" => self.vm.globals_i32.get(60usize).copied(),
            "__c_60" => self.vm.globals_i32.get(61usize).copied(),
            "__c_61" => self.vm.globals_i32.get(62usize).copied(),
            "__c_62" => self.vm.globals_i32.get(63usize).copied(),
            "__c_63" => self.vm.globals_i32.get(64usize).copied(),
            "__c_64" => self.vm.globals_i32.get(65usize).copied(),
            "__c_65" => self.vm.globals_i32.get(66usize).copied(),
            "__c_66" => self.vm.globals_i32.get(67usize).copied(),
            "__c_67" => self.vm.globals_i32.get(68usize).copied(),
            "__c_68" => self.vm.globals_i32.get(69usize).copied(),
            "__c_69" => self.vm.globals_i32.get(70usize).copied(),
            "__c_70" => self.vm.globals_i32.get(71usize).copied(),
            "__c_71" => self.vm.globals_i32.get(72usize).copied(),
            "__c_72" => self.vm.globals_i32.get(73usize).copied(),
            "__c_73" => self.vm.globals_i32.get(74usize).copied(),
            "__c_74" => self.vm.globals_i32.get(75usize).copied(),
            "__c_75" => self.vm.globals_i32.get(76usize).copied(),
            "__c_76" => self.vm.globals_i32.get(77usize).copied(),
            "__c_77" => self.vm.globals_i32.get(78usize).copied(),
            "__c_78" => self.vm.globals_i32.get(79usize).copied(),
            "__c_79" => self.vm.globals_i32.get(80usize).copied(),
            "__c_80" => self.vm.globals_i32.get(81usize).copied(),
            "__c_81" => self.vm.globals_i32.get(82usize).copied(),
            "__c_82" => self.vm.globals_i32.get(83usize).copied(),
            "__c_83" => self.vm.globals_i32.get(84usize).copied(),
            "__c_84" => self.vm.globals_i32.get(85usize).copied(),
            "__c_85" => self.vm.globals_i32.get(86usize).copied(),
            "__c_86" => self.vm.globals_i32.get(87usize).copied(),
            "__c_87" => self.vm.globals_i32.get(88usize).copied(),
            "__c_88" => self.vm.globals_i32.get(89usize).copied(),
            "__c_89" => self.vm.globals_i32.get(90usize).copied(),
            "__c_90" => self.vm.globals_i32.get(91usize).copied(),
            "__c_91" => self.vm.globals_i32.get(92usize).copied(),
            "__c_92" => self.vm.globals_i32.get(93usize).copied(),
            "__c_93" => self.vm.globals_i32.get(94usize).copied(),
            "__c_94" => self.vm.globals_i32.get(95usize).copied(),
            "__c_95" => self.vm.globals_i32.get(96usize).copied(),
            "__c_96" => self.vm.globals_i32.get(97usize).copied(),
            "__c_97" => self.vm.globals_i32.get(98usize).copied(),
            "__c_98" => self.vm.globals_i32.get(99usize).copied(),
            "__c_99" => self.vm.globals_i32.get(100usize).copied(),
            "__c_100" => self.vm.globals_i32.get(101usize).copied(),
            "__c_101" => self.vm.globals_i32.get(102usize).copied(),
            "__c_102" => self.vm.globals_i32.get(103usize).copied(),
            "__c_103" => self.vm.globals_i32.get(104usize).copied(),
            "__c_104" => self.vm.globals_i32.get(105usize).copied(),
            "__c_105" => self.vm.globals_i32.get(106usize).copied(),
            "__c_106" => self.vm.globals_i32.get(107usize).copied(),
            "__c_107" => self.vm.globals_i32.get(108usize).copied(),
            "__c_108" => self.vm.globals_i32.get(109usize).copied(),
            "__c_109" => self.vm.globals_i32.get(110usize).copied(),
            "__c_110" => self.vm.globals_i32.get(111usize).copied(),
            "__c_111" => self.vm.globals_i32.get(112usize).copied(),
            "__c_112" => self.vm.globals_i32.get(113usize).copied(),
            "__c_113" => self.vm.globals_i32.get(114usize).copied(),
            "__c_114" => self.vm.globals_i32.get(115usize).copied(),
            "__c_115" => self.vm.globals_i32.get(116usize).copied(),
            "__c_116" => self.vm.globals_i32.get(117usize).copied(),
            "__c_117" => self.vm.globals_i32.get(118usize).copied(),
            "__c_118" => self.vm.globals_i32.get(119usize).copied(),
            "__c_119" => self.vm.globals_i32.get(120usize).copied(),
            "__c_120" => self.vm.globals_i32.get(121usize).copied(),
            "__c_121" => self.vm.globals_i32.get(122usize).copied(),
            "__c_122" => self.vm.globals_i32.get(123usize).copied(),
            "__c_123" => self.vm.globals_i32.get(124usize).copied(),
            "__c_124" => self.vm.globals_i32.get(125usize).copied(),
            "__c_125" => self.vm.globals_i32.get(126usize).copied(),
            "__c_126" => self.vm.globals_i32.get(127usize).copied(),
            "__c_127" => self.vm.globals_i32.get(128usize).copied(),
            "__c_128" => self.vm.globals_i32.get(129usize).copied(),
            "__c_129" => self.vm.globals_i32.get(130usize).copied(),
            "__c_130" => self.vm.globals_i32.get(131usize).copied(),
            "__c_131" => self.vm.globals_i32.get(132usize).copied(),
            "__c_132" => self.vm.globals_i32.get(133usize).copied(),
            "__c_133" => self.vm.globals_i32.get(134usize).copied(),
            "__c_134" => self.vm.globals_i32.get(135usize).copied(),
            "__c_135" => self.vm.globals_i32.get(136usize).copied(),
            "__c_136" => self.vm.globals_i32.get(137usize).copied(),
            "__c_137" => self.vm.globals_i32.get(138usize).copied(),
            "__c_138" => self.vm.globals_i32.get(139usize).copied(),
            "__c_139" => self.vm.globals_i32.get(140usize).copied(),
            "__c_140" => self.vm.globals_i32.get(141usize).copied(),
            "__c_141" => self.vm.globals_i32.get(142usize).copied(),
            "__c_142" => self.vm.globals_i32.get(143usize).copied(),
            "__c_143" => self.vm.globals_i32.get(144usize).copied(),
            "__c_144" => self.vm.globals_i32.get(145usize).copied(),
            "__c_145" => self.vm.globals_i32.get(146usize).copied(),
            "__c_146" => self.vm.globals_i32.get(147usize).copied(),
            "__c_147" => self.vm.globals_i32.get(148usize).copied(),
            "__c_148" => self.vm.globals_i32.get(149usize).copied(),
            "__c_149" => self.vm.globals_i32.get(150usize).copied(),
            "__c_150" => self.vm.globals_i32.get(151usize).copied(),
            "__c_151" => self.vm.globals_i32.get(152usize).copied(),
            "__c_152" => self.vm.globals_i32.get(153usize).copied(),
            "__c_153" => self.vm.globals_i32.get(154usize).copied(),
            "__c_154" => self.vm.globals_i32.get(155usize).copied(),
            "__c_155" => self.vm.globals_i32.get(156usize).copied(),
            "__c_156" => self.vm.globals_i32.get(157usize).copied(),
            "__c_157" => self.vm.globals_i32.get(158usize).copied(),
            "__c_158" => self.vm.globals_i32.get(159usize).copied(),
            "__c_159" => self.vm.globals_i32.get(160usize).copied(),
            "__c_160" => self.vm.globals_i32.get(161usize).copied(),
            "__c_161" => self.vm.globals_i32.get(162usize).copied(),
            "__c_162" => self.vm.globals_i32.get(163usize).copied(),
            "__c_163" => self.vm.globals_i32.get(164usize).copied(),
            "__c_164" => self.vm.globals_i32.get(165usize).copied(),
            "__c_165" => self.vm.globals_i32.get(166usize).copied(),
            "__c_166" => self.vm.globals_i32.get(167usize).copied(),
            "__c_167" => self.vm.globals_i32.get(168usize).copied(),
            "__c_168" => self.vm.globals_i32.get(169usize).copied(),
            "__c_169" => self.vm.globals_i32.get(170usize).copied(),
            "__c_170" => self.vm.globals_i32.get(171usize).copied(),
            "__c_171" => self.vm.globals_i32.get(172usize).copied(),
            "__c_172" => self.vm.globals_i32.get(173usize).copied(),
            "__c_173" => self.vm.globals_i32.get(174usize).copied(),
            "__c_174" => self.vm.globals_i32.get(175usize).copied(),
            "__c_175" => self.vm.globals_i32.get(176usize).copied(),
            "__c_176" => self.vm.globals_i32.get(177usize).copied(),
            "__c_177" => self.vm.globals_i32.get(178usize).copied(),
            "__c_178" => self.vm.globals_i32.get(179usize).copied(),
            "__c_179" => self.vm.globals_i32.get(180usize).copied(),
            "__c_180" => self.vm.globals_i32.get(181usize).copied(),
            "__c_181" => self.vm.globals_i32.get(182usize).copied(),
            "__c_182" => self.vm.globals_i32.get(183usize).copied(),
            "__c_183" => self.vm.globals_i32.get(184usize).copied(),
            "__c_184" => self.vm.globals_i32.get(185usize).copied(),
            "__c_185" => self.vm.globals_i32.get(186usize).copied(),
            "__c_186" => self.vm.globals_i32.get(187usize).copied(),
            "__c_187" => self.vm.globals_i32.get(188usize).copied(),
            "__c_188" => self.vm.globals_i32.get(189usize).copied(),
            "__c_189" => self.vm.globals_i32.get(190usize).copied(),
            "__c_190" => self.vm.globals_i32.get(191usize).copied(),
            "__c_191" => self.vm.globals_i32.get(192usize).copied(),
            "__c_192" => self.vm.globals_i32.get(193usize).copied(),
            "__c_193" => self.vm.globals_i32.get(194usize).copied(),
            "__c_194" => self.vm.globals_i32.get(195usize).copied(),
            "__c_195" => self.vm.globals_i32.get(196usize).copied(),
            "__c_196" => self.vm.globals_i32.get(197usize).copied(),
            "__c_197" => self.vm.globals_i32.get(198usize).copied(),
            "__c_198" => self.vm.globals_i32.get(199usize).copied(),
            "__c_199" => self.vm.globals_i32.get(200usize).copied(),
            "__c_200" => self.vm.globals_i32.get(201usize).copied(),
            "__c_201" => self.vm.globals_i32.get(202usize).copied(),
            "__c_202" => self.vm.globals_i32.get(203usize).copied(),
            "__c_203" => self.vm.globals_i32.get(204usize).copied(),
            "__c_204" => self.vm.globals_i32.get(205usize).copied(),
            "__c_205" => self.vm.globals_i32.get(206usize).copied(),
            "__c_206" => self.vm.globals_i32.get(207usize).copied(),
            "__c_207" => self.vm.globals_i32.get(208usize).copied(),
            "__c_208" => self.vm.globals_i32.get(209usize).copied(),
            "__c_209" => self.vm.globals_i32.get(210usize).copied(),
            "__c_210" => self.vm.globals_i32.get(211usize).copied(),
            "__c_211" => self.vm.globals_i32.get(212usize).copied(),
            "__c_212" => self.vm.globals_i32.get(213usize).copied(),
            "__c_213" => self.vm.globals_i32.get(214usize).copied(),
            "__c_214" => self.vm.globals_i32.get(215usize).copied(),
            "__c_215" => self.vm.globals_i32.get(216usize).copied(),
            "__c_216" => self.vm.globals_i32.get(217usize).copied(),
            "__c_217" => self.vm.globals_i32.get(218usize).copied(),
            "__c_218" => self.vm.globals_i32.get(219usize).copied(),
            "__c_219" => self.vm.globals_i32.get(220usize).copied(),
            "__c_220" => self.vm.globals_i32.get(221usize).copied(),
            "__c_221" => self.vm.globals_i32.get(222usize).copied(),
            "__c_222" => self.vm.globals_i32.get(223usize).copied(),
            "__c_223" => self.vm.globals_i32.get(224usize).copied(),
            "__c_224" => self.vm.globals_i32.get(225usize).copied(),
            "__c_225" => self.vm.globals_i32.get(226usize).copied(),
            "__c_226" => self.vm.globals_i32.get(227usize).copied(),
            "__c_227" => self.vm.globals_i32.get(228usize).copied(),
            "__c_228" => self.vm.globals_i32.get(229usize).copied(),
            "__c_229" => self.vm.globals_i32.get(230usize).copied(),
            "__c_230" => self.vm.globals_i32.get(231usize).copied(),
            "__c_231" => self.vm.globals_i32.get(232usize).copied(),
            "__c_232" => self.vm.globals_i32.get(233usize).copied(),
            "__c_233" => self.vm.globals_i32.get(234usize).copied(),
            "__c_234" => self.vm.globals_i32.get(235usize).copied(),
            "__c_235" => self.vm.globals_i32.get(236usize).copied(),
            "__c_236" => self.vm.globals_i32.get(237usize).copied(),
            "__c_237" => self.vm.globals_i32.get(238usize).copied(),
            "__c_238" => self.vm.globals_i32.get(239usize).copied(),
            "__c_239" => self.vm.globals_i32.get(240usize).copied(),
            "__c_240" => self.vm.globals_i32.get(241usize).copied(),
            "__c_241" => self.vm.globals_i32.get(242usize).copied(),
            "__c_242" => self.vm.globals_i32.get(243usize).copied(),
            "__c_243" => self.vm.globals_i32.get(244usize).copied(),
            "__c_244" => self.vm.globals_i32.get(245usize).copied(),
            "__c_245" => self.vm.globals_i32.get(246usize).copied(),
            "__c_246" => self.vm.globals_i32.get(247usize).copied(),
            "__c_247" => self.vm.globals_i32.get(248usize).copied(),
            "__c_248" => self.vm.globals_i32.get(249usize).copied(),
            "__c_249" => self.vm.globals_i32.get(250usize).copied(),
            "__c_250" => self.vm.globals_i32.get(251usize).copied(),
            "__c_251" => self.vm.globals_i32.get(252usize).copied(),
            "__c_252" => self.vm.globals_i32.get(253usize).copied(),
            "__c_253" => self.vm.globals_i32.get(254usize).copied(),
            "__c_254" => self.vm.globals_i32.get(255usize).copied(),
            "__c_255" => self.vm.globals_i32.get(256usize).copied(),
            "__c_256" => self.vm.globals_i32.get(257usize).copied(),
            "__c_257" => self.vm.globals_i32.get(258usize).copied(),
            "__c_258" => self.vm.globals_i32.get(259usize).copied(),
            "__c_259" => self.vm.globals_i32.get(260usize).copied(),
            "__c_260" => self.vm.globals_i32.get(261usize).copied(),
            "__c_261" => self.vm.globals_i32.get(262usize).copied(),
            "__c_262" => self.vm.globals_i32.get(263usize).copied(),
            "__c_263" => self.vm.globals_i32.get(264usize).copied(),
            "__c_264" => self.vm.globals_i32.get(265usize).copied(),
            "__c_265" => self.vm.globals_i32.get(266usize).copied(),
            "__c_266" => self.vm.globals_i32.get(267usize).copied(),
            "__c_267" => self.vm.globals_i32.get(268usize).copied(),
            "__c_268" => self.vm.globals_i32.get(269usize).copied(),
            "__c_269" => self.vm.globals_i32.get(270usize).copied(),
            "__c_270" => self.vm.globals_i32.get(271usize).copied(),
            "__c_271" => self.vm.globals_i32.get(272usize).copied(),
            "__c_272" => self.vm.globals_i32.get(273usize).copied(),
            "__c_273" => self.vm.globals_i32.get(274usize).copied(),
            "__c_274" => self.vm.globals_i32.get(275usize).copied(),
            "__c_275" => self.vm.globals_i32.get(276usize).copied(),
            "__c_276" => self.vm.globals_i32.get(277usize).copied(),
            "__c_277" => self.vm.globals_i32.get(278usize).copied(),
            "__c_278" => self.vm.globals_i32.get(279usize).copied(),
            "__c_279" => self.vm.globals_i32.get(280usize).copied(),
            "__c_280" => self.vm.globals_i32.get(281usize).copied(),
            "__c_281" => self.vm.globals_i32.get(282usize).copied(),
            "__c_282" => self.vm.globals_i32.get(283usize).copied(),
            "__c_283" => self.vm.globals_i32.get(284usize).copied(),
            "__c_284" => self.vm.globals_i32.get(285usize).copied(),
            "__c_285" => self.vm.globals_i32.get(286usize).copied(),
            "__c_286" => self.vm.globals_i32.get(287usize).copied(),
            "__c_287" => self.vm.globals_i32.get(288usize).copied(),
            "__c_288" => self.vm.globals_i32.get(289usize).copied(),
            "__c_289" => self.vm.globals_i32.get(290usize).copied(),
            "__c_290" => self.vm.globals_i32.get(291usize).copied(),
            "__c_291" => self.vm.globals_i32.get(292usize).copied(),
            "__c_292" => self.vm.globals_i32.get(293usize).copied(),
            "__c_293" => self.vm.globals_i32.get(294usize).copied(),
            "__c_294" => self.vm.globals_i32.get(295usize).copied(),
            "__c_295" => self.vm.globals_i32.get(296usize).copied(),
            "__c_296" => self.vm.globals_i32.get(297usize).copied(),
            "__c_297" => self.vm.globals_i32.get(298usize).copied(),
            "__c_298" => self.vm.globals_i32.get(299usize).copied(),
            "__c_299" => self.vm.globals_i32.get(300usize).copied(),
            "__c_300" => self.vm.globals_i32.get(301usize).copied(),
            "__c_301" => self.vm.globals_i32.get(302usize).copied(),
            "__c_302" => self.vm.globals_i32.get(303usize).copied(),
            "__c_303" => self.vm.globals_i32.get(304usize).copied(),
            "__c_304" => self.vm.globals_i32.get(305usize).copied(),
            "__c_305" => self.vm.globals_i32.get(306usize).copied(),
            "__c_306" => self.vm.globals_i32.get(307usize).copied(),
            "__c_307" => self.vm.globals_i32.get(308usize).copied(),
            "__c_308" => self.vm.globals_i32.get(309usize).copied(),
            "__c_309" => self.vm.globals_i32.get(310usize).copied(),
            "__c_310" => self.vm.globals_i32.get(311usize).copied(),
            "__c_311" => self.vm.globals_i32.get(312usize).copied(),
            "__c_312" => self.vm.globals_i32.get(313usize).copied(),
            "__c_313" => self.vm.globals_i32.get(314usize).copied(),
            "__c_314" => self.vm.globals_i32.get(315usize).copied(),
            "__c_315" => self.vm.globals_i32.get(316usize).copied(),
            "__c_316" => self.vm.globals_i32.get(317usize).copied(),
            "__c_317" => self.vm.globals_i32.get(318usize).copied(),
            "__c_318" => self.vm.globals_i32.get(319usize).copied(),
            "__c_319" => self.vm.globals_i32.get(320usize).copied(),
            "__c_320" => self.vm.globals_i32.get(321usize).copied(),
            "__c_321" => self.vm.globals_i32.get(322usize).copied(),
            "__c_322" => self.vm.globals_i32.get(323usize).copied(),
            "__c_323" => self.vm.globals_i32.get(324usize).copied(),
            "__c_324" => self.vm.globals_i32.get(325usize).copied(),
            "__c_325" => self.vm.globals_i32.get(326usize).copied(),
            "__c_326" => self.vm.globals_i32.get(327usize).copied(),
            "__c_327" => self.vm.globals_i32.get(328usize).copied(),
            "__c_328" => self.vm.globals_i32.get(329usize).copied(),
            "__c_329" => self.vm.globals_i32.get(330usize).copied(),
            "__c_330" => self.vm.globals_i32.get(331usize).copied(),
            "__c_331" => self.vm.globals_i32.get(332usize).copied(),
            "__c_332" => self.vm.globals_i32.get(333usize).copied(),
            "__c_333" => self.vm.globals_i32.get(334usize).copied(),
            "__c_334" => self.vm.globals_i32.get(335usize).copied(),
            "__c_335" => self.vm.globals_i32.get(336usize).copied(),
            "__c_336" => self.vm.globals_i32.get(337usize).copied(),
            "__c_337" => self.vm.globals_i32.get(338usize).copied(),
            "__c_338" => self.vm.globals_i32.get(339usize).copied(),
            "__c_339" => self.vm.globals_i32.get(340usize).copied(),
            "__c_340" => self.vm.globals_i32.get(341usize).copied(),
            "__c_341" => self.vm.globals_i32.get(342usize).copied(),
            "__c_342" => self.vm.globals_i32.get(343usize).copied(),
            "__c_343" => self.vm.globals_i32.get(344usize).copied(),
            "__c_344" => self.vm.globals_i32.get(345usize).copied(),
            "__c_345" => self.vm.globals_i32.get(346usize).copied(),
            "__c_346" => self.vm.globals_i32.get(347usize).copied(),
            "__c_347" => self.vm.globals_i32.get(348usize).copied(),
            "__c_348" => self.vm.globals_i32.get(349usize).copied(),
            "__c_349" => self.vm.globals_i32.get(350usize).copied(),
            "__c_350" => self.vm.globals_i32.get(351usize).copied(),
            "__c_351" => self.vm.globals_i32.get(352usize).copied(),
            "__c_352" => self.vm.globals_i32.get(353usize).copied(),
            "__c_353" => self.vm.globals_i32.get(354usize).copied(),
            "__c_354" => self.vm.globals_i32.get(355usize).copied(),
            "__c_355" => self.vm.globals_i32.get(356usize).copied(),
            "__c_356" => self.vm.globals_i32.get(357usize).copied(),
            "__c_357" => self.vm.globals_i32.get(358usize).copied(),
            "__c_358" => self.vm.globals_i32.get(359usize).copied(),
            "__c_359" => self.vm.globals_i32.get(360usize).copied(),
            "__c_360" => self.vm.globals_i32.get(361usize).copied(),
            "__c_361" => self.vm.globals_i32.get(362usize).copied(),
            "__c_362" => self.vm.globals_i32.get(363usize).copied(),
            "__c_363" => self.vm.globals_i32.get(364usize).copied(),
            "__c_364" => self.vm.globals_i32.get(365usize).copied(),
            "__c_365" => self.vm.globals_i32.get(366usize).copied(),
            "__c_366" => self.vm.globals_i32.get(367usize).copied(),
            "__c_367" => self.vm.globals_i32.get(368usize).copied(),
            "__c_368" => self.vm.globals_i32.get(369usize).copied(),
            "__c_369" => self.vm.globals_i32.get(370usize).copied(),
            "__c_370" => self.vm.globals_i32.get(371usize).copied(),
            "__c_371" => self.vm.globals_i32.get(372usize).copied(),
            "__c_372" => self.vm.globals_i32.get(373usize).copied(),
            "__c_373" => self.vm.globals_i32.get(374usize).copied(),
            "__c_374" => self.vm.globals_i32.get(375usize).copied(),
            "__c_375" => self.vm.globals_i32.get(376usize).copied(),
            "__c_376" => self.vm.globals_i32.get(377usize).copied(),
            "__c_377" => self.vm.globals_i32.get(378usize).copied(),
            "__c_378" => self.vm.globals_i32.get(379usize).copied(),
            "__c_379" => self.vm.globals_i32.get(380usize).copied(),
            "__c_380" => self.vm.globals_i32.get(381usize).copied(),
            "__c_381" => self.vm.globals_i32.get(382usize).copied(),
            "__c_382" => self.vm.globals_i32.get(383usize).copied(),
            "__c_383" => self.vm.globals_i32.get(384usize).copied(),
            "__c_384" => self.vm.globals_i32.get(385usize).copied(),
            "__c_385" => self.vm.globals_i32.get(386usize).copied(),
            "__c_386" => self.vm.globals_i32.get(387usize).copied(),
            "__c_387" => self.vm.globals_i32.get(388usize).copied(),
            "__c_388" => self.vm.globals_i32.get(389usize).copied(),
            "__c_389" => self.vm.globals_i32.get(390usize).copied(),
            "__c_390" => self.vm.globals_i32.get(391usize).copied(),
            "__c_391" => self.vm.globals_i32.get(392usize).copied(),
            "__c_392" => self.vm.globals_i32.get(393usize).copied(),
            "__c_393" => self.vm.globals_i32.get(394usize).copied(),
            "__c_394" => self.vm.globals_i32.get(395usize).copied(),
            "__c_395" => self.vm.globals_i32.get(396usize).copied(),
            "__c_396" => self.vm.globals_i32.get(397usize).copied(),
            "__c_397" => self.vm.globals_i32.get(398usize).copied(),
            "__c_398" => self.vm.globals_i32.get(399usize).copied(),
            "__c_399" => self.vm.globals_i32.get(400usize).copied(),
            "__c_400" => self.vm.globals_i32.get(401usize).copied(),
            "__c_401" => self.vm.globals_i32.get(402usize).copied(),
            "__c_402" => self.vm.globals_i32.get(403usize).copied(),
            "__c_403" => self.vm.globals_i32.get(404usize).copied(),
            "__c_404" => self.vm.globals_i32.get(405usize).copied(),
            "__c_405" => self.vm.globals_i32.get(406usize).copied(),
            "__c_406" => self.vm.globals_i32.get(407usize).copied(),
            "__c_407" => self.vm.globals_i32.get(408usize).copied(),
            "__c_408" => self.vm.globals_i32.get(409usize).copied(),
            "__c_409" => self.vm.globals_i32.get(410usize).copied(),
            "__c_410" => self.vm.globals_i32.get(411usize).copied(),
            "__c_411" => self.vm.globals_i32.get(412usize).copied(),
            "__c_412" => self.vm.globals_i32.get(413usize).copied(),
            "__c_413" => self.vm.globals_i32.get(414usize).copied(),
            "__c_414" => self.vm.globals_i32.get(415usize).copied(),
            "__c_415" => self.vm.globals_i32.get(416usize).copied(),
            "__c_416" => self.vm.globals_i32.get(417usize).copied(),
            "__c_417" => self.vm.globals_i32.get(418usize).copied(),
            "__c_418" => self.vm.globals_i32.get(419usize).copied(),
            "__c_419" => self.vm.globals_i32.get(420usize).copied(),
            "__c_420" => self.vm.globals_i32.get(421usize).copied(),
            "__c_421" => self.vm.globals_i32.get(422usize).copied(),
            "__c_422" => self.vm.globals_i32.get(423usize).copied(),
            "__c_423" => self.vm.globals_i32.get(424usize).copied(),
            "__c_424" => self.vm.globals_i32.get(425usize).copied(),
            "__c_425" => self.vm.globals_i32.get(426usize).copied(),
            "__c_426" => self.vm.globals_i32.get(427usize).copied(),
            "__c_427" => self.vm.globals_i32.get(428usize).copied(),
            "__c_428" => self.vm.globals_i32.get(429usize).copied(),
            "__c_429" => self.vm.globals_i32.get(430usize).copied(),
            "__c_430" => self.vm.globals_i32.get(431usize).copied(),
            "__c_431" => self.vm.globals_i32.get(432usize).copied(),
            "__c_432" => self.vm.globals_i32.get(433usize).copied(),
            "__c_433" => self.vm.globals_i32.get(434usize).copied(),
            "__c_434" => self.vm.globals_i32.get(435usize).copied(),
            "__c_435" => self.vm.globals_i32.get(436usize).copied(),
            "__c_436" => self.vm.globals_i32.get(437usize).copied(),
            "__c_437" => self.vm.globals_i32.get(438usize).copied(),
            "__c_438" => self.vm.globals_i32.get(439usize).copied(),
            "__c_439" => self.vm.globals_i32.get(440usize).copied(),
            "__c_440" => self.vm.globals_i32.get(441usize).copied(),
            "__c_441" => self.vm.globals_i32.get(442usize).copied(),
            "__c_442" => self.vm.globals_i32.get(443usize).copied(),
            "__c_443" => self.vm.globals_i32.get(444usize).copied(),
            "__c_444" => self.vm.globals_i32.get(445usize).copied(),
            "__c_445" => self.vm.globals_i32.get(446usize).copied(),
            "__c_446" => self.vm.globals_i32.get(447usize).copied(),
            "__c_447" => self.vm.globals_i32.get(448usize).copied(),
            "__c_448" => self.vm.globals_i32.get(449usize).copied(),
            "__c_449" => self.vm.globals_i32.get(450usize).copied(),
            "__c_450" => self.vm.globals_i32.get(451usize).copied(),
            "__c_451" => self.vm.globals_i32.get(452usize).copied(),
            "__c_452" => self.vm.globals_i32.get(453usize).copied(),
            "__c_453" => self.vm.globals_i32.get(454usize).copied(),
            "__c_454" => self.vm.globals_i32.get(455usize).copied(),
            "__c_455" => self.vm.globals_i32.get(456usize).copied(),
            "__c_456" => self.vm.globals_i32.get(457usize).copied(),
            "__c_457" => self.vm.globals_i32.get(458usize).copied(),
            "__c_458" => self.vm.globals_i32.get(459usize).copied(),
            "__c_459" => self.vm.globals_i32.get(460usize).copied(),
            "__c_460" => self.vm.globals_i32.get(461usize).copied(),
            "__c_461" => self.vm.globals_i32.get(462usize).copied(),
            "__c_462" => self.vm.globals_i32.get(463usize).copied(),
            "__c_463" => self.vm.globals_i32.get(464usize).copied(),
            "__c_464" => self.vm.globals_i32.get(465usize).copied(),
            "__c_465" => self.vm.globals_i32.get(466usize).copied(),
            "__c_466" => self.vm.globals_i32.get(467usize).copied(),
            "__c_467" => self.vm.globals_i32.get(468usize).copied(),
            "__c_468" => self.vm.globals_i32.get(469usize).copied(),
            "__c_469" => self.vm.globals_i32.get(470usize).copied(),
            "__c_470" => self.vm.globals_i32.get(471usize).copied(),
            "__c_471" => self.vm.globals_i32.get(472usize).copied(),
            "__c_472" => self.vm.globals_i32.get(473usize).copied(),
            "__c_473" => self.vm.globals_i32.get(474usize).copied(),
            "__c_474" => self.vm.globals_i32.get(475usize).copied(),
            "__c_475" => self.vm.globals_i32.get(476usize).copied(),
            "__c_476" => self.vm.globals_i32.get(477usize).copied(),
            "__c_477" => self.vm.globals_i32.get(478usize).copied(),
            "__c_478" => self.vm.globals_i32.get(479usize).copied(),
            "__c_479" => self.vm.globals_i32.get(480usize).copied(),
            "__c_480" => self.vm.globals_i32.get(481usize).copied(),
            "__c_481" => self.vm.globals_i32.get(482usize).copied(),
            "__c_482" => self.vm.globals_i32.get(483usize).copied(),
            "__c_483" => self.vm.globals_i32.get(484usize).copied(),
            "__c_484" => self.vm.globals_i32.get(485usize).copied(),
            "__c_485" => self.vm.globals_i32.get(486usize).copied(),
            "__c_486" => self.vm.globals_i32.get(487usize).copied(),
            "__c_487" => self.vm.globals_i32.get(488usize).copied(),
            "__c_488" => self.vm.globals_i32.get(489usize).copied(),
            "__c_489" => self.vm.globals_i32.get(490usize).copied(),
            "__c_490" => self.vm.globals_i32.get(491usize).copied(),
            "__c_491" => self.vm.globals_i32.get(492usize).copied(),
            "__c_492" => self.vm.globals_i32.get(493usize).copied(),
            "__c_493" => self.vm.globals_i32.get(494usize).copied(),
            "__c_494" => self.vm.globals_i32.get(495usize).copied(),
            "__c_495" => self.vm.globals_i32.get(496usize).copied(),
            "__c_496" => self.vm.globals_i32.get(497usize).copied(),
            "__c_497" => self.vm.globals_i32.get(498usize).copied(),
            "__c_498" => self.vm.globals_i32.get(499usize).copied(),
            "__c_499" => self.vm.globals_i32.get(500usize).copied(),
            "__c_500" => self.vm.globals_i32.get(501usize).copied(),
            "__c_501" => self.vm.globals_i32.get(502usize).copied(),
            "__c_502" => self.vm.globals_i32.get(503usize).copied(),
            "__c_503" => self.vm.globals_i32.get(504usize).copied(),
            "__c_504" => self.vm.globals_i32.get(505usize).copied(),
            "__c_505" => self.vm.globals_i32.get(506usize).copied(),
            "__c_506" => self.vm.globals_i32.get(507usize).copied(),
            "__c_507" => self.vm.globals_i32.get(508usize).copied(),
            "__c_508" => self.vm.globals_i32.get(509usize).copied(),
            "__c_509" => self.vm.globals_i32.get(510usize).copied(),
            "__c_510" => self.vm.globals_i32.get(511usize).copied(),
            "__c_511" => self.vm.globals_i32.get(512usize).copied(),
            "__c_512" => self.vm.globals_i32.get(513usize).copied(),
            "__c_513" => self.vm.globals_i32.get(514usize).copied(),
            "__c_514" => self.vm.globals_i32.get(515usize).copied(),
            "__c_515" => self.vm.globals_i32.get(516usize).copied(),
            "__c_516" => self.vm.globals_i32.get(517usize).copied(),
            "__c_517" => self.vm.globals_i32.get(518usize).copied(),
            "__c_518" => self.vm.globals_i32.get(519usize).copied(),
            "__c_519" => self.vm.globals_i32.get(520usize).copied(),
            "__c_520" => self.vm.globals_i32.get(521usize).copied(),
            "__c_521" => self.vm.globals_i32.get(522usize).copied(),
            "__c_522" => self.vm.globals_i32.get(523usize).copied(),
            "__c_523" => self.vm.globals_i32.get(524usize).copied(),
            "__c_524" => self.vm.globals_i32.get(525usize).copied(),
            "__c_525" => self.vm.globals_i32.get(526usize).copied(),
            "__c_526" => self.vm.globals_i32.get(527usize).copied(),
            "__c_527" => self.vm.globals_i32.get(528usize).copied(),
            "__c_528" => self.vm.globals_i32.get(529usize).copied(),
            "__c_529" => self.vm.globals_i32.get(530usize).copied(),
            "__c_530" => self.vm.globals_i32.get(531usize).copied(),
            "__c_531" => self.vm.globals_i32.get(532usize).copied(),
            "__c_532" => self.vm.globals_i32.get(533usize).copied(),
            "__c_533" => self.vm.globals_i32.get(534usize).copied(),
            "__c_534" => self.vm.globals_i32.get(535usize).copied(),
            "__c_535" => self.vm.globals_i32.get(536usize).copied(),
            "__c_536" => self.vm.globals_i32.get(537usize).copied(),
            "__c_537" => self.vm.globals_i32.get(538usize).copied(),
            "__c_538" => self.vm.globals_i32.get(539usize).copied(),
            "__c_539" => self.vm.globals_i32.get(540usize).copied(),
            "__c_540" => self.vm.globals_i32.get(541usize).copied(),
            "__c_541" => self.vm.globals_i32.get(542usize).copied(),
            "__c_542" => self.vm.globals_i32.get(543usize).copied(),
            "__c_543" => self.vm.globals_i32.get(544usize).copied(),
            "__c_544" => self.vm.globals_i32.get(545usize).copied(),
            "__c_545" => self.vm.globals_i32.get(546usize).copied(),
            "__c_546" => self.vm.globals_i32.get(547usize).copied(),
            "__c_547" => self.vm.globals_i32.get(548usize).copied(),
            "__c_548" => self.vm.globals_i32.get(549usize).copied(),
            "__c_549" => self.vm.globals_i32.get(550usize).copied(),
            "__c_550" => self.vm.globals_i32.get(551usize).copied(),
            "__c_551" => self.vm.globals_i32.get(552usize).copied(),
            "__c_552" => self.vm.globals_i32.get(553usize).copied(),
            "__c_553" => self.vm.globals_i32.get(554usize).copied(),
            "__c_554" => self.vm.globals_i32.get(555usize).copied(),
            "__c_555" => self.vm.globals_i32.get(556usize).copied(),
            "__c_556" => self.vm.globals_i32.get(557usize).copied(),
            "__c_557" => self.vm.globals_i32.get(558usize).copied(),
            "__c_558" => self.vm.globals_i32.get(559usize).copied(),
            "__c_559" => self.vm.globals_i32.get(560usize).copied(),
            "__c_560" => self.vm.globals_i32.get(561usize).copied(),
            "__c_561" => self.vm.globals_i32.get(562usize).copied(),
            "__c_562" => self.vm.globals_i32.get(563usize).copied(),
            "__c_563" => self.vm.globals_i32.get(564usize).copied(),
            "__c_564" => self.vm.globals_i32.get(565usize).copied(),
            "__c_565" => self.vm.globals_i32.get(566usize).copied(),
            "__c_566" => self.vm.globals_i32.get(567usize).copied(),
            "__c_567" => self.vm.globals_i32.get(568usize).copied(),
            "__c_568" => self.vm.globals_i32.get(569usize).copied(),
            "__c_569" => self.vm.globals_i32.get(570usize).copied(),
            "__c_570" => self.vm.globals_i32.get(571usize).copied(),
            "__c_571" => self.vm.globals_i32.get(572usize).copied(),
            "__c_572" => self.vm.globals_i32.get(573usize).copied(),
            "__c_573" => self.vm.globals_i32.get(574usize).copied(),
            "__c_574" => self.vm.globals_i32.get(575usize).copied(),
            "__c_575" => self.vm.globals_i32.get(576usize).copied(),
            "__c_576" => self.vm.globals_i32.get(577usize).copied(),
            "__c_577" => self.vm.globals_i32.get(578usize).copied(),
            "__c_578" => self.vm.globals_i32.get(579usize).copied(),
            "__c_579" => self.vm.globals_i32.get(580usize).copied(),
            "__c_580" => self.vm.globals_i32.get(581usize).copied(),
            "__c_581" => self.vm.globals_i32.get(582usize).copied(),
            "__c_582" => self.vm.globals_i32.get(583usize).copied(),
            "__c_583" => self.vm.globals_i32.get(584usize).copied(),
            "__c_584" => self.vm.globals_i32.get(585usize).copied(),
            "__c_585" => self.vm.globals_i32.get(586usize).copied(),
            "__c_586" => self.vm.globals_i32.get(587usize).copied(),
            "__c_587" => self.vm.globals_i32.get(588usize).copied(),
            "__c_588" => self.vm.globals_i32.get(589usize).copied(),
            "__c_589" => self.vm.globals_i32.get(590usize).copied(),
            "__c_590" => self.vm.globals_i32.get(591usize).copied(),
            "__c_591" => self.vm.globals_i32.get(592usize).copied(),
            "__c_592" => self.vm.globals_i32.get(593usize).copied(),
            "__c_593" => self.vm.globals_i32.get(594usize).copied(),
            "__c_594" => self.vm.globals_i32.get(595usize).copied(),
            "__c_595" => self.vm.globals_i32.get(596usize).copied(),
            "__c_596" => self.vm.globals_i32.get(597usize).copied(),
            "__c_597" => self.vm.globals_i32.get(598usize).copied(),
            "__c_598" => self.vm.globals_i32.get(599usize).copied(),
            "__c_599" => self.vm.globals_i32.get(600usize).copied(),
            "__c_600" => self.vm.globals_i32.get(601usize).copied(),
            "__c_601" => self.vm.globals_i32.get(602usize).copied(),
            "__c_602" => self.vm.globals_i32.get(603usize).copied(),
            "__c_603" => self.vm.globals_i32.get(604usize).copied(),
            "__c_604" => self.vm.globals_i32.get(605usize).copied(),
            "__c_605" => self.vm.globals_i32.get(606usize).copied(),
            "__c_606" => self.vm.globals_i32.get(607usize).copied(),
            "__c_607" => self.vm.globals_i32.get(608usize).copied(),
            "__c_608" => self.vm.globals_i32.get(609usize).copied(),
            "__c_609" => self.vm.globals_i32.get(610usize).copied(),
            "__c_610" => self.vm.globals_i32.get(611usize).copied(),
            "__c_611" => self.vm.globals_i32.get(612usize).copied(),
            "__c_612" => self.vm.globals_i32.get(613usize).copied(),
            "__c_613" => self.vm.globals_i32.get(614usize).copied(),
            "__c_614" => self.vm.globals_i32.get(615usize).copied(),
            "__c_615" => self.vm.globals_i32.get(616usize).copied(),
            "__c_616" => self.vm.globals_i32.get(617usize).copied(),
            "__c_617" => self.vm.globals_i32.get(618usize).copied(),
            "__c_618" => self.vm.globals_i32.get(619usize).copied(),
            "__c_619" => self.vm.globals_i32.get(620usize).copied(),
            "__c_620" => self.vm.globals_i32.get(621usize).copied(),
            "__c_621" => self.vm.globals_i32.get(622usize).copied(),
            "__c_622" => self.vm.globals_i32.get(623usize).copied(),
            "__c_623" => self.vm.globals_i32.get(624usize).copied(),
            "__c_624" => self.vm.globals_i32.get(625usize).copied(),
            "__c_625" => self.vm.globals_i32.get(626usize).copied(),
            "__c_626" => self.vm.globals_i32.get(627usize).copied(),
            "__c_627" => self.vm.globals_i32.get(628usize).copied(),
            "__c_628" => self.vm.globals_i32.get(629usize).copied(),
            "__c_629" => self.vm.globals_i32.get(630usize).copied(),
            "__c_630" => self.vm.globals_i32.get(631usize).copied(),
            "__c_631" => self.vm.globals_i32.get(632usize).copied(),
            "__c_632" => self.vm.globals_i32.get(633usize).copied(),
            "__c_633" => self.vm.globals_i32.get(634usize).copied(),
            "__c_634" => self.vm.globals_i32.get(635usize).copied(),
            "__c_635" => self.vm.globals_i32.get(636usize).copied(),
            "__c_636" => self.vm.globals_i32.get(637usize).copied(),
            "__c_637" => self.vm.globals_i32.get(638usize).copied(),
            "__c_638" => self.vm.globals_i32.get(639usize).copied(),
            "__c_639" => self.vm.globals_i32.get(640usize).copied(),
            "__c_640" => self.vm.globals_i32.get(641usize).copied(),
            "__c_641" => self.vm.globals_i32.get(642usize).copied(),
            "__c_642" => self.vm.globals_i32.get(643usize).copied(),
            "__c_643" => self.vm.globals_i32.get(644usize).copied(),
            "__c_644" => self.vm.globals_i32.get(645usize).copied(),
            "__c_645" => self.vm.globals_i32.get(646usize).copied(),
            "__c_646" => self.vm.globals_i32.get(647usize).copied(),
            "__c_647" => self.vm.globals_i32.get(648usize).copied(),
            "__c_648" => self.vm.globals_i32.get(649usize).copied(),
            "__c_649" => self.vm.globals_i32.get(650usize).copied(),
            "__c_650" => self.vm.globals_i32.get(651usize).copied(),
            "__c_651" => self.vm.globals_i32.get(652usize).copied(),
            "__c_652" => self.vm.globals_i32.get(653usize).copied(),
            "__c_653" => self.vm.globals_i32.get(654usize).copied(),
            "__c_654" => self.vm.globals_i32.get(655usize).copied(),
            "__c_655" => self.vm.globals_i32.get(656usize).copied(),
            "__c_656" => self.vm.globals_i32.get(657usize).copied(),
            "__c_657" => self.vm.globals_i32.get(658usize).copied(),
            "__c_658" => self.vm.globals_i32.get(659usize).copied(),
            "__c_659" => self.vm.globals_i32.get(660usize).copied(),
            "__c_660" => self.vm.globals_i32.get(661usize).copied(),
            "__c_661" => self.vm.globals_i32.get(662usize).copied(),
            "__c_662" => self.vm.globals_i32.get(663usize).copied(),
            "__c_663" => self.vm.globals_i32.get(664usize).copied(),
            "__c_664" => self.vm.globals_i32.get(665usize).copied(),
            "__c_665" => self.vm.globals_i32.get(666usize).copied(),
            "__c_666" => self.vm.globals_i32.get(667usize).copied(),
            "__c_667" => self.vm.globals_i32.get(668usize).copied(),
            "__c_668" => self.vm.globals_i32.get(669usize).copied(),
            "__c_669" => self.vm.globals_i32.get(670usize).copied(),
            "__c_670" => self.vm.globals_i32.get(671usize).copied(),
            "__c_671" => self.vm.globals_i32.get(672usize).copied(),
            "__c_672" => self.vm.globals_i32.get(673usize).copied(),
            "__c_673" => self.vm.globals_i32.get(674usize).copied(),
            "__c_674" => self.vm.globals_i32.get(675usize).copied(),
            "__c_675" => self.vm.globals_i32.get(676usize).copied(),
            "__c_676" => self.vm.globals_i32.get(677usize).copied(),
            "__c_677" => self.vm.globals_i32.get(678usize).copied(),
            "__c_678" => self.vm.globals_i32.get(679usize).copied(),
            "__c_679" => self.vm.globals_i32.get(680usize).copied(),
            "__c_680" => self.vm.globals_i32.get(681usize).copied(),
            "__c_681" => self.vm.globals_i32.get(682usize).copied(),
            "__c_682" => self.vm.globals_i32.get(683usize).copied(),
            "__c_683" => self.vm.globals_i32.get(684usize).copied(),
            "__c_684" => self.vm.globals_i32.get(685usize).copied(),
            "__c_685" => self.vm.globals_i32.get(686usize).copied(),
            "__c_686" => self.vm.globals_i32.get(687usize).copied(),
            "__c_687" => self.vm.globals_i32.get(688usize).copied(),
            "__c_688" => self.vm.globals_i32.get(689usize).copied(),
            "__c_689" => self.vm.globals_i32.get(690usize).copied(),
            "__c_690" => self.vm.globals_i32.get(691usize).copied(),
            "__c_691" => self.vm.globals_i32.get(692usize).copied(),
            "__c_692" => self.vm.globals_i32.get(693usize).copied(),
            "__c_693" => self.vm.globals_i32.get(694usize).copied(),
            "__c_694" => self.vm.globals_i32.get(695usize).copied(),
            "__c_695" => self.vm.globals_i32.get(696usize).copied(),
            "__c_696" => self.vm.globals_i32.get(697usize).copied(),
            "__c_697" => self.vm.globals_i32.get(698usize).copied(),
            "__c_698" => self.vm.globals_i32.get(699usize).copied(),
            "__c_699" => self.vm.globals_i32.get(700usize).copied(),
            "__c_700" => self.vm.globals_i32.get(701usize).copied(),
            "__c_701" => self.vm.globals_i32.get(702usize).copied(),
            "__c_702" => self.vm.globals_i32.get(703usize).copied(),
            "__c_703" => self.vm.globals_i32.get(704usize).copied(),
            "__c_704" => self.vm.globals_i32.get(705usize).copied(),
            "__c_705" => self.vm.globals_i32.get(706usize).copied(),
            "__c_706" => self.vm.globals_i32.get(707usize).copied(),
            "__c_707" => self.vm.globals_i32.get(708usize).copied(),
            "__c_708" => self.vm.globals_i32.get(709usize).copied(),
            "__c_709" => self.vm.globals_i32.get(710usize).copied(),
            "__c_710" => self.vm.globals_i32.get(711usize).copied(),
            "__c_711" => self.vm.globals_i32.get(712usize).copied(),
            "__c_712" => self.vm.globals_i32.get(713usize).copied(),
            "__c_713" => self.vm.globals_i32.get(714usize).copied(),
            "__c_714" => self.vm.globals_i32.get(715usize).copied(),
            "__c_715" => self.vm.globals_i32.get(716usize).copied(),
            "__c_716" => self.vm.globals_i32.get(717usize).copied(),
            "__c_717" => self.vm.globals_i32.get(718usize).copied(),
            "__c_718" => self.vm.globals_i32.get(719usize).copied(),
            "__c_719" => self.vm.globals_i32.get(720usize).copied(),
            "__c_720" => self.vm.globals_i32.get(721usize).copied(),
            "__c_721" => self.vm.globals_i32.get(722usize).copied(),
            "__c_722" => self.vm.globals_i32.get(723usize).copied(),
            "__c_723" => self.vm.globals_i32.get(724usize).copied(),
            "__c_724" => self.vm.globals_i32.get(725usize).copied(),
            "__c_725" => self.vm.globals_i32.get(726usize).copied(),
            "__c_726" => self.vm.globals_i32.get(727usize).copied(),
            "__c_727" => self.vm.globals_i32.get(728usize).copied(),
            "__c_728" => self.vm.globals_i32.get(729usize).copied(),
            "__c_729" => self.vm.globals_i32.get(730usize).copied(),
            "__c_730" => self.vm.globals_i32.get(731usize).copied(),
            "__c_731" => self.vm.globals_i32.get(732usize).copied(),
            "__c_732" => self.vm.globals_i32.get(733usize).copied(),
            "__c_733" => self.vm.globals_i32.get(734usize).copied(),
            "__c_734" => self.vm.globals_i32.get(735usize).copied(),
            "__c_735" => self.vm.globals_i32.get(736usize).copied(),
            "__c_736" => self.vm.globals_i32.get(737usize).copied(),
            "__c_737" => self.vm.globals_i32.get(738usize).copied(),
            "__c_738" => self.vm.globals_i32.get(739usize).copied(),
            "__c_739" => self.vm.globals_i32.get(740usize).copied(),
            "__c_740" => self.vm.globals_i32.get(741usize).copied(),
            "__c_741" => self.vm.globals_i32.get(742usize).copied(),
            "__c_742" => self.vm.globals_i32.get(743usize).copied(),
            "__c_743" => self.vm.globals_i32.get(744usize).copied(),
            "__c_744" => self.vm.globals_i32.get(745usize).copied(),
            "__c_745" => self.vm.globals_i32.get(746usize).copied(),
            "__c_746" => self.vm.globals_i32.get(747usize).copied(),
            "__c_747" => self.vm.globals_i32.get(748usize).copied(),
            "__c_748" => self.vm.globals_i32.get(749usize).copied(),
            "__c_749" => self.vm.globals_i32.get(750usize).copied(),
            "__c_750" => self.vm.globals_i32.get(751usize).copied(),
            "__c_751" => self.vm.globals_i32.get(752usize).copied(),
            "__c_752" => self.vm.globals_i32.get(753usize).copied(),
            "__c_753" => self.vm.globals_i32.get(754usize).copied(),
            "__c_754" => self.vm.globals_i32.get(755usize).copied(),
            "__c_755" => self.vm.globals_i32.get(756usize).copied(),
            "__c_756" => self.vm.globals_i32.get(757usize).copied(),
            "__c_757" => self.vm.globals_i32.get(758usize).copied(),
            "__c_758" => self.vm.globals_i32.get(759usize).copied(),
            "__c_759" => self.vm.globals_i32.get(760usize).copied(),
            "__c_760" => self.vm.globals_i32.get(761usize).copied(),
            "__c_761" => self.vm.globals_i32.get(762usize).copied(),
            "__c_762" => self.vm.globals_i32.get(763usize).copied(),
            "__c_763" => self.vm.globals_i32.get(764usize).copied(),
            "__c_764" => self.vm.globals_i32.get(765usize).copied(),
            "__c_765" => self.vm.globals_i32.get(766usize).copied(),
            "__c_766" => self.vm.globals_i32.get(767usize).copied(),
            "__c_767" => self.vm.globals_i32.get(768usize).copied(),
            "__c_768" => self.vm.globals_i32.get(769usize).copied(),
            "__c_769" => self.vm.globals_i32.get(770usize).copied(),
            "__c_770" => self.vm.globals_i32.get(771usize).copied(),
            "__c_771" => self.vm.globals_i32.get(772usize).copied(),
            "__c_772" => self.vm.globals_i32.get(773usize).copied(),
            "__c_773" => self.vm.globals_i32.get(774usize).copied(),
            "__c_774" => self.vm.globals_i32.get(775usize).copied(),
            "__c_775" => self.vm.globals_i32.get(776usize).copied(),
            "__c_776" => self.vm.globals_i32.get(777usize).copied(),
            "__c_777" => self.vm.globals_i32.get(778usize).copied(),
            "__c_778" => self.vm.globals_i32.get(779usize).copied(),
            "__c_779" => self.vm.globals_i32.get(780usize).copied(),
            "__c_780" => self.vm.globals_i32.get(781usize).copied(),
            "__c_781" => self.vm.globals_i32.get(782usize).copied(),
            "__c_782" => self.vm.globals_i32.get(783usize).copied(),
            "__c_783" => self.vm.globals_i32.get(784usize).copied(),
            "__c_784" => self.vm.globals_i32.get(785usize).copied(),
            "__c_785" => self.vm.globals_i32.get(786usize).copied(),
            "__c_786" => self.vm.globals_i32.get(787usize).copied(),
            "__c_787" => self.vm.globals_i32.get(788usize).copied(),
            "__c_788" => self.vm.globals_i32.get(789usize).copied(),
            "__c_789" => self.vm.globals_i32.get(790usize).copied(),
            "__c_790" => self.vm.globals_i32.get(791usize).copied(),
            "__c_791" => self.vm.globals_i32.get(792usize).copied(),
            "__c_792" => self.vm.globals_i32.get(793usize).copied(),
            "__c_793" => self.vm.globals_i32.get(794usize).copied(),
            "__c_794" => self.vm.globals_i32.get(795usize).copied(),
            "__c_795" => self.vm.globals_i32.get(796usize).copied(),
            "__c_796" => self.vm.globals_i32.get(797usize).copied(),
            "__c_797" => self.vm.globals_i32.get(798usize).copied(),
            "__c_798" => self.vm.globals_i32.get(799usize).copied(),
            "__c_799" => self.vm.globals_i32.get(800usize).copied(),
            "__c_800" => self.vm.globals_i32.get(801usize).copied(),
            "__c_801" => self.vm.globals_i32.get(802usize).copied(),
            "__c_802" => self.vm.globals_i32.get(803usize).copied(),
            "__c_803" => self.vm.globals_i32.get(804usize).copied(),
            "__c_804" => self.vm.globals_i32.get(805usize).copied(),
            "__c_805" => self.vm.globals_i32.get(806usize).copied(),
            "__c_806" => self.vm.globals_i32.get(807usize).copied(),
            "__c_807" => self.vm.globals_i32.get(808usize).copied(),
            "__c_808" => self.vm.globals_i32.get(809usize).copied(),
            "__c_809" => self.vm.globals_i32.get(810usize).copied(),
            "__c_810" => self.vm.globals_i32.get(811usize).copied(),
            "__c_811" => self.vm.globals_i32.get(812usize).copied(),
            "__c_812" => self.vm.globals_i32.get(813usize).copied(),
            "__c_813" => self.vm.globals_i32.get(814usize).copied(),
            "__c_814" => self.vm.globals_i32.get(815usize).copied(),
            "__c_815" => self.vm.globals_i32.get(816usize).copied(),
            "__c_816" => self.vm.globals_i32.get(817usize).copied(),
            "__c_817" => self.vm.globals_i32.get(818usize).copied(),
            "__c_818" => self.vm.globals_i32.get(819usize).copied(),
            "__c_819" => self.vm.globals_i32.get(820usize).copied(),
            "__c_820" => self.vm.globals_i32.get(821usize).copied(),
            "__c_821" => self.vm.globals_i32.get(822usize).copied(),
            "__c_822" => self.vm.globals_i32.get(823usize).copied(),
            "__c_823" => self.vm.globals_i32.get(824usize).copied(),
            "__c_824" => self.vm.globals_i32.get(825usize).copied(),
            "__c_825" => self.vm.globals_i32.get(826usize).copied(),
            "__c_826" => self.vm.globals_i32.get(827usize).copied(),
            "__c_827" => self.vm.globals_i32.get(828usize).copied(),
            "__c_828" => self.vm.globals_i32.get(829usize).copied(),
            "__c_829" => self.vm.globals_i32.get(830usize).copied(),
            "__c_830" => self.vm.globals_i32.get(831usize).copied(),
            "__c_831" => self.vm.globals_i32.get(832usize).copied(),
            "__c_832" => self.vm.globals_i32.get(833usize).copied(),
            "__c_833" => self.vm.globals_i32.get(834usize).copied(),
            "__c_834" => self.vm.globals_i32.get(835usize).copied(),
            "__c_835" => self.vm.globals_i32.get(836usize).copied(),
            "__c_836" => self.vm.globals_i32.get(837usize).copied(),
            "__c_837" => self.vm.globals_i32.get(838usize).copied(),
            "__c_838" => self.vm.globals_i32.get(839usize).copied(),
            "__c_839" => self.vm.globals_i32.get(840usize).copied(),
            "__c_840" => self.vm.globals_i32.get(841usize).copied(),
            "__c_841" => self.vm.globals_i32.get(842usize).copied(),
            "__c_842" => self.vm.globals_i32.get(843usize).copied(),
            "__c_843" => self.vm.globals_i32.get(844usize).copied(),
            "__c_844" => self.vm.globals_i32.get(845usize).copied(),
            "__c_845" => self.vm.globals_i32.get(846usize).copied(),
            "__c_846" => self.vm.globals_i32.get(847usize).copied(),
            "__c_847" => self.vm.globals_i32.get(848usize).copied(),
            "__c_848" => self.vm.globals_i32.get(849usize).copied(),
            "__c_849" => self.vm.globals_i32.get(850usize).copied(),
            "__c_850" => self.vm.globals_i32.get(851usize).copied(),
            "__c_851" => self.vm.globals_i32.get(852usize).copied(),
            "__c_852" => self.vm.globals_i32.get(853usize).copied(),
            "__c_853" => self.vm.globals_i32.get(854usize).copied(),
            "__c_854" => self.vm.globals_i32.get(855usize).copied(),
            "__c_855" => self.vm.globals_i32.get(856usize).copied(),
            "__c_856" => self.vm.globals_i32.get(857usize).copied(),
            "__c_857" => self.vm.globals_i32.get(858usize).copied(),
            "__c_858" => self.vm.globals_i32.get(859usize).copied(),
            "__c_859" => self.vm.globals_i32.get(860usize).copied(),
            "__c_860" => self.vm.globals_i32.get(861usize).copied(),
            "__c_861" => self.vm.globals_i32.get(862usize).copied(),
            "__c_862" => self.vm.globals_i32.get(863usize).copied(),
            "__c_863" => self.vm.globals_i32.get(864usize).copied(),
            "__c_864" => self.vm.globals_i32.get(865usize).copied(),
            "__c_865" => self.vm.globals_i32.get(866usize).copied(),
            "__c_866" => self.vm.globals_i32.get(867usize).copied(),
            "__c_867" => self.vm.globals_i32.get(868usize).copied(),
            "__c_868" => self.vm.globals_i32.get(869usize).copied(),
            "__c_869" => self.vm.globals_i32.get(870usize).copied(),
            "__c_870" => self.vm.globals_i32.get(871usize).copied(),
            "__c_871" => self.vm.globals_i32.get(872usize).copied(),
            "__c_872" => self.vm.globals_i32.get(873usize).copied(),
            "__c_873" => self.vm.globals_i32.get(874usize).copied(),
            "__c_874" => self.vm.globals_i32.get(875usize).copied(),
            "__c_875" => self.vm.globals_i32.get(876usize).copied(),
            "__c_876" => self.vm.globals_i32.get(877usize).copied(),
            "__c_877" => self.vm.globals_i32.get(878usize).copied(),
            "__c_878" => self.vm.globals_i32.get(879usize).copied(),
            "__c_879" => self.vm.globals_i32.get(880usize).copied(),
            "__c_880" => self.vm.globals_i32.get(881usize).copied(),
            "__c_881" => self.vm.globals_i32.get(882usize).copied(),
            "__c_882" => self.vm.globals_i32.get(883usize).copied(),
            "__c_883" => self.vm.globals_i32.get(884usize).copied(),
            "__c_884" => self.vm.globals_i32.get(885usize).copied(),
            "__c_885" => self.vm.globals_i32.get(886usize).copied(),
            "__c_886" => self.vm.globals_i32.get(887usize).copied(),
            "__c_887" => self.vm.globals_i32.get(888usize).copied(),
            "__c_888" => self.vm.globals_i32.get(889usize).copied(),
            "__c_889" => self.vm.globals_i32.get(890usize).copied(),
            "__c_890" => self.vm.globals_i32.get(891usize).copied(),
            "__c_891" => self.vm.globals_i32.get(892usize).copied(),
            "__c_892" => self.vm.globals_i32.get(893usize).copied(),
            "__c_893" => self.vm.globals_i32.get(894usize).copied(),
            "__c_894" => self.vm.globals_i32.get(895usize).copied(),
            "__c_895" => self.vm.globals_i32.get(896usize).copied(),
            "__c_896" => self.vm.globals_i32.get(897usize).copied(),
            "__c_897" => self.vm.globals_i32.get(898usize).copied(),
            "__c_898" => self.vm.globals_i32.get(899usize).copied(),
            "__c_899" => self.vm.globals_i32.get(900usize).copied(),
            "__c_900" => self.vm.globals_i32.get(901usize).copied(),
            "__c_901" => self.vm.globals_i32.get(902usize).copied(),
            "__c_902" => self.vm.globals_i32.get(903usize).copied(),
            "__c_903" => self.vm.globals_i32.get(904usize).copied(),
            "__c_904" => self.vm.globals_i32.get(905usize).copied(),
            "__c_905" => self.vm.globals_i32.get(906usize).copied(),
            "__c_906" => self.vm.globals_i32.get(907usize).copied(),
            "__c_907" => self.vm.globals_i32.get(908usize).copied(),
            "__c_908" => self.vm.globals_i32.get(909usize).copied(),
            "__c_909" => self.vm.globals_i32.get(910usize).copied(),
            "__c_910" => self.vm.globals_i32.get(911usize).copied(),
            "__c_911" => self.vm.globals_i32.get(912usize).copied(),
            "__c_912" => self.vm.globals_i32.get(913usize).copied(),
            "__c_913" => self.vm.globals_i32.get(914usize).copied(),
            "__c_914" => self.vm.globals_i32.get(915usize).copied(),
            "__c_915" => self.vm.globals_i32.get(916usize).copied(),
            "__c_916" => self.vm.globals_i32.get(917usize).copied(),
            "__c_917" => self.vm.globals_i32.get(918usize).copied(),
            "__c_918" => self.vm.globals_i32.get(919usize).copied(),
            "__c_919" => self.vm.globals_i32.get(920usize).copied(),
            "__c_920" => self.vm.globals_i32.get(921usize).copied(),
            "__c_921" => self.vm.globals_i32.get(922usize).copied(),
            "__c_922" => self.vm.globals_i32.get(923usize).copied(),
            "__c_923" => self.vm.globals_i32.get(924usize).copied(),
            "__c_924" => self.vm.globals_i32.get(925usize).copied(),
            "__c_925" => self.vm.globals_i32.get(926usize).copied(),
            "__c_926" => self.vm.globals_i32.get(927usize).copied(),
            "__c_927" => self.vm.globals_i32.get(928usize).copied(),
            "__c_928" => self.vm.globals_i32.get(929usize).copied(),
            "__c_929" => self.vm.globals_i32.get(930usize).copied(),
            "__c_930" => self.vm.globals_i32.get(931usize).copied(),
            "__c_931" => self.vm.globals_i32.get(932usize).copied(),
            "__c_932" => self.vm.globals_i32.get(933usize).copied(),
            "__c_933" => self.vm.globals_i32.get(934usize).copied(),
            "__c_934" => self.vm.globals_i32.get(935usize).copied(),
            "__c_935" => self.vm.globals_i32.get(936usize).copied(),
            "__c_936" => self.vm.globals_i32.get(937usize).copied(),
            "__c_937" => self.vm.globals_i32.get(938usize).copied(),
            "__c_938" => self.vm.globals_i32.get(939usize).copied(),
            "__c_939" => self.vm.globals_i32.get(940usize).copied(),
            "__c_940" => self.vm.globals_i32.get(941usize).copied(),
            "__c_941" => self.vm.globals_i32.get(942usize).copied(),
            "__c_942" => self.vm.globals_i32.get(943usize).copied(),
            "__c_943" => self.vm.globals_i32.get(944usize).copied(),
            "__c_944" => self.vm.globals_i32.get(945usize).copied(),
            "__c_945" => self.vm.globals_i32.get(946usize).copied(),
            "__c_946" => self.vm.globals_i32.get(947usize).copied(),
            "__c_947" => self.vm.globals_i32.get(948usize).copied(),
            "__c_948" => self.vm.globals_i32.get(949usize).copied(),
            "__c_949" => self.vm.globals_i32.get(950usize).copied(),
            "__c_950" => self.vm.globals_i32.get(951usize).copied(),
            "__c_951" => self.vm.globals_i32.get(952usize).copied(),
            "__c_952" => self.vm.globals_i32.get(953usize).copied(),
            "__c_953" => self.vm.globals_i32.get(954usize).copied(),
            "__c_954" => self.vm.globals_i32.get(955usize).copied(),
            "__c_955" => self.vm.globals_i32.get(956usize).copied(),
            "__c_956" => self.vm.globals_i32.get(957usize).copied(),
            "__c_957" => self.vm.globals_i32.get(958usize).copied(),
            "__c_958" => self.vm.globals_i32.get(959usize).copied(),
            "__c_959" => self.vm.globals_i32.get(960usize).copied(),
            "__c_960" => self.vm.globals_i32.get(961usize).copied(),
            "__c_961" => self.vm.globals_i32.get(962usize).copied(),
            "__c_962" => self.vm.globals_i32.get(963usize).copied(),
            "__c_963" => self.vm.globals_i32.get(964usize).copied(),
            "__c_964" => self.vm.globals_i32.get(965usize).copied(),
            "__c_965" => self.vm.globals_i32.get(966usize).copied(),
            "__c_966" => self.vm.globals_i32.get(967usize).copied(),
            "__c_967" => self.vm.globals_i32.get(968usize).copied(),
            "__c_968" => self.vm.globals_i32.get(969usize).copied(),
            "__c_969" => self.vm.globals_i32.get(970usize).copied(),
            "__c_970" => self.vm.globals_i32.get(971usize).copied(),
            "__c_971" => self.vm.globals_i32.get(972usize).copied(),
            "__c_972" => self.vm.globals_i32.get(973usize).copied(),
            "__c_973" => self.vm.globals_i32.get(974usize).copied(),
            "__c_974" => self.vm.globals_i32.get(975usize).copied(),
            "__c_975" => self.vm.globals_i32.get(976usize).copied(),
            "__c_976" => self.vm.globals_i32.get(977usize).copied(),
            "__c_977" => self.vm.globals_i32.get(978usize).copied(),
            "__c_978" => self.vm.globals_i32.get(979usize).copied(),
            "__c_979" => self.vm.globals_i32.get(980usize).copied(),
            "__c_980" => self.vm.globals_i32.get(981usize).copied(),
            "__c_981" => self.vm.globals_i32.get(982usize).copied(),
            "__c_982" => self.vm.globals_i32.get(983usize).copied(),
            "__c_983" => self.vm.globals_i32.get(984usize).copied(),
            "__c_984" => self.vm.globals_i32.get(985usize).copied(),
            "__c_985" => self.vm.globals_i32.get(986usize).copied(),
            "__c_986" => self.vm.globals_i32.get(987usize).copied(),
            "__c_987" => self.vm.globals_i32.get(988usize).copied(),
            "__c_988" => self.vm.globals_i32.get(989usize).copied(),
            "__c_989" => self.vm.globals_i32.get(990usize).copied(),
            "__c_990" => self.vm.globals_i32.get(991usize).copied(),
            "__c_991" => self.vm.globals_i32.get(992usize).copied(),
            "__c_992" => self.vm.globals_i32.get(993usize).copied(),
            "__c_993" => self.vm.globals_i32.get(994usize).copied(),
            "__c_994" => self.vm.globals_i32.get(995usize).copied(),
            "__c_995" => self.vm.globals_i32.get(996usize).copied(),
            "__c_996" => self.vm.globals_i32.get(997usize).copied(),
            "__c_997" => self.vm.globals_i32.get(998usize).copied(),
            "__c_998" => self.vm.globals_i32.get(999usize).copied(),
            "__c_999" => self.vm.globals_i32.get(1000usize).copied(),
            "__c_1000" => self.vm.globals_i32.get(1001usize).copied(),
            "__c_1001" => self.vm.globals_i32.get(1002usize).copied(),
            "__c_1002" => self.vm.globals_i32.get(1003usize).copied(),
            "__c_1003" => self.vm.globals_i32.get(1004usize).copied(),
            "__c_1004" => self.vm.globals_i32.get(1005usize).copied(),
            "__c_1005" => self.vm.globals_i32.get(1006usize).copied(),
            "__c_1006" => self.vm.globals_i32.get(1007usize).copied(),
            "__c_1007" => self.vm.globals_i32.get(1008usize).copied(),
            "__c_1008" => self.vm.globals_i32.get(1009usize).copied(),
            "__c_1009" => self.vm.globals_i32.get(1010usize).copied(),
            "__c_1010" => self.vm.globals_i32.get(1011usize).copied(),
            "__c_1011" => self.vm.globals_i32.get(1012usize).copied(),
            "__c_1012" => self.vm.globals_i32.get(1013usize).copied(),
            "__c_1013" => self.vm.globals_i32.get(1014usize).copied(),
            "__c_1014" => self.vm.globals_i32.get(1015usize).copied(),
            "__c_1015" => self.vm.globals_i32.get(1016usize).copied(),
            "__c_1016" => self.vm.globals_i32.get(1017usize).copied(),
            "__c_1017" => self.vm.globals_i32.get(1018usize).copied(),
            "__c_1018" => self.vm.globals_i32.get(1019usize).copied(),
            "__c_1019" => self.vm.globals_i32.get(1020usize).copied(),
            "__c_1020" => self.vm.globals_i32.get(1021usize).copied(),
            "__c_1021" => self.vm.globals_i32.get(1022usize).copied(),
            "__c_1022" => self.vm.globals_i32.get(1023usize).copied(),
            "__c_1023" => self.vm.globals_i32.get(1024usize).copied(),
            "__c_1024" => self.vm.globals_i32.get(1025usize).copied(),
            "__c_1025" => self.vm.globals_i32.get(1026usize).copied(),
            "__c_1026" => self.vm.globals_i32.get(1027usize).copied(),
            "__c_1027" => self.vm.globals_i32.get(1028usize).copied(),
            "__c_1028" => self.vm.globals_i32.get(1029usize).copied(),
            "__c_1029" => self.vm.globals_i32.get(1030usize).copied(),
            "__c_1030" => self.vm.globals_i32.get(1031usize).copied(),
            "__c_1031" => self.vm.globals_i32.get(1032usize).copied(),
            "__c_1032" => self.vm.globals_i32.get(1033usize).copied(),
            "__c_1033" => self.vm.globals_i32.get(1034usize).copied(),
            "__c_1034" => self.vm.globals_i32.get(1035usize).copied(),
            "__c_1035" => self.vm.globals_i32.get(1036usize).copied(),
            "__c_1036" => self.vm.globals_i32.get(1037usize).copied(),
            "__c_1037" => self.vm.globals_i32.get(1038usize).copied(),
            "__c_1038" => self.vm.globals_i32.get(1039usize).copied(),
            "__c_1039" => self.vm.globals_i32.get(1040usize).copied(),
            "__c_1040" => self.vm.globals_i32.get(1041usize).copied(),
            "__c_1041" => self.vm.globals_i32.get(1042usize).copied(),
            "__c_1042" => self.vm.globals_i32.get(1043usize).copied(),
            "__c_1043" => self.vm.globals_i32.get(1044usize).copied(),
            "__c_1044" => self.vm.globals_i32.get(1045usize).copied(),
            "__c_1045" => self.vm.globals_i32.get(1046usize).copied(),
            "__c_1046" => self.vm.globals_i32.get(1047usize).copied(),
            "__c_1047" => self.vm.globals_i32.get(1048usize).copied(),
            "__c_1048" => self.vm.globals_i32.get(1049usize).copied(),
            "__c_1049" => self.vm.globals_i32.get(1050usize).copied(),
            "__c_1050" => self.vm.globals_i32.get(1051usize).copied(),
            "__c_1051" => self.vm.globals_i32.get(1052usize).copied(),
            "__c_1052" => self.vm.globals_i32.get(1053usize).copied(),
            "__c_1053" => self.vm.globals_i32.get(1054usize).copied(),
            "__c_1054" => self.vm.globals_i32.get(1055usize).copied(),
            "__c_1055" => self.vm.globals_i32.get(1056usize).copied(),
            "__c_1056" => self.vm.globals_i32.get(1057usize).copied(),
            "__c_1057" => self.vm.globals_i32.get(1058usize).copied(),
            "__c_1058" => self.vm.globals_i32.get(1059usize).copied(),
            "__c_1059" => self.vm.globals_i32.get(1060usize).copied(),
            "__c_1060" => self.vm.globals_i32.get(1061usize).copied(),
            "__c_1061" => self.vm.globals_i32.get(1062usize).copied(),
            "__c_1062" => self.vm.globals_i32.get(1063usize).copied(),
            "__c_1063" => self.vm.globals_i32.get(1064usize).copied(),
            "__c_1064" => self.vm.globals_i32.get(1065usize).copied(),
            "__c_1065" => self.vm.globals_i32.get(1066usize).copied(),
            "__c_1066" => self.vm.globals_i32.get(1067usize).copied(),
            "__c_1067" => self.vm.globals_i32.get(1068usize).copied(),
            "__c_1068" => self.vm.globals_i32.get(1069usize).copied(),
            "__c_1069" => self.vm.globals_i32.get(1070usize).copied(),
            "__c_1070" => self.vm.globals_i32.get(1071usize).copied(),
            "__c_1071" => self.vm.globals_i32.get(1072usize).copied(),
            "__c_1072" => self.vm.globals_i32.get(1073usize).copied(),
            "__c_1073" => self.vm.globals_i32.get(1074usize).copied(),
            "__c_1074" => self.vm.globals_i32.get(1075usize).copied(),
            "__c_1075" => self.vm.globals_i32.get(1076usize).copied(),
            "__c_1076" => self.vm.globals_i32.get(1077usize).copied(),
            "__c_1077" => self.vm.globals_i32.get(1078usize).copied(),
            "__c_1078" => self.vm.globals_i32.get(1079usize).copied(),
            "__c_1079" => self.vm.globals_i32.get(1080usize).copied(),
            "__c_1080" => self.vm.globals_i32.get(1081usize).copied(),
            "__c_1081" => self.vm.globals_i32.get(1082usize).copied(),
            "__c_1082" => self.vm.globals_i32.get(1083usize).copied(),
            "__c_1083" => self.vm.globals_i32.get(1084usize).copied(),
            "__c_1084" => self.vm.globals_i32.get(1085usize).copied(),
            "__c_1085" => self.vm.globals_i32.get(1086usize).copied(),
            "__c_1086" => self.vm.globals_i32.get(1087usize).copied(),
            "__c_1087" => self.vm.globals_i32.get(1088usize).copied(),
            "__c_1088" => self.vm.globals_i32.get(1089usize).copied(),
            "__c_1089" => self.vm.globals_i32.get(1090usize).copied(),
            "__c_1090" => self.vm.globals_i32.get(1091usize).copied(),
            "__c_1091" => self.vm.globals_i32.get(1092usize).copied(),
            "__c_1092" => self.vm.globals_i32.get(1093usize).copied(),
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

