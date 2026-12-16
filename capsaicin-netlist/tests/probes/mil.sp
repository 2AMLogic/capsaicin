* expression probe: the mil suffix, where two evaluators disagreed; every value is v(o<id>) at the operating point
* observe: omil omil_bare
* compared against ngspice in mil.expected (tests/probes/update_expected.sh)
.param mil = {1mil}
.param mil_bare = 1mil
vmil omil 0 {mil}
vmil_bare omil_bare 0 {mil_bare}
.op
