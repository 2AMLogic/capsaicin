* Subcircuit parameter references wait for the final local assignment.
* observe: enabled before after self_before self_after
.param gain=1
X1 enabled before after stage
X2 self_before self_after self_ref
.subckt stage enabled before after
.param gain=5
.param enabled={gain>3}
.param early={gain}
.param gain=7
.param late={gain}
V1 enabled 0 {enabled}
V2 before 0 {early}
V3 after 0 {late}
.ends stage
.subckt self_ref before after
.param early={gain}
.param gain={gain+increment}
.param increment=6
.param late={gain}
V1 before 0 {early}
V2 after 0 {late}
.ends self_ref
.op
