* expression probe: the atto suffix, where two evaluators disagreed; every value is v(o<id>) at the operating point
* observe: oatto oatto_bare oatto_scaled
* compared against ngspice in atto.expected (tests/probes/update_expected.sh)
.param atto = {1a}
.param atto_bare = 1a
.param atto_scaled = {2.5a}
vatto oatto 0 {atto}
vatto_bare oatto_bare 0 {atto_bare}
vatto_scaled oatto_scaled 0 {atto_scaled}
.op
