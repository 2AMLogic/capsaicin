* Small inverter chain: 100 CMOS inverters (level-1 MOS), 105 equations.
* Self-authored profiling deck for capsaicin-profile; no PDK models.
* The input pulse (80 ns period) propagates down the chain, so every stage
* switches during the run and the transient needs many timepoints.
.title inv chain 100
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
.model nmos nmos level=1 vto=0.7 kp=120u lambda=0.02 gamma=0.4 phi=0.7
.model pmos pmos level=1 vto=-0.7 kp=40u lambda=0.03 gamma=0.4 phi=0.7
.tran 1n 500n
.print tran v(o100)
.end
