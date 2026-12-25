* expression probe: Kelvin sign suffixes and names; every value is v(o<id>) at the operating point
* observe: okelvin okelvin_bare okelvin_exp okelvin_exp_bare okilo okelvin_name okelvin_name_bare ok_name ok_name_bare
* compared against ngspice in kelvin_sign.expected (tests/probes/update_expected.sh)
.param kelvin = {1K}
.param kelvin_bare = 1K
.param kelvin_exp = {1e3K}
.param kelvin_exp_bare = 1e3K
.param kilo = {1K}
.param K = 5
.param k = 7
.param kelvin_name = {K*2}
.param kelvin_name_bare = K
.param k_name = {K*2}
.param k_name_bare = K
vkelvin okelvin 0 {kelvin}
vkelvin_bare okelvin_bare 0 {kelvin_bare}
vkelvin_exp okelvin_exp 0 {kelvin_exp}
vkelvin_exp_bare okelvin_exp_bare 0 {kelvin_exp_bare}
vkilo okilo 0 {kilo}
vkelvin_name okelvin_name 0 {kelvin_name}
vkelvin_name_bare okelvin_name_bare 0 {kelvin_name_bare}
vk_name ok_name 0 {k_name}
vk_name_bare ok_name_bare 0 {k_name_bare}
.op
