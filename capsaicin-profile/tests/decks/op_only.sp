* Single inverter operating point, no transient: ngspice prints no
* "Initial Transient Solution" marker for this deck.
.title inverter op
Vdd vdd 0 5
Vin in 0 2.5
Mp1 nout in vdd vdd pmos w=4u l=1u
Mn1 nout in 0 0 nmos w=2u l=1u
.model nmos nmos level=1 vto=0.7 kp=120u
.model pmos pmos level=1 vto=-0.7 kp=40u
.op
.print op all
.end
