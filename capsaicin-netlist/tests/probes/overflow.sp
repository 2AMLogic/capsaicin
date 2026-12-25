* expression probe: a literal too large for a double, inlined and through a parameter; ngspice reads it as infinity, so 1/inf is 0; every value is v(o<id>) at the operating point
* observe: oinline othrough
* compared against ngspice in overflow.expected (tests/probes/update_expected.sh)
.param inline = {1/1e400}
.param q = 1e400
.param through = {1/q}
vinline oinline 0 {inline}
vthrough othrough 0 {through}
.op
