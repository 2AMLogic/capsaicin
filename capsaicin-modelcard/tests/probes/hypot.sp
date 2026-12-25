* expression probe: hypot, an extension both crates share; every value is v(o<id>) at the operating point
* observe: ohypot_3_4 ohypot_5_12
* no oracle value: ngspice's .param evaluator has no hypot. What it printed is in hypot.refused
.param hypot_3_4 = {hypot(3, 4)}
.param hypot_5_12 = {hypot(5, 12)}
vhypot_3_4 ohypot_3_4 0 {hypot_3_4}
vhypot_5_12 ohypot_5_12 0 {hypot_5_12}
.op
