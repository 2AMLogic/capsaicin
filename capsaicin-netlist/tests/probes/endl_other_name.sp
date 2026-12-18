* library sections closed under another name or by a bare .endl: ngspice 47 reads them anyway
* observe: oslow ofast otyp oleak
.lib lib/sections.sp slow
.lib lib/sections.sp fast
.lib lib/sections.sp typical
Vslow oslow 0 {vslow}
Vfast ofast 0 {vfast}
Vtyp otyp 0 {vtyp}
Vleak oleak 0 {vleak}
.op
