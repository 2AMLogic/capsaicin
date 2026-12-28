`ifdef SMOKE_DISCIPLINES
`else
`define SMOKE_DISCIPLINES
nature Charge;
  units = "C";
  access = Q;
  abstol = 1e-15;
endnature
nature Flux;
  units = "Wb";
  access = Phi;
  abstol = 1e-15;
endnature
nature Voltage;
  units = "V";
  access = V;
  idt_nature = Flux;
`ifdef SMOKE_VOLTAGE_ABSTOL
  abstol = `SMOKE_VOLTAGE_ABSTOL;
`else
  abstol = 1e-6;
`endif
endnature
nature Current;
  units = "A";
  access = I;
  idt_nature = Charge;
`ifdef SMOKE_CURRENT_ABSTOL
  abstol = `SMOKE_CURRENT_ABSTOL;
`else
  abstol = 1e-12;
`endif
endnature
discipline electrical;
  potential Voltage;
  flow Current;
enddiscipline
`endif
