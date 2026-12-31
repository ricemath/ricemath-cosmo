Continue number forms revision 2 and resolve the retained fixture-check findings.
Read the repository plan and rules, then inspect the existing generated forms and fixture checker.
Keep fixture contents and handwritten numerical functions unchanged; narrow any checker exclusion to generated number forms.
Run focused gate steps and Rust tests; leave the full gate to the factory as required by this session.
Reproduced all 15 retained fixture-check errors; generator check passes for 16 modules. The fixture checker currently treats every generated Rust file as an oracle fixture; crate-root exports also need completion.
Added a Rust regression for manifest exemptions and tamper detection before changing the checker; compiling it now. Added crate-root re-exports and a ratio/integer bit-equality regression.
