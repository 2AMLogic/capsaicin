* Drain sweep driven from a .control block with no .print line: in batch
* mode ngspice runs the control block and exits without its accounting block.
.title mos dc sweep control
vd d 0 5
vg g 0 0
M1 d g 0 0 nmos w=2u l=1u
.model nmos nmos level=1 vto=0.7 kp=120u
.control
dc vg 0 5 0.25
wrdata control_section_out.txt @m1[id]
.endc
.end
