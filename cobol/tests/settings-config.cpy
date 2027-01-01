*> Given the fixture model, configure the same flat model through settings.
configure-settings.
    PERFORM RM-SETTINGS-DEFAULT
    IF RM-S-CODE NOT = 0 STOP RUN RETURNING 1 END-IF
    MOVE Z"parameters.h0" TO RM-S-KEY
    MOVE RM-H0 TO RM-S-X
    PERFORM set-numeric
    MOVE Z"parameters.om0" TO RM-S-KEY
    MOVE RM-OM0 TO RM-S-X
    PERFORM set-numeric
    MOVE Z"parameters.t_cmb0" TO RM-S-KEY
    MOVE RM-T-CMB0 TO RM-S-X
    PERFORM set-numeric
    MOVE Z"parameters.n_eff" TO RM-S-KEY
    MOVE RM-N-EFF TO RM-S-X
    PERFORM set-numeric
    MOVE Z"w0" TO RM-S-KEY
    MOVE RM-W0 TO RM-S-X
    IF RM-DARK-ENERGY = 0 MOVE -1 TO RM-S-X END-IF
    PERFORM set-numeric
    MOVE Z"wa" TO RM-S-KEY
    MOVE RM-WA TO RM-S-X
    IF RM-DARK-ENERGY NOT = 2 MOVE 0 TO RM-S-X END-IF
    PERFORM set-numeric
    MOVE Z"include_radiation" TO RM-S-KEY
    MOVE 1 TO RM-S-X
    IF RM-T-CMB0 = 0 MOVE 0 TO RM-S-X END-IF
    PERFORM set-numeric.
set-numeric.
    PERFORM RM-SETTINGS-SET
    IF RM-S-CODE NOT = 0
        DISPLAY "FAIL settings fixture key " RM-S-KEY " code " RM-S-CODE
        STOP RUN RETURNING 1
    END-IF.
