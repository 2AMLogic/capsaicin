* expression probe: the Kelvin sign is unit text; every value is v(o<id>) at the operating point
* observe: okelvin okelvin_bare okelvin_exp okelvin_exp_bare okilo
* compared against ngspice in kelvin_sign.expected (tests/probes/update_expected.sh)
.param kelvin = {1K}
.param kelvin_bare = 1K
.param kelvin_exp = {1e3K}
.param kelvin_exp_bare = 1e3K
.param kilo = {1K}
vkelvin okelvin 0 {kelvin}
vkelvin_bare okelvin_bare 0 {kelvin_bare}
vkelvin_exp okelvin_exp 0 {kelvin_exp}
vkelvin_exp_bare okelvin_exp_bare 0 {kelvin_exp_bare}
vkilo okilo 0 {kilo}
.op
