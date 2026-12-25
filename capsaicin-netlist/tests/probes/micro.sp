* expression probe: the micro sign as a suffix, where two evaluators disagreed; every value is v(o<id>) at the operating point
* observe: omicro omicro_bare omicro_unit
* compared against ngspice in micro.expected (tests/probes/update_expected.sh)
.param micro = {1µ}
.param micro_bare = 1µ
.param micro_unit = {10µF}
vmicro omicro 0 {micro}
vmicro_bare omicro_bare 0 {micro_bare}
vmicro_unit omicro_unit 0 {micro_unit}
.op
