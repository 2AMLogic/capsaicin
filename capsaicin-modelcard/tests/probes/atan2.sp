* expression probe: atan2, an extension both crates share; every value is v(o<id>) at the operating point
* observe: oatan2_unit oatan2_order
* no oracle value: ngspice's .param evaluator has no atan2. What it printed is in atan2.refused
.param atan2_unit = {atan2(1, 1)}
.param atan2_order = {atan2(1, 2)}
vatan2_unit oatan2_unit 0 {atan2_unit}
vatan2_order oatan2_order 0 {atan2_order}
.op
