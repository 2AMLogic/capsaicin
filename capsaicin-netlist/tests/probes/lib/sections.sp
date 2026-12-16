* Sections for ../endl_other_name.sp. slow is closed by a bare .endl; fast and
* typical are closed under another name; decoy follows typical and no deck
* selects it, so oleak shows whether a mismatched .endl ends its section.
.lib slow
.param vslow=0.5
.endl
.lib fast
.param vfast=3.25
.endl slow
.lib typical
.param vtyp=1.5 vleak=9.5
.endl fast
.lib decoy
.param vleak=0.125
.endl decoy
