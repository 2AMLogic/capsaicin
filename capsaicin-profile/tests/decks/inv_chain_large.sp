* Large inverter chain: 400 CMOS inverters (level-1 MOS), 405 equations.
* Self-authored profiling deck for capsaicin-profile; no PDK models.
* The input pulse (80 ns period) propagates down the chain, so every stage
* switches during the run and the transient needs many timepoints.
.title inv chain 400
Vdd vdd 0 5
Vin in 0 PULSE(0 5 2n 0.5n 0.5n 40n 80n)
Mp1 o1 in vdd vdd pmos w=4u l=1u
Mn1 o1 in 0 0 nmos w=2u l=1u
Cl1 o1 0 20f
Mp2 o2 o1 vdd vdd pmos w=4u l=1u
Mn2 o2 o1 0 0 nmos w=2u l=1u
Cl2 o2 0 20f
Mp3 o3 o2 vdd vdd pmos w=4u l=1u
Mn3 o3 o2 0 0 nmos w=2u l=1u
Cl3 o3 0 20f
Mp4 o4 o3 vdd vdd pmos w=4u l=1u
Mn4 o4 o3 0 0 nmos w=2u l=1u
Cl4 o4 0 20f
Mp5 o5 o4 vdd vdd pmos w=4u l=1u
Mn5 o5 o4 0 0 nmos w=2u l=1u
Cl5 o5 0 20f
Mp6 o6 o5 vdd vdd pmos w=4u l=1u
Mn6 o6 o5 0 0 nmos w=2u l=1u
Cl6 o6 0 20f
Mp7 o7 o6 vdd vdd pmos w=4u l=1u
Mn7 o7 o6 0 0 nmos w=2u l=1u
Cl7 o7 0 20f
Mp8 o8 o7 vdd vdd pmos w=4u l=1u
Mn8 o8 o7 0 0 nmos w=2u l=1u
Cl8 o8 0 20f
Mp9 o9 o8 vdd vdd pmos w=4u l=1u
Mn9 o9 o8 0 0 nmos w=2u l=1u
Cl9 o9 0 20f
Mp10 o10 o9 vdd vdd pmos w=4u l=1u
Mn10 o10 o9 0 0 nmos w=2u l=1u
Cl10 o10 0 20f
Mp11 o11 o10 vdd vdd pmos w=4u l=1u
Mn11 o11 o10 0 0 nmos w=2u l=1u
Cl11 o11 0 20f
Mp12 o12 o11 vdd vdd pmos w=4u l=1u
Mn12 o12 o11 0 0 nmos w=2u l=1u
Cl12 o12 0 20f
Mp13 o13 o12 vdd vdd pmos w=4u l=1u
Mn13 o13 o12 0 0 nmos w=2u l=1u
Cl13 o13 0 20f
Mp14 o14 o13 vdd vdd pmos w=4u l=1u
Mn14 o14 o13 0 0 nmos w=2u l=1u
Cl14 o14 0 20f
Mp15 o15 o14 vdd vdd pmos w=4u l=1u
Mn15 o15 o14 0 0 nmos w=2u l=1u
Cl15 o15 0 20f
Mp16 o16 o15 vdd vdd pmos w=4u l=1u
Mn16 o16 o15 0 0 nmos w=2u l=1u
Cl16 o16 0 20f
Mp17 o17 o16 vdd vdd pmos w=4u l=1u
Mn17 o17 o16 0 0 nmos w=2u l=1u
Cl17 o17 0 20f
Mp18 o18 o17 vdd vdd pmos w=4u l=1u
Mn18 o18 o17 0 0 nmos w=2u l=1u
Cl18 o18 0 20f
Mp19 o19 o18 vdd vdd pmos w=4u l=1u
Mn19 o19 o18 0 0 nmos w=2u l=1u
Cl19 o19 0 20f
Mp20 o20 o19 vdd vdd pmos w=4u l=1u
Mn20 o20 o19 0 0 nmos w=2u l=1u
Cl20 o20 0 20f
Mp21 o21 o20 vdd vdd pmos w=4u l=1u
Mn21 o21 o20 0 0 nmos w=2u l=1u
Cl21 o21 0 20f
Mp22 o22 o21 vdd vdd pmos w=4u l=1u
Mn22 o22 o21 0 0 nmos w=2u l=1u
Cl22 o22 0 20f
Mp23 o23 o22 vdd vdd pmos w=4u l=1u
Mn23 o23 o22 0 0 nmos w=2u l=1u
Cl23 o23 0 20f
Mp24 o24 o23 vdd vdd pmos w=4u l=1u
Mn24 o24 o23 0 0 nmos w=2u l=1u
Cl24 o24 0 20f
Mp25 o25 o24 vdd vdd pmos w=4u l=1u
Mn25 o25 o24 0 0 nmos w=2u l=1u
Cl25 o25 0 20f
Mp26 o26 o25 vdd vdd pmos w=4u l=1u
Mn26 o26 o25 0 0 nmos w=2u l=1u
Cl26 o26 0 20f
Mp27 o27 o26 vdd vdd pmos w=4u l=1u
Mn27 o27 o26 0 0 nmos w=2u l=1u
Cl27 o27 0 20f
Mp28 o28 o27 vdd vdd pmos w=4u l=1u
Mn28 o28 o27 0 0 nmos w=2u l=1u
Cl28 o28 0 20f
Mp29 o29 o28 vdd vdd pmos w=4u l=1u
Mn29 o29 o28 0 0 nmos w=2u l=1u
Cl29 o29 0 20f
Mp30 o30 o29 vdd vdd pmos w=4u l=1u
Mn30 o30 o29 0 0 nmos w=2u l=1u
Cl30 o30 0 20f
Mp31 o31 o30 vdd vdd pmos w=4u l=1u
Mn31 o31 o30 0 0 nmos w=2u l=1u
Cl31 o31 0 20f
Mp32 o32 o31 vdd vdd pmos w=4u l=1u
Mn32 o32 o31 0 0 nmos w=2u l=1u
Cl32 o32 0 20f
Mp33 o33 o32 vdd vdd pmos w=4u l=1u
Mn33 o33 o32 0 0 nmos w=2u l=1u
Cl33 o33 0 20f
Mp34 o34 o33 vdd vdd pmos w=4u l=1u
Mn34 o34 o33 0 0 nmos w=2u l=1u
Cl34 o34 0 20f
Mp35 o35 o34 vdd vdd pmos w=4u l=1u
Mn35 o35 o34 0 0 nmos w=2u l=1u
Cl35 o35 0 20f
Mp36 o36 o35 vdd vdd pmos w=4u l=1u
Mn36 o36 o35 0 0 nmos w=2u l=1u
Cl36 o36 0 20f
Mp37 o37 o36 vdd vdd pmos w=4u l=1u
Mn37 o37 o36 0 0 nmos w=2u l=1u
Cl37 o37 0 20f
Mp38 o38 o37 vdd vdd pmos w=4u l=1u
Mn38 o38 o37 0 0 nmos w=2u l=1u
Cl38 o38 0 20f
Mp39 o39 o38 vdd vdd pmos w=4u l=1u
Mn39 o39 o38 0 0 nmos w=2u l=1u
Cl39 o39 0 20f
Mp40 o40 o39 vdd vdd pmos w=4u l=1u
Mn40 o40 o39 0 0 nmos w=2u l=1u
Cl40 o40 0 20f
Mp41 o41 o40 vdd vdd pmos w=4u l=1u
Mn41 o41 o40 0 0 nmos w=2u l=1u
Cl41 o41 0 20f
Mp42 o42 o41 vdd vdd pmos w=4u l=1u
Mn42 o42 o41 0 0 nmos w=2u l=1u
Cl42 o42 0 20f
Mp43 o43 o42 vdd vdd pmos w=4u l=1u
Mn43 o43 o42 0 0 nmos w=2u l=1u
Cl43 o43 0 20f
Mp44 o44 o43 vdd vdd pmos w=4u l=1u
Mn44 o44 o43 0 0 nmos w=2u l=1u
Cl44 o44 0 20f
Mp45 o45 o44 vdd vdd pmos w=4u l=1u
Mn45 o45 o44 0 0 nmos w=2u l=1u
Cl45 o45 0 20f
Mp46 o46 o45 vdd vdd pmos w=4u l=1u
Mn46 o46 o45 0 0 nmos w=2u l=1u
Cl46 o46 0 20f
Mp47 o47 o46 vdd vdd pmos w=4u l=1u
Mn47 o47 o46 0 0 nmos w=2u l=1u
Cl47 o47 0 20f
Mp48 o48 o47 vdd vdd pmos w=4u l=1u
Mn48 o48 o47 0 0 nmos w=2u l=1u
Cl48 o48 0 20f
Mp49 o49 o48 vdd vdd pmos w=4u l=1u
Mn49 o49 o48 0 0 nmos w=2u l=1u
Cl49 o49 0 20f
Mp50 o50 o49 vdd vdd pmos w=4u l=1u
Mn50 o50 o49 0 0 nmos w=2u l=1u
Cl50 o50 0 20f
Mp51 o51 o50 vdd vdd pmos w=4u l=1u
Mn51 o51 o50 0 0 nmos w=2u l=1u
Cl51 o51 0 20f
Mp52 o52 o51 vdd vdd pmos w=4u l=1u
Mn52 o52 o51 0 0 nmos w=2u l=1u
Cl52 o52 0 20f
Mp53 o53 o52 vdd vdd pmos w=4u l=1u
Mn53 o53 o52 0 0 nmos w=2u l=1u
Cl53 o53 0 20f
Mp54 o54 o53 vdd vdd pmos w=4u l=1u
Mn54 o54 o53 0 0 nmos w=2u l=1u
Cl54 o54 0 20f
Mp55 o55 o54 vdd vdd pmos w=4u l=1u
Mn55 o55 o54 0 0 nmos w=2u l=1u
Cl55 o55 0 20f
Mp56 o56 o55 vdd vdd pmos w=4u l=1u
Mn56 o56 o55 0 0 nmos w=2u l=1u
Cl56 o56 0 20f
Mp57 o57 o56 vdd vdd pmos w=4u l=1u
Mn57 o57 o56 0 0 nmos w=2u l=1u
Cl57 o57 0 20f
Mp58 o58 o57 vdd vdd pmos w=4u l=1u
Mn58 o58 o57 0 0 nmos w=2u l=1u
Cl58 o58 0 20f
Mp59 o59 o58 vdd vdd pmos w=4u l=1u
Mn59 o59 o58 0 0 nmos w=2u l=1u
Cl59 o59 0 20f
Mp60 o60 o59 vdd vdd pmos w=4u l=1u
Mn60 o60 o59 0 0 nmos w=2u l=1u
Cl60 o60 0 20f
Mp61 o61 o60 vdd vdd pmos w=4u l=1u
Mn61 o61 o60 0 0 nmos w=2u l=1u
Cl61 o61 0 20f
Mp62 o62 o61 vdd vdd pmos w=4u l=1u
Mn62 o62 o61 0 0 nmos w=2u l=1u
Cl62 o62 0 20f
Mp63 o63 o62 vdd vdd pmos w=4u l=1u
Mn63 o63 o62 0 0 nmos w=2u l=1u
Cl63 o63 0 20f
Mp64 o64 o63 vdd vdd pmos w=4u l=1u
Mn64 o64 o63 0 0 nmos w=2u l=1u
Cl64 o64 0 20f
Mp65 o65 o64 vdd vdd pmos w=4u l=1u
Mn65 o65 o64 0 0 nmos w=2u l=1u
Cl65 o65 0 20f
Mp66 o66 o65 vdd vdd pmos w=4u l=1u
Mn66 o66 o65 0 0 nmos w=2u l=1u
Cl66 o66 0 20f
Mp67 o67 o66 vdd vdd pmos w=4u l=1u
Mn67 o67 o66 0 0 nmos w=2u l=1u
Cl67 o67 0 20f
Mp68 o68 o67 vdd vdd pmos w=4u l=1u
Mn68 o68 o67 0 0 nmos w=2u l=1u
Cl68 o68 0 20f
Mp69 o69 o68 vdd vdd pmos w=4u l=1u
Mn69 o69 o68 0 0 nmos w=2u l=1u
Cl69 o69 0 20f
Mp70 o70 o69 vdd vdd pmos w=4u l=1u
Mn70 o70 o69 0 0 nmos w=2u l=1u
Cl70 o70 0 20f
Mp71 o71 o70 vdd vdd pmos w=4u l=1u
Mn71 o71 o70 0 0 nmos w=2u l=1u
Cl71 o71 0 20f
Mp72 o72 o71 vdd vdd pmos w=4u l=1u
Mn72 o72 o71 0 0 nmos w=2u l=1u
Cl72 o72 0 20f
Mp73 o73 o72 vdd vdd pmos w=4u l=1u
Mn73 o73 o72 0 0 nmos w=2u l=1u
Cl73 o73 0 20f
Mp74 o74 o73 vdd vdd pmos w=4u l=1u
Mn74 o74 o73 0 0 nmos w=2u l=1u
Cl74 o74 0 20f
Mp75 o75 o74 vdd vdd pmos w=4u l=1u
Mn75 o75 o74 0 0 nmos w=2u l=1u
Cl75 o75 0 20f
Mp76 o76 o75 vdd vdd pmos w=4u l=1u
Mn76 o76 o75 0 0 nmos w=2u l=1u
Cl76 o76 0 20f
Mp77 o77 o76 vdd vdd pmos w=4u l=1u
Mn77 o77 o76 0 0 nmos w=2u l=1u
Cl77 o77 0 20f
Mp78 o78 o77 vdd vdd pmos w=4u l=1u
Mn78 o78 o77 0 0 nmos w=2u l=1u
Cl78 o78 0 20f
Mp79 o79 o78 vdd vdd pmos w=4u l=1u
Mn79 o79 o78 0 0 nmos w=2u l=1u
Cl79 o79 0 20f
Mp80 o80 o79 vdd vdd pmos w=4u l=1u
Mn80 o80 o79 0 0 nmos w=2u l=1u
Cl80 o80 0 20f
Mp81 o81 o80 vdd vdd pmos w=4u l=1u
Mn81 o81 o80 0 0 nmos w=2u l=1u
Cl81 o81 0 20f
Mp82 o82 o81 vdd vdd pmos w=4u l=1u
Mn82 o82 o81 0 0 nmos w=2u l=1u
Cl82 o82 0 20f
Mp83 o83 o82 vdd vdd pmos w=4u l=1u
Mn83 o83 o82 0 0 nmos w=2u l=1u
Cl83 o83 0 20f
Mp84 o84 o83 vdd vdd pmos w=4u l=1u
Mn84 o84 o83 0 0 nmos w=2u l=1u
Cl84 o84 0 20f
Mp85 o85 o84 vdd vdd pmos w=4u l=1u
Mn85 o85 o84 0 0 nmos w=2u l=1u
Cl85 o85 0 20f
Mp86 o86 o85 vdd vdd pmos w=4u l=1u
Mn86 o86 o85 0 0 nmos w=2u l=1u
Cl86 o86 0 20f
Mp87 o87 o86 vdd vdd pmos w=4u l=1u
Mn87 o87 o86 0 0 nmos w=2u l=1u
Cl87 o87 0 20f
Mp88 o88 o87 vdd vdd pmos w=4u l=1u
Mn88 o88 o87 0 0 nmos w=2u l=1u
Cl88 o88 0 20f
Mp89 o89 o88 vdd vdd pmos w=4u l=1u
Mn89 o89 o88 0 0 nmos w=2u l=1u
Cl89 o89 0 20f
Mp90 o90 o89 vdd vdd pmos w=4u l=1u
Mn90 o90 o89 0 0 nmos w=2u l=1u
Cl90 o90 0 20f
Mp91 o91 o90 vdd vdd pmos w=4u l=1u
Mn91 o91 o90 0 0 nmos w=2u l=1u
Cl91 o91 0 20f
Mp92 o92 o91 vdd vdd pmos w=4u l=1u
Mn92 o92 o91 0 0 nmos w=2u l=1u
Cl92 o92 0 20f
Mp93 o93 o92 vdd vdd pmos w=4u l=1u
Mn93 o93 o92 0 0 nmos w=2u l=1u
Cl93 o93 0 20f
Mp94 o94 o93 vdd vdd pmos w=4u l=1u
Mn94 o94 o93 0 0 nmos w=2u l=1u
Cl94 o94 0 20f
Mp95 o95 o94 vdd vdd pmos w=4u l=1u
Mn95 o95 o94 0 0 nmos w=2u l=1u
Cl95 o95 0 20f
Mp96 o96 o95 vdd vdd pmos w=4u l=1u
Mn96 o96 o95 0 0 nmos w=2u l=1u
Cl96 o96 0 20f
Mp97 o97 o96 vdd vdd pmos w=4u l=1u
Mn97 o97 o96 0 0 nmos w=2u l=1u
Cl97 o97 0 20f
Mp98 o98 o97 vdd vdd pmos w=4u l=1u
Mn98 o98 o97 0 0 nmos w=2u l=1u
Cl98 o98 0 20f
Mp99 o99 o98 vdd vdd pmos w=4u l=1u
Mn99 o99 o98 0 0 nmos w=2u l=1u
Cl99 o99 0 20f
Mp100 o100 o99 vdd vdd pmos w=4u l=1u
Mn100 o100 o99 0 0 nmos w=2u l=1u
Cl100 o100 0 20f
Mp101 o101 o100 vdd vdd pmos w=4u l=1u
Mn101 o101 o100 0 0 nmos w=2u l=1u
Cl101 o101 0 20f
Mp102 o102 o101 vdd vdd pmos w=4u l=1u
Mn102 o102 o101 0 0 nmos w=2u l=1u
Cl102 o102 0 20f
Mp103 o103 o102 vdd vdd pmos w=4u l=1u
Mn103 o103 o102 0 0 nmos w=2u l=1u
Cl103 o103 0 20f
Mp104 o104 o103 vdd vdd pmos w=4u l=1u
Mn104 o104 o103 0 0 nmos w=2u l=1u
Cl104 o104 0 20f
Mp105 o105 o104 vdd vdd pmos w=4u l=1u
Mn105 o105 o104 0 0 nmos w=2u l=1u
Cl105 o105 0 20f
Mp106 o106 o105 vdd vdd pmos w=4u l=1u
Mn106 o106 o105 0 0 nmos w=2u l=1u
Cl106 o106 0 20f
Mp107 o107 o106 vdd vdd pmos w=4u l=1u
Mn107 o107 o106 0 0 nmos w=2u l=1u
Cl107 o107 0 20f
Mp108 o108 o107 vdd vdd pmos w=4u l=1u
Mn108 o108 o107 0 0 nmos w=2u l=1u
Cl108 o108 0 20f
Mp109 o109 o108 vdd vdd pmos w=4u l=1u
Mn109 o109 o108 0 0 nmos w=2u l=1u
Cl109 o109 0 20f
Mp110 o110 o109 vdd vdd pmos w=4u l=1u
Mn110 o110 o109 0 0 nmos w=2u l=1u
Cl110 o110 0 20f
Mp111 o111 o110 vdd vdd pmos w=4u l=1u
Mn111 o111 o110 0 0 nmos w=2u l=1u
Cl111 o111 0 20f
Mp112 o112 o111 vdd vdd pmos w=4u l=1u
Mn112 o112 o111 0 0 nmos w=2u l=1u
Cl112 o112 0 20f
Mp113 o113 o112 vdd vdd pmos w=4u l=1u
Mn113 o113 o112 0 0 nmos w=2u l=1u
Cl113 o113 0 20f
Mp114 o114 o113 vdd vdd pmos w=4u l=1u
Mn114 o114 o113 0 0 nmos w=2u l=1u
Cl114 o114 0 20f
Mp115 o115 o114 vdd vdd pmos w=4u l=1u
Mn115 o115 o114 0 0 nmos w=2u l=1u
Cl115 o115 0 20f
Mp116 o116 o115 vdd vdd pmos w=4u l=1u
Mn116 o116 o115 0 0 nmos w=2u l=1u
Cl116 o116 0 20f
Mp117 o117 o116 vdd vdd pmos w=4u l=1u
Mn117 o117 o116 0 0 nmos w=2u l=1u
Cl117 o117 0 20f
Mp118 o118 o117 vdd vdd pmos w=4u l=1u
Mn118 o118 o117 0 0 nmos w=2u l=1u
Cl118 o118 0 20f
Mp119 o119 o118 vdd vdd pmos w=4u l=1u
Mn119 o119 o118 0 0 nmos w=2u l=1u
Cl119 o119 0 20f
Mp120 o120 o119 vdd vdd pmos w=4u l=1u
Mn120 o120 o119 0 0 nmos w=2u l=1u
Cl120 o120 0 20f
Mp121 o121 o120 vdd vdd pmos w=4u l=1u
Mn121 o121 o120 0 0 nmos w=2u l=1u
Cl121 o121 0 20f
Mp122 o122 o121 vdd vdd pmos w=4u l=1u
Mn122 o122 o121 0 0 nmos w=2u l=1u
Cl122 o122 0 20f
Mp123 o123 o122 vdd vdd pmos w=4u l=1u
Mn123 o123 o122 0 0 nmos w=2u l=1u
Cl123 o123 0 20f
Mp124 o124 o123 vdd vdd pmos w=4u l=1u
Mn124 o124 o123 0 0 nmos w=2u l=1u
Cl124 o124 0 20f
Mp125 o125 o124 vdd vdd pmos w=4u l=1u
Mn125 o125 o124 0 0 nmos w=2u l=1u
Cl125 o125 0 20f
Mp126 o126 o125 vdd vdd pmos w=4u l=1u
Mn126 o126 o125 0 0 nmos w=2u l=1u
Cl126 o126 0 20f
Mp127 o127 o126 vdd vdd pmos w=4u l=1u
Mn127 o127 o126 0 0 nmos w=2u l=1u
Cl127 o127 0 20f
Mp128 o128 o127 vdd vdd pmos w=4u l=1u
Mn128 o128 o127 0 0 nmos w=2u l=1u
Cl128 o128 0 20f
Mp129 o129 o128 vdd vdd pmos w=4u l=1u
Mn129 o129 o128 0 0 nmos w=2u l=1u
Cl129 o129 0 20f
Mp130 o130 o129 vdd vdd pmos w=4u l=1u
Mn130 o130 o129 0 0 nmos w=2u l=1u
Cl130 o130 0 20f
Mp131 o131 o130 vdd vdd pmos w=4u l=1u
Mn131 o131 o130 0 0 nmos w=2u l=1u
Cl131 o131 0 20f
Mp132 o132 o131 vdd vdd pmos w=4u l=1u
Mn132 o132 o131 0 0 nmos w=2u l=1u
Cl132 o132 0 20f
Mp133 o133 o132 vdd vdd pmos w=4u l=1u
Mn133 o133 o132 0 0 nmos w=2u l=1u
Cl133 o133 0 20f
Mp134 o134 o133 vdd vdd pmos w=4u l=1u
Mn134 o134 o133 0 0 nmos w=2u l=1u
Cl134 o134 0 20f
Mp135 o135 o134 vdd vdd pmos w=4u l=1u
Mn135 o135 o134 0 0 nmos w=2u l=1u
Cl135 o135 0 20f
Mp136 o136 o135 vdd vdd pmos w=4u l=1u
Mn136 o136 o135 0 0 nmos w=2u l=1u
Cl136 o136 0 20f
Mp137 o137 o136 vdd vdd pmos w=4u l=1u
Mn137 o137 o136 0 0 nmos w=2u l=1u
Cl137 o137 0 20f
Mp138 o138 o137 vdd vdd pmos w=4u l=1u
Mn138 o138 o137 0 0 nmos w=2u l=1u
Cl138 o138 0 20f
Mp139 o139 o138 vdd vdd pmos w=4u l=1u
Mn139 o139 o138 0 0 nmos w=2u l=1u
Cl139 o139 0 20f
Mp140 o140 o139 vdd vdd pmos w=4u l=1u
Mn140 o140 o139 0 0 nmos w=2u l=1u
Cl140 o140 0 20f
Mp141 o141 o140 vdd vdd pmos w=4u l=1u
Mn141 o141 o140 0 0 nmos w=2u l=1u
Cl141 o141 0 20f
Mp142 o142 o141 vdd vdd pmos w=4u l=1u
Mn142 o142 o141 0 0 nmos w=2u l=1u
Cl142 o142 0 20f
Mp143 o143 o142 vdd vdd pmos w=4u l=1u
Mn143 o143 o142 0 0 nmos w=2u l=1u
Cl143 o143 0 20f
Mp144 o144 o143 vdd vdd pmos w=4u l=1u
Mn144 o144 o143 0 0 nmos w=2u l=1u
Cl144 o144 0 20f
Mp145 o145 o144 vdd vdd pmos w=4u l=1u
Mn145 o145 o144 0 0 nmos w=2u l=1u
Cl145 o145 0 20f
Mp146 o146 o145 vdd vdd pmos w=4u l=1u
Mn146 o146 o145 0 0 nmos w=2u l=1u
Cl146 o146 0 20f
Mp147 o147 o146 vdd vdd pmos w=4u l=1u
Mn147 o147 o146 0 0 nmos w=2u l=1u
Cl147 o147 0 20f
Mp148 o148 o147 vdd vdd pmos w=4u l=1u
Mn148 o148 o147 0 0 nmos w=2u l=1u
Cl148 o148 0 20f
Mp149 o149 o148 vdd vdd pmos w=4u l=1u
Mn149 o149 o148 0 0 nmos w=2u l=1u
Cl149 o149 0 20f
Mp150 o150 o149 vdd vdd pmos w=4u l=1u
Mn150 o150 o149 0 0 nmos w=2u l=1u
Cl150 o150 0 20f
Mp151 o151 o150 vdd vdd pmos w=4u l=1u
Mn151 o151 o150 0 0 nmos w=2u l=1u
Cl151 o151 0 20f
Mp152 o152 o151 vdd vdd pmos w=4u l=1u
Mn152 o152 o151 0 0 nmos w=2u l=1u
Cl152 o152 0 20f
Mp153 o153 o152 vdd vdd pmos w=4u l=1u
Mn153 o153 o152 0 0 nmos w=2u l=1u
Cl153 o153 0 20f
Mp154 o154 o153 vdd vdd pmos w=4u l=1u
Mn154 o154 o153 0 0 nmos w=2u l=1u
Cl154 o154 0 20f
Mp155 o155 o154 vdd vdd pmos w=4u l=1u
Mn155 o155 o154 0 0 nmos w=2u l=1u
Cl155 o155 0 20f
Mp156 o156 o155 vdd vdd pmos w=4u l=1u
Mn156 o156 o155 0 0 nmos w=2u l=1u
Cl156 o156 0 20f
Mp157 o157 o156 vdd vdd pmos w=4u l=1u
Mn157 o157 o156 0 0 nmos w=2u l=1u
Cl157 o157 0 20f
Mp158 o158 o157 vdd vdd pmos w=4u l=1u
Mn158 o158 o157 0 0 nmos w=2u l=1u
Cl158 o158 0 20f
Mp159 o159 o158 vdd vdd pmos w=4u l=1u
Mn159 o159 o158 0 0 nmos w=2u l=1u
Cl159 o159 0 20f
Mp160 o160 o159 vdd vdd pmos w=4u l=1u
Mn160 o160 o159 0 0 nmos w=2u l=1u
Cl160 o160 0 20f
Mp161 o161 o160 vdd vdd pmos w=4u l=1u
Mn161 o161 o160 0 0 nmos w=2u l=1u
Cl161 o161 0 20f
Mp162 o162 o161 vdd vdd pmos w=4u l=1u
Mn162 o162 o161 0 0 nmos w=2u l=1u
Cl162 o162 0 20f
Mp163 o163 o162 vdd vdd pmos w=4u l=1u
Mn163 o163 o162 0 0 nmos w=2u l=1u
Cl163 o163 0 20f
Mp164 o164 o163 vdd vdd pmos w=4u l=1u
Mn164 o164 o163 0 0 nmos w=2u l=1u
Cl164 o164 0 20f
Mp165 o165 o164 vdd vdd pmos w=4u l=1u
Mn165 o165 o164 0 0 nmos w=2u l=1u
Cl165 o165 0 20f
Mp166 o166 o165 vdd vdd pmos w=4u l=1u
Mn166 o166 o165 0 0 nmos w=2u l=1u
Cl166 o166 0 20f
Mp167 o167 o166 vdd vdd pmos w=4u l=1u
Mn167 o167 o166 0 0 nmos w=2u l=1u
Cl167 o167 0 20f
Mp168 o168 o167 vdd vdd pmos w=4u l=1u
Mn168 o168 o167 0 0 nmos w=2u l=1u
Cl168 o168 0 20f
Mp169 o169 o168 vdd vdd pmos w=4u l=1u
Mn169 o169 o168 0 0 nmos w=2u l=1u
Cl169 o169 0 20f
Mp170 o170 o169 vdd vdd pmos w=4u l=1u
Mn170 o170 o169 0 0 nmos w=2u l=1u
Cl170 o170 0 20f
Mp171 o171 o170 vdd vdd pmos w=4u l=1u
Mn171 o171 o170 0 0 nmos w=2u l=1u
Cl171 o171 0 20f
Mp172 o172 o171 vdd vdd pmos w=4u l=1u
Mn172 o172 o171 0 0 nmos w=2u l=1u
Cl172 o172 0 20f
Mp173 o173 o172 vdd vdd pmos w=4u l=1u
Mn173 o173 o172 0 0 nmos w=2u l=1u
Cl173 o173 0 20f
Mp174 o174 o173 vdd vdd pmos w=4u l=1u
Mn174 o174 o173 0 0 nmos w=2u l=1u
Cl174 o174 0 20f
Mp175 o175 o174 vdd vdd pmos w=4u l=1u
Mn175 o175 o174 0 0 nmos w=2u l=1u
Cl175 o175 0 20f
Mp176 o176 o175 vdd vdd pmos w=4u l=1u
Mn176 o176 o175 0 0 nmos w=2u l=1u
Cl176 o176 0 20f
Mp177 o177 o176 vdd vdd pmos w=4u l=1u
Mn177 o177 o176 0 0 nmos w=2u l=1u
Cl177 o177 0 20f
Mp178 o178 o177 vdd vdd pmos w=4u l=1u
Mn178 o178 o177 0 0 nmos w=2u l=1u
Cl178 o178 0 20f
Mp179 o179 o178 vdd vdd pmos w=4u l=1u
Mn179 o179 o178 0 0 nmos w=2u l=1u
Cl179 o179 0 20f
Mp180 o180 o179 vdd vdd pmos w=4u l=1u
Mn180 o180 o179 0 0 nmos w=2u l=1u
Cl180 o180 0 20f
Mp181 o181 o180 vdd vdd pmos w=4u l=1u
Mn181 o181 o180 0 0 nmos w=2u l=1u
Cl181 o181 0 20f
Mp182 o182 o181 vdd vdd pmos w=4u l=1u
Mn182 o182 o181 0 0 nmos w=2u l=1u
Cl182 o182 0 20f
Mp183 o183 o182 vdd vdd pmos w=4u l=1u
Mn183 o183 o182 0 0 nmos w=2u l=1u
Cl183 o183 0 20f
Mp184 o184 o183 vdd vdd pmos w=4u l=1u
Mn184 o184 o183 0 0 nmos w=2u l=1u
Cl184 o184 0 20f
Mp185 o185 o184 vdd vdd pmos w=4u l=1u
Mn185 o185 o184 0 0 nmos w=2u l=1u
Cl185 o185 0 20f
Mp186 o186 o185 vdd vdd pmos w=4u l=1u
Mn186 o186 o185 0 0 nmos w=2u l=1u
Cl186 o186 0 20f
Mp187 o187 o186 vdd vdd pmos w=4u l=1u
Mn187 o187 o186 0 0 nmos w=2u l=1u
Cl187 o187 0 20f
Mp188 o188 o187 vdd vdd pmos w=4u l=1u
Mn188 o188 o187 0 0 nmos w=2u l=1u
Cl188 o188 0 20f
Mp189 o189 o188 vdd vdd pmos w=4u l=1u
Mn189 o189 o188 0 0 nmos w=2u l=1u
Cl189 o189 0 20f
Mp190 o190 o189 vdd vdd pmos w=4u l=1u
Mn190 o190 o189 0 0 nmos w=2u l=1u
Cl190 o190 0 20f
Mp191 o191 o190 vdd vdd pmos w=4u l=1u
Mn191 o191 o190 0 0 nmos w=2u l=1u
Cl191 o191 0 20f
Mp192 o192 o191 vdd vdd pmos w=4u l=1u
Mn192 o192 o191 0 0 nmos w=2u l=1u
Cl192 o192 0 20f
Mp193 o193 o192 vdd vdd pmos w=4u l=1u
Mn193 o193 o192 0 0 nmos w=2u l=1u
Cl193 o193 0 20f
Mp194 o194 o193 vdd vdd pmos w=4u l=1u
Mn194 o194 o193 0 0 nmos w=2u l=1u
Cl194 o194 0 20f
Mp195 o195 o194 vdd vdd pmos w=4u l=1u
Mn195 o195 o194 0 0 nmos w=2u l=1u
Cl195 o195 0 20f
Mp196 o196 o195 vdd vdd pmos w=4u l=1u
Mn196 o196 o195 0 0 nmos w=2u l=1u
Cl196 o196 0 20f
Mp197 o197 o196 vdd vdd pmos w=4u l=1u
Mn197 o197 o196 0 0 nmos w=2u l=1u
Cl197 o197 0 20f
Mp198 o198 o197 vdd vdd pmos w=4u l=1u
Mn198 o198 o197 0 0 nmos w=2u l=1u
Cl198 o198 0 20f
Mp199 o199 o198 vdd vdd pmos w=4u l=1u
Mn199 o199 o198 0 0 nmos w=2u l=1u
Cl199 o199 0 20f
Mp200 o200 o199 vdd vdd pmos w=4u l=1u
Mn200 o200 o199 0 0 nmos w=2u l=1u
Cl200 o200 0 20f
Mp201 o201 o200 vdd vdd pmos w=4u l=1u
Mn201 o201 o200 0 0 nmos w=2u l=1u
Cl201 o201 0 20f
Mp202 o202 o201 vdd vdd pmos w=4u l=1u
Mn202 o202 o201 0 0 nmos w=2u l=1u
Cl202 o202 0 20f
Mp203 o203 o202 vdd vdd pmos w=4u l=1u
Mn203 o203 o202 0 0 nmos w=2u l=1u
Cl203 o203 0 20f
Mp204 o204 o203 vdd vdd pmos w=4u l=1u
Mn204 o204 o203 0 0 nmos w=2u l=1u
Cl204 o204 0 20f
Mp205 o205 o204 vdd vdd pmos w=4u l=1u
Mn205 o205 o204 0 0 nmos w=2u l=1u
Cl205 o205 0 20f
Mp206 o206 o205 vdd vdd pmos w=4u l=1u
Mn206 o206 o205 0 0 nmos w=2u l=1u
Cl206 o206 0 20f
Mp207 o207 o206 vdd vdd pmos w=4u l=1u
Mn207 o207 o206 0 0 nmos w=2u l=1u
Cl207 o207 0 20f
Mp208 o208 o207 vdd vdd pmos w=4u l=1u
Mn208 o208 o207 0 0 nmos w=2u l=1u
Cl208 o208 0 20f
Mp209 o209 o208 vdd vdd pmos w=4u l=1u
Mn209 o209 o208 0 0 nmos w=2u l=1u
Cl209 o209 0 20f
Mp210 o210 o209 vdd vdd pmos w=4u l=1u
Mn210 o210 o209 0 0 nmos w=2u l=1u
Cl210 o210 0 20f
Mp211 o211 o210 vdd vdd pmos w=4u l=1u
Mn211 o211 o210 0 0 nmos w=2u l=1u
Cl211 o211 0 20f
Mp212 o212 o211 vdd vdd pmos w=4u l=1u
Mn212 o212 o211 0 0 nmos w=2u l=1u
Cl212 o212 0 20f
Mp213 o213 o212 vdd vdd pmos w=4u l=1u
Mn213 o213 o212 0 0 nmos w=2u l=1u
Cl213 o213 0 20f
Mp214 o214 o213 vdd vdd pmos w=4u l=1u
Mn214 o214 o213 0 0 nmos w=2u l=1u
Cl214 o214 0 20f
Mp215 o215 o214 vdd vdd pmos w=4u l=1u
Mn215 o215 o214 0 0 nmos w=2u l=1u
Cl215 o215 0 20f
Mp216 o216 o215 vdd vdd pmos w=4u l=1u
Mn216 o216 o215 0 0 nmos w=2u l=1u
Cl216 o216 0 20f
Mp217 o217 o216 vdd vdd pmos w=4u l=1u
Mn217 o217 o216 0 0 nmos w=2u l=1u
Cl217 o217 0 20f
Mp218 o218 o217 vdd vdd pmos w=4u l=1u
Mn218 o218 o217 0 0 nmos w=2u l=1u
Cl218 o218 0 20f
Mp219 o219 o218 vdd vdd pmos w=4u l=1u
Mn219 o219 o218 0 0 nmos w=2u l=1u
Cl219 o219 0 20f
Mp220 o220 o219 vdd vdd pmos w=4u l=1u
Mn220 o220 o219 0 0 nmos w=2u l=1u
Cl220 o220 0 20f
Mp221 o221 o220 vdd vdd pmos w=4u l=1u
Mn221 o221 o220 0 0 nmos w=2u l=1u
Cl221 o221 0 20f
Mp222 o222 o221 vdd vdd pmos w=4u l=1u
Mn222 o222 o221 0 0 nmos w=2u l=1u
Cl222 o222 0 20f
Mp223 o223 o222 vdd vdd pmos w=4u l=1u
Mn223 o223 o222 0 0 nmos w=2u l=1u
Cl223 o223 0 20f
Mp224 o224 o223 vdd vdd pmos w=4u l=1u
Mn224 o224 o223 0 0 nmos w=2u l=1u
Cl224 o224 0 20f
Mp225 o225 o224 vdd vdd pmos w=4u l=1u
Mn225 o225 o224 0 0 nmos w=2u l=1u
Cl225 o225 0 20f
Mp226 o226 o225 vdd vdd pmos w=4u l=1u
Mn226 o226 o225 0 0 nmos w=2u l=1u
Cl226 o226 0 20f
Mp227 o227 o226 vdd vdd pmos w=4u l=1u
Mn227 o227 o226 0 0 nmos w=2u l=1u
Cl227 o227 0 20f
Mp228 o228 o227 vdd vdd pmos w=4u l=1u
Mn228 o228 o227 0 0 nmos w=2u l=1u
Cl228 o228 0 20f
Mp229 o229 o228 vdd vdd pmos w=4u l=1u
Mn229 o229 o228 0 0 nmos w=2u l=1u
Cl229 o229 0 20f
Mp230 o230 o229 vdd vdd pmos w=4u l=1u
Mn230 o230 o229 0 0 nmos w=2u l=1u
Cl230 o230 0 20f
Mp231 o231 o230 vdd vdd pmos w=4u l=1u
Mn231 o231 o230 0 0 nmos w=2u l=1u
Cl231 o231 0 20f
Mp232 o232 o231 vdd vdd pmos w=4u l=1u
Mn232 o232 o231 0 0 nmos w=2u l=1u
Cl232 o232 0 20f
Mp233 o233 o232 vdd vdd pmos w=4u l=1u
Mn233 o233 o232 0 0 nmos w=2u l=1u
Cl233 o233 0 20f
Mp234 o234 o233 vdd vdd pmos w=4u l=1u
Mn234 o234 o233 0 0 nmos w=2u l=1u
Cl234 o234 0 20f
Mp235 o235 o234 vdd vdd pmos w=4u l=1u
Mn235 o235 o234 0 0 nmos w=2u l=1u
Cl235 o235 0 20f
Mp236 o236 o235 vdd vdd pmos w=4u l=1u
Mn236 o236 o235 0 0 nmos w=2u l=1u
Cl236 o236 0 20f
Mp237 o237 o236 vdd vdd pmos w=4u l=1u
Mn237 o237 o236 0 0 nmos w=2u l=1u
Cl237 o237 0 20f
Mp238 o238 o237 vdd vdd pmos w=4u l=1u
Mn238 o238 o237 0 0 nmos w=2u l=1u
Cl238 o238 0 20f
Mp239 o239 o238 vdd vdd pmos w=4u l=1u
Mn239 o239 o238 0 0 nmos w=2u l=1u
Cl239 o239 0 20f
Mp240 o240 o239 vdd vdd pmos w=4u l=1u
Mn240 o240 o239 0 0 nmos w=2u l=1u
Cl240 o240 0 20f
Mp241 o241 o240 vdd vdd pmos w=4u l=1u
Mn241 o241 o240 0 0 nmos w=2u l=1u
Cl241 o241 0 20f
Mp242 o242 o241 vdd vdd pmos w=4u l=1u
Mn242 o242 o241 0 0 nmos w=2u l=1u
Cl242 o242 0 20f
Mp243 o243 o242 vdd vdd pmos w=4u l=1u
Mn243 o243 o242 0 0 nmos w=2u l=1u
Cl243 o243 0 20f
Mp244 o244 o243 vdd vdd pmos w=4u l=1u
Mn244 o244 o243 0 0 nmos w=2u l=1u
Cl244 o244 0 20f
Mp245 o245 o244 vdd vdd pmos w=4u l=1u
Mn245 o245 o244 0 0 nmos w=2u l=1u
Cl245 o245 0 20f
Mp246 o246 o245 vdd vdd pmos w=4u l=1u
Mn246 o246 o245 0 0 nmos w=2u l=1u
Cl246 o246 0 20f
Mp247 o247 o246 vdd vdd pmos w=4u l=1u
Mn247 o247 o246 0 0 nmos w=2u l=1u
Cl247 o247 0 20f
Mp248 o248 o247 vdd vdd pmos w=4u l=1u
Mn248 o248 o247 0 0 nmos w=2u l=1u
Cl248 o248 0 20f
Mp249 o249 o248 vdd vdd pmos w=4u l=1u
Mn249 o249 o248 0 0 nmos w=2u l=1u
Cl249 o249 0 20f
Mp250 o250 o249 vdd vdd pmos w=4u l=1u
Mn250 o250 o249 0 0 nmos w=2u l=1u
Cl250 o250 0 20f
Mp251 o251 o250 vdd vdd pmos w=4u l=1u
Mn251 o251 o250 0 0 nmos w=2u l=1u
Cl251 o251 0 20f
Mp252 o252 o251 vdd vdd pmos w=4u l=1u
Mn252 o252 o251 0 0 nmos w=2u l=1u
Cl252 o252 0 20f
Mp253 o253 o252 vdd vdd pmos w=4u l=1u
Mn253 o253 o252 0 0 nmos w=2u l=1u
Cl253 o253 0 20f
Mp254 o254 o253 vdd vdd pmos w=4u l=1u
Mn254 o254 o253 0 0 nmos w=2u l=1u
Cl254 o254 0 20f
Mp255 o255 o254 vdd vdd pmos w=4u l=1u
Mn255 o255 o254 0 0 nmos w=2u l=1u
Cl255 o255 0 20f
Mp256 o256 o255 vdd vdd pmos w=4u l=1u
Mn256 o256 o255 0 0 nmos w=2u l=1u
Cl256 o256 0 20f
Mp257 o257 o256 vdd vdd pmos w=4u l=1u
Mn257 o257 o256 0 0 nmos w=2u l=1u
Cl257 o257 0 20f
Mp258 o258 o257 vdd vdd pmos w=4u l=1u
Mn258 o258 o257 0 0 nmos w=2u l=1u
Cl258 o258 0 20f
Mp259 o259 o258 vdd vdd pmos w=4u l=1u
Mn259 o259 o258 0 0 nmos w=2u l=1u
Cl259 o259 0 20f
Mp260 o260 o259 vdd vdd pmos w=4u l=1u
Mn260 o260 o259 0 0 nmos w=2u l=1u
Cl260 o260 0 20f
Mp261 o261 o260 vdd vdd pmos w=4u l=1u
Mn261 o261 o260 0 0 nmos w=2u l=1u
Cl261 o261 0 20f
Mp262 o262 o261 vdd vdd pmos w=4u l=1u
Mn262 o262 o261 0 0 nmos w=2u l=1u
Cl262 o262 0 20f
Mp263 o263 o262 vdd vdd pmos w=4u l=1u
Mn263 o263 o262 0 0 nmos w=2u l=1u
Cl263 o263 0 20f
Mp264 o264 o263 vdd vdd pmos w=4u l=1u
Mn264 o264 o263 0 0 nmos w=2u l=1u
Cl264 o264 0 20f
Mp265 o265 o264 vdd vdd pmos w=4u l=1u
Mn265 o265 o264 0 0 nmos w=2u l=1u
Cl265 o265 0 20f
Mp266 o266 o265 vdd vdd pmos w=4u l=1u
Mn266 o266 o265 0 0 nmos w=2u l=1u
Cl266 o266 0 20f
Mp267 o267 o266 vdd vdd pmos w=4u l=1u
Mn267 o267 o266 0 0 nmos w=2u l=1u
Cl267 o267 0 20f
Mp268 o268 o267 vdd vdd pmos w=4u l=1u
Mn268 o268 o267 0 0 nmos w=2u l=1u
Cl268 o268 0 20f
Mp269 o269 o268 vdd vdd pmos w=4u l=1u
Mn269 o269 o268 0 0 nmos w=2u l=1u
Cl269 o269 0 20f
Mp270 o270 o269 vdd vdd pmos w=4u l=1u
Mn270 o270 o269 0 0 nmos w=2u l=1u
Cl270 o270 0 20f
Mp271 o271 o270 vdd vdd pmos w=4u l=1u
Mn271 o271 o270 0 0 nmos w=2u l=1u
Cl271 o271 0 20f
Mp272 o272 o271 vdd vdd pmos w=4u l=1u
Mn272 o272 o271 0 0 nmos w=2u l=1u
Cl272 o272 0 20f
Mp273 o273 o272 vdd vdd pmos w=4u l=1u
Mn273 o273 o272 0 0 nmos w=2u l=1u
Cl273 o273 0 20f
Mp274 o274 o273 vdd vdd pmos w=4u l=1u
Mn274 o274 o273 0 0 nmos w=2u l=1u
Cl274 o274 0 20f
Mp275 o275 o274 vdd vdd pmos w=4u l=1u
Mn275 o275 o274 0 0 nmos w=2u l=1u
Cl275 o275 0 20f
Mp276 o276 o275 vdd vdd pmos w=4u l=1u
Mn276 o276 o275 0 0 nmos w=2u l=1u
Cl276 o276 0 20f
Mp277 o277 o276 vdd vdd pmos w=4u l=1u
Mn277 o277 o276 0 0 nmos w=2u l=1u
Cl277 o277 0 20f
Mp278 o278 o277 vdd vdd pmos w=4u l=1u
Mn278 o278 o277 0 0 nmos w=2u l=1u
Cl278 o278 0 20f
Mp279 o279 o278 vdd vdd pmos w=4u l=1u
Mn279 o279 o278 0 0 nmos w=2u l=1u
Cl279 o279 0 20f
Mp280 o280 o279 vdd vdd pmos w=4u l=1u
Mn280 o280 o279 0 0 nmos w=2u l=1u
Cl280 o280 0 20f
Mp281 o281 o280 vdd vdd pmos w=4u l=1u
Mn281 o281 o280 0 0 nmos w=2u l=1u
Cl281 o281 0 20f
Mp282 o282 o281 vdd vdd pmos w=4u l=1u
Mn282 o282 o281 0 0 nmos w=2u l=1u
Cl282 o282 0 20f
Mp283 o283 o282 vdd vdd pmos w=4u l=1u
Mn283 o283 o282 0 0 nmos w=2u l=1u
Cl283 o283 0 20f
Mp284 o284 o283 vdd vdd pmos w=4u l=1u
Mn284 o284 o283 0 0 nmos w=2u l=1u
Cl284 o284 0 20f
Mp285 o285 o284 vdd vdd pmos w=4u l=1u
Mn285 o285 o284 0 0 nmos w=2u l=1u
Cl285 o285 0 20f
Mp286 o286 o285 vdd vdd pmos w=4u l=1u
Mn286 o286 o285 0 0 nmos w=2u l=1u
Cl286 o286 0 20f
Mp287 o287 o286 vdd vdd pmos w=4u l=1u
Mn287 o287 o286 0 0 nmos w=2u l=1u
Cl287 o287 0 20f
Mp288 o288 o287 vdd vdd pmos w=4u l=1u
Mn288 o288 o287 0 0 nmos w=2u l=1u
Cl288 o288 0 20f
Mp289 o289 o288 vdd vdd pmos w=4u l=1u
Mn289 o289 o288 0 0 nmos w=2u l=1u
Cl289 o289 0 20f
Mp290 o290 o289 vdd vdd pmos w=4u l=1u
Mn290 o290 o289 0 0 nmos w=2u l=1u
Cl290 o290 0 20f
Mp291 o291 o290 vdd vdd pmos w=4u l=1u
Mn291 o291 o290 0 0 nmos w=2u l=1u
Cl291 o291 0 20f
Mp292 o292 o291 vdd vdd pmos w=4u l=1u
Mn292 o292 o291 0 0 nmos w=2u l=1u
Cl292 o292 0 20f
Mp293 o293 o292 vdd vdd pmos w=4u l=1u
Mn293 o293 o292 0 0 nmos w=2u l=1u
Cl293 o293 0 20f
Mp294 o294 o293 vdd vdd pmos w=4u l=1u
Mn294 o294 o293 0 0 nmos w=2u l=1u
Cl294 o294 0 20f
Mp295 o295 o294 vdd vdd pmos w=4u l=1u
Mn295 o295 o294 0 0 nmos w=2u l=1u
Cl295 o295 0 20f
Mp296 o296 o295 vdd vdd pmos w=4u l=1u
Mn296 o296 o295 0 0 nmos w=2u l=1u
Cl296 o296 0 20f
Mp297 o297 o296 vdd vdd pmos w=4u l=1u
Mn297 o297 o296 0 0 nmos w=2u l=1u
Cl297 o297 0 20f
Mp298 o298 o297 vdd vdd pmos w=4u l=1u
Mn298 o298 o297 0 0 nmos w=2u l=1u
Cl298 o298 0 20f
Mp299 o299 o298 vdd vdd pmos w=4u l=1u
Mn299 o299 o298 0 0 nmos w=2u l=1u
Cl299 o299 0 20f
Mp300 o300 o299 vdd vdd pmos w=4u l=1u
Mn300 o300 o299 0 0 nmos w=2u l=1u
Cl300 o300 0 20f
Mp301 o301 o300 vdd vdd pmos w=4u l=1u
Mn301 o301 o300 0 0 nmos w=2u l=1u
Cl301 o301 0 20f
Mp302 o302 o301 vdd vdd pmos w=4u l=1u
Mn302 o302 o301 0 0 nmos w=2u l=1u
Cl302 o302 0 20f
Mp303 o303 o302 vdd vdd pmos w=4u l=1u
Mn303 o303 o302 0 0 nmos w=2u l=1u
Cl303 o303 0 20f
Mp304 o304 o303 vdd vdd pmos w=4u l=1u
Mn304 o304 o303 0 0 nmos w=2u l=1u
Cl304 o304 0 20f
Mp305 o305 o304 vdd vdd pmos w=4u l=1u
Mn305 o305 o304 0 0 nmos w=2u l=1u
Cl305 o305 0 20f
Mp306 o306 o305 vdd vdd pmos w=4u l=1u
Mn306 o306 o305 0 0 nmos w=2u l=1u
Cl306 o306 0 20f
Mp307 o307 o306 vdd vdd pmos w=4u l=1u
Mn307 o307 o306 0 0 nmos w=2u l=1u
Cl307 o307 0 20f
Mp308 o308 o307 vdd vdd pmos w=4u l=1u
Mn308 o308 o307 0 0 nmos w=2u l=1u
Cl308 o308 0 20f
Mp309 o309 o308 vdd vdd pmos w=4u l=1u
Mn309 o309 o308 0 0 nmos w=2u l=1u
Cl309 o309 0 20f
Mp310 o310 o309 vdd vdd pmos w=4u l=1u
Mn310 o310 o309 0 0 nmos w=2u l=1u
Cl310 o310 0 20f
Mp311 o311 o310 vdd vdd pmos w=4u l=1u
Mn311 o311 o310 0 0 nmos w=2u l=1u
Cl311 o311 0 20f
Mp312 o312 o311 vdd vdd pmos w=4u l=1u
Mn312 o312 o311 0 0 nmos w=2u l=1u
Cl312 o312 0 20f
Mp313 o313 o312 vdd vdd pmos w=4u l=1u
Mn313 o313 o312 0 0 nmos w=2u l=1u
Cl313 o313 0 20f
Mp314 o314 o313 vdd vdd pmos w=4u l=1u
Mn314 o314 o313 0 0 nmos w=2u l=1u
Cl314 o314 0 20f
Mp315 o315 o314 vdd vdd pmos w=4u l=1u
Mn315 o315 o314 0 0 nmos w=2u l=1u
Cl315 o315 0 20f
Mp316 o316 o315 vdd vdd pmos w=4u l=1u
Mn316 o316 o315 0 0 nmos w=2u l=1u
Cl316 o316 0 20f
Mp317 o317 o316 vdd vdd pmos w=4u l=1u
Mn317 o317 o316 0 0 nmos w=2u l=1u
Cl317 o317 0 20f
Mp318 o318 o317 vdd vdd pmos w=4u l=1u
Mn318 o318 o317 0 0 nmos w=2u l=1u
Cl318 o318 0 20f
Mp319 o319 o318 vdd vdd pmos w=4u l=1u
Mn319 o319 o318 0 0 nmos w=2u l=1u
Cl319 o319 0 20f
Mp320 o320 o319 vdd vdd pmos w=4u l=1u
Mn320 o320 o319 0 0 nmos w=2u l=1u
Cl320 o320 0 20f
Mp321 o321 o320 vdd vdd pmos w=4u l=1u
Mn321 o321 o320 0 0 nmos w=2u l=1u
Cl321 o321 0 20f
Mp322 o322 o321 vdd vdd pmos w=4u l=1u
Mn322 o322 o321 0 0 nmos w=2u l=1u
Cl322 o322 0 20f
Mp323 o323 o322 vdd vdd pmos w=4u l=1u
Mn323 o323 o322 0 0 nmos w=2u l=1u
Cl323 o323 0 20f
Mp324 o324 o323 vdd vdd pmos w=4u l=1u
Mn324 o324 o323 0 0 nmos w=2u l=1u
Cl324 o324 0 20f
Mp325 o325 o324 vdd vdd pmos w=4u l=1u
Mn325 o325 o324 0 0 nmos w=2u l=1u
Cl325 o325 0 20f
Mp326 o326 o325 vdd vdd pmos w=4u l=1u
Mn326 o326 o325 0 0 nmos w=2u l=1u
Cl326 o326 0 20f
Mp327 o327 o326 vdd vdd pmos w=4u l=1u
Mn327 o327 o326 0 0 nmos w=2u l=1u
Cl327 o327 0 20f
Mp328 o328 o327 vdd vdd pmos w=4u l=1u
Mn328 o328 o327 0 0 nmos w=2u l=1u
Cl328 o328 0 20f
Mp329 o329 o328 vdd vdd pmos w=4u l=1u
Mn329 o329 o328 0 0 nmos w=2u l=1u
Cl329 o329 0 20f
Mp330 o330 o329 vdd vdd pmos w=4u l=1u
Mn330 o330 o329 0 0 nmos w=2u l=1u
Cl330 o330 0 20f
Mp331 o331 o330 vdd vdd pmos w=4u l=1u
Mn331 o331 o330 0 0 nmos w=2u l=1u
Cl331 o331 0 20f
Mp332 o332 o331 vdd vdd pmos w=4u l=1u
Mn332 o332 o331 0 0 nmos w=2u l=1u
Cl332 o332 0 20f
Mp333 o333 o332 vdd vdd pmos w=4u l=1u
Mn333 o333 o332 0 0 nmos w=2u l=1u
Cl333 o333 0 20f
Mp334 o334 o333 vdd vdd pmos w=4u l=1u
Mn334 o334 o333 0 0 nmos w=2u l=1u
Cl334 o334 0 20f
Mp335 o335 o334 vdd vdd pmos w=4u l=1u
Mn335 o335 o334 0 0 nmos w=2u l=1u
Cl335 o335 0 20f
Mp336 o336 o335 vdd vdd pmos w=4u l=1u
Mn336 o336 o335 0 0 nmos w=2u l=1u
Cl336 o336 0 20f
Mp337 o337 o336 vdd vdd pmos w=4u l=1u
Mn337 o337 o336 0 0 nmos w=2u l=1u
Cl337 o337 0 20f
Mp338 o338 o337 vdd vdd pmos w=4u l=1u
Mn338 o338 o337 0 0 nmos w=2u l=1u
Cl338 o338 0 20f
Mp339 o339 o338 vdd vdd pmos w=4u l=1u
Mn339 o339 o338 0 0 nmos w=2u l=1u
Cl339 o339 0 20f
Mp340 o340 o339 vdd vdd pmos w=4u l=1u
Mn340 o340 o339 0 0 nmos w=2u l=1u
Cl340 o340 0 20f
Mp341 o341 o340 vdd vdd pmos w=4u l=1u
Mn341 o341 o340 0 0 nmos w=2u l=1u
Cl341 o341 0 20f
Mp342 o342 o341 vdd vdd pmos w=4u l=1u
Mn342 o342 o341 0 0 nmos w=2u l=1u
Cl342 o342 0 20f
Mp343 o343 o342 vdd vdd pmos w=4u l=1u
Mn343 o343 o342 0 0 nmos w=2u l=1u
Cl343 o343 0 20f
Mp344 o344 o343 vdd vdd pmos w=4u l=1u
Mn344 o344 o343 0 0 nmos w=2u l=1u
Cl344 o344 0 20f
Mp345 o345 o344 vdd vdd pmos w=4u l=1u
Mn345 o345 o344 0 0 nmos w=2u l=1u
Cl345 o345 0 20f
Mp346 o346 o345 vdd vdd pmos w=4u l=1u
Mn346 o346 o345 0 0 nmos w=2u l=1u
Cl346 o346 0 20f
Mp347 o347 o346 vdd vdd pmos w=4u l=1u
Mn347 o347 o346 0 0 nmos w=2u l=1u
Cl347 o347 0 20f
Mp348 o348 o347 vdd vdd pmos w=4u l=1u
Mn348 o348 o347 0 0 nmos w=2u l=1u
Cl348 o348 0 20f
Mp349 o349 o348 vdd vdd pmos w=4u l=1u
Mn349 o349 o348 0 0 nmos w=2u l=1u
Cl349 o349 0 20f
Mp350 o350 o349 vdd vdd pmos w=4u l=1u
Mn350 o350 o349 0 0 nmos w=2u l=1u
Cl350 o350 0 20f
Mp351 o351 o350 vdd vdd pmos w=4u l=1u
Mn351 o351 o350 0 0 nmos w=2u l=1u
Cl351 o351 0 20f
Mp352 o352 o351 vdd vdd pmos w=4u l=1u
Mn352 o352 o351 0 0 nmos w=2u l=1u
Cl352 o352 0 20f
Mp353 o353 o352 vdd vdd pmos w=4u l=1u
Mn353 o353 o352 0 0 nmos w=2u l=1u
Cl353 o353 0 20f
Mp354 o354 o353 vdd vdd pmos w=4u l=1u
Mn354 o354 o353 0 0 nmos w=2u l=1u
Cl354 o354 0 20f
Mp355 o355 o354 vdd vdd pmos w=4u l=1u
Mn355 o355 o354 0 0 nmos w=2u l=1u
Cl355 o355 0 20f
Mp356 o356 o355 vdd vdd pmos w=4u l=1u
Mn356 o356 o355 0 0 nmos w=2u l=1u
Cl356 o356 0 20f
Mp357 o357 o356 vdd vdd pmos w=4u l=1u
Mn357 o357 o356 0 0 nmos w=2u l=1u
Cl357 o357 0 20f
Mp358 o358 o357 vdd vdd pmos w=4u l=1u
Mn358 o358 o357 0 0 nmos w=2u l=1u
Cl358 o358 0 20f
Mp359 o359 o358 vdd vdd pmos w=4u l=1u
Mn359 o359 o358 0 0 nmos w=2u l=1u
Cl359 o359 0 20f
Mp360 o360 o359 vdd vdd pmos w=4u l=1u
Mn360 o360 o359 0 0 nmos w=2u l=1u
Cl360 o360 0 20f
Mp361 o361 o360 vdd vdd pmos w=4u l=1u
Mn361 o361 o360 0 0 nmos w=2u l=1u
Cl361 o361 0 20f
Mp362 o362 o361 vdd vdd pmos w=4u l=1u
Mn362 o362 o361 0 0 nmos w=2u l=1u
Cl362 o362 0 20f
Mp363 o363 o362 vdd vdd pmos w=4u l=1u
Mn363 o363 o362 0 0 nmos w=2u l=1u
Cl363 o363 0 20f
Mp364 o364 o363 vdd vdd pmos w=4u l=1u
Mn364 o364 o363 0 0 nmos w=2u l=1u
Cl364 o364 0 20f
Mp365 o365 o364 vdd vdd pmos w=4u l=1u
Mn365 o365 o364 0 0 nmos w=2u l=1u
Cl365 o365 0 20f
Mp366 o366 o365 vdd vdd pmos w=4u l=1u
Mn366 o366 o365 0 0 nmos w=2u l=1u
Cl366 o366 0 20f
Mp367 o367 o366 vdd vdd pmos w=4u l=1u
Mn367 o367 o366 0 0 nmos w=2u l=1u
Cl367 o367 0 20f
Mp368 o368 o367 vdd vdd pmos w=4u l=1u
Mn368 o368 o367 0 0 nmos w=2u l=1u
Cl368 o368 0 20f
Mp369 o369 o368 vdd vdd pmos w=4u l=1u
Mn369 o369 o368 0 0 nmos w=2u l=1u
Cl369 o369 0 20f
Mp370 o370 o369 vdd vdd pmos w=4u l=1u
Mn370 o370 o369 0 0 nmos w=2u l=1u
Cl370 o370 0 20f
Mp371 o371 o370 vdd vdd pmos w=4u l=1u
Mn371 o371 o370 0 0 nmos w=2u l=1u
Cl371 o371 0 20f
Mp372 o372 o371 vdd vdd pmos w=4u l=1u
Mn372 o372 o371 0 0 nmos w=2u l=1u
Cl372 o372 0 20f
Mp373 o373 o372 vdd vdd pmos w=4u l=1u
Mn373 o373 o372 0 0 nmos w=2u l=1u
Cl373 o373 0 20f
Mp374 o374 o373 vdd vdd pmos w=4u l=1u
Mn374 o374 o373 0 0 nmos w=2u l=1u
Cl374 o374 0 20f
Mp375 o375 o374 vdd vdd pmos w=4u l=1u
Mn375 o375 o374 0 0 nmos w=2u l=1u
Cl375 o375 0 20f
Mp376 o376 o375 vdd vdd pmos w=4u l=1u
Mn376 o376 o375 0 0 nmos w=2u l=1u
Cl376 o376 0 20f
Mp377 o377 o376 vdd vdd pmos w=4u l=1u
Mn377 o377 o376 0 0 nmos w=2u l=1u
Cl377 o377 0 20f
Mp378 o378 o377 vdd vdd pmos w=4u l=1u
Mn378 o378 o377 0 0 nmos w=2u l=1u
Cl378 o378 0 20f
Mp379 o379 o378 vdd vdd pmos w=4u l=1u
Mn379 o379 o378 0 0 nmos w=2u l=1u
Cl379 o379 0 20f
Mp380 o380 o379 vdd vdd pmos w=4u l=1u
Mn380 o380 o379 0 0 nmos w=2u l=1u
Cl380 o380 0 20f
Mp381 o381 o380 vdd vdd pmos w=4u l=1u
Mn381 o381 o380 0 0 nmos w=2u l=1u
Cl381 o381 0 20f
Mp382 o382 o381 vdd vdd pmos w=4u l=1u
Mn382 o382 o381 0 0 nmos w=2u l=1u
Cl382 o382 0 20f
Mp383 o383 o382 vdd vdd pmos w=4u l=1u
Mn383 o383 o382 0 0 nmos w=2u l=1u
Cl383 o383 0 20f
Mp384 o384 o383 vdd vdd pmos w=4u l=1u
Mn384 o384 o383 0 0 nmos w=2u l=1u
Cl384 o384 0 20f
Mp385 o385 o384 vdd vdd pmos w=4u l=1u
Mn385 o385 o384 0 0 nmos w=2u l=1u
Cl385 o385 0 20f
Mp386 o386 o385 vdd vdd pmos w=4u l=1u
Mn386 o386 o385 0 0 nmos w=2u l=1u
Cl386 o386 0 20f
Mp387 o387 o386 vdd vdd pmos w=4u l=1u
Mn387 o387 o386 0 0 nmos w=2u l=1u
Cl387 o387 0 20f
Mp388 o388 o387 vdd vdd pmos w=4u l=1u
Mn388 o388 o387 0 0 nmos w=2u l=1u
Cl388 o388 0 20f
Mp389 o389 o388 vdd vdd pmos w=4u l=1u
Mn389 o389 o388 0 0 nmos w=2u l=1u
Cl389 o389 0 20f
Mp390 o390 o389 vdd vdd pmos w=4u l=1u
Mn390 o390 o389 0 0 nmos w=2u l=1u
Cl390 o390 0 20f
Mp391 o391 o390 vdd vdd pmos w=4u l=1u
Mn391 o391 o390 0 0 nmos w=2u l=1u
Cl391 o391 0 20f
Mp392 o392 o391 vdd vdd pmos w=4u l=1u
Mn392 o392 o391 0 0 nmos w=2u l=1u
Cl392 o392 0 20f
Mp393 o393 o392 vdd vdd pmos w=4u l=1u
Mn393 o393 o392 0 0 nmos w=2u l=1u
Cl393 o393 0 20f
Mp394 o394 o393 vdd vdd pmos w=4u l=1u
Mn394 o394 o393 0 0 nmos w=2u l=1u
Cl394 o394 0 20f
Mp395 o395 o394 vdd vdd pmos w=4u l=1u
Mn395 o395 o394 0 0 nmos w=2u l=1u
Cl395 o395 0 20f
Mp396 o396 o395 vdd vdd pmos w=4u l=1u
Mn396 o396 o395 0 0 nmos w=2u l=1u
Cl396 o396 0 20f
Mp397 o397 o396 vdd vdd pmos w=4u l=1u
Mn397 o397 o396 0 0 nmos w=2u l=1u
Cl397 o397 0 20f
Mp398 o398 o397 vdd vdd pmos w=4u l=1u
Mn398 o398 o397 0 0 nmos w=2u l=1u
Cl398 o398 0 20f
Mp399 o399 o398 vdd vdd pmos w=4u l=1u
Mn399 o399 o398 0 0 nmos w=2u l=1u
Cl399 o399 0 20f
Mp400 o400 o399 vdd vdd pmos w=4u l=1u
Mn400 o400 o399 0 0 nmos w=2u l=1u
Cl400 o400 0 20f
.model nmos nmos level=1 vto=0.7 kp=120u lambda=0.02 gamma=0.4 phi=0.7
.model pmos pmos level=1 vto=-0.7 kp=40u lambda=0.03 gamma=0.4 phi=0.7
.tran 0.5n 150n
.print tran v(o400)
.end
