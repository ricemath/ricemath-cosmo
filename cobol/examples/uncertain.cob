>>SOURCE FORMAT IS FREE
      *> Comoving distance at redshift 1 with an uncertainty, then a redshift close to a limit.
IDENTIFICATION DIVISION.
PROGRAM-ID. uncertain-example.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "rmcosmo-const.cpy".
COPY "rmcosmo-types.cpy".
COPY "rmcosmo-uncertain.cpy".
01 shown        PIC -(8)9.999999.
LINKAGE SECTION.
COPY "rmcosmo-uncertain-linkage.cpy".
PROCEDURE DIVISION.
main-start.
    INITIALIZE RM-COSMO-PARAMS
    MOVE 70 TO RM-H0
    MOVE 0.3 TO RM-OM0
    MOVE RM-COSMO-KIND-FLAT TO RM-KIND
    MOVE RM-COSMO-DE-LAMBDA TO RM-DARK-ENERGY
    PERFORM VARYING RM-U-I FROM 1 BY 1 UNTIL RM-U-I > 7
        MOVE 0 TO RM-U-MODEL-STD-DEV(RM-U-I)
    END-PERFORM

    MOVE 1 TO RM-U-IN-VALUE(1)
    MOVE 0.01 TO RM-U-IN-STD-DEV(1)
    PERFORM RM-COMOVING-DISTANCE-U
    IF RM-U-CODE = 0
        MOVE RM-U-OUT-VALUE TO shown
        DISPLAY "comoving distance (Mpc): " FUNCTION TRIM(shown)
        MOVE RM-U-OUT-STD-DEV TO shown
        DISPLAY "standard deviation (Mpc): " FUNCTION TRIM(shown)
        PERFORM RM-U-NOTE-TEXT
        IF RM-U-NOTE NOT = 0
            DISPLAY "note: " FUNCTION TRIM(RM-U-NOTE-TEXT-OUT)
        END-IF
    END-IF

    MOVE 0.01 TO RM-U-IN-VALUE(1)
    PERFORM RM-COMOVING-DISTANCE-U
    IF RM-U-CODE = 0
        MOVE RM-U-OUT-VALUE TO shown
        DISPLAY "comoving distance (Mpc): " FUNCTION TRIM(shown)
        PERFORM RM-U-NOTE-TEXT
        IF RM-U-NOTE-KIND = RM-U-NOTE-NEAR-LIMIT
            DISPLAY "note: " FUNCTION TRIM(RM-U-NOTE-TEXT-OUT)
        END-IF
    END-IF
    STOP RUN.

COPY "rmcosmo-uncertain-calls.cpy".
