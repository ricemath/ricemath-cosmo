       >>SOURCE FORMAT IS FREE
      *> Distance and age at redshift 1 in a flat model, and one error.
IDENTIFICATION DIVISION.
PROGRAM-ID. example.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "rmcosmo-const.cpy".
COPY "rmcosmo-types.cpy".
01 z            COMP-2.
01 answer       COMP-2.
01 code-value   BINARY-LONG SIGNED.
01 status-value BINARY-LONG SIGNED.
01 shown        PIC -(8)9.999999.
01 name-ptr     USAGE POINTER.
01 status-name  PIC X(32).
LINKAGE SECTION.
01 c-text       PIC X(64).
PROCEDURE DIVISION.
    INITIALIZE RM-COSMO-PARAMS
    MOVE 70 TO RM-H0
    MOVE 0.3 TO RM-OM0
    MOVE RM-COSMO-KIND-FLAT TO RM-KIND
    MOVE RM-COSMO-DE-LAMBDA TO RM-DARK-ENERGY
    MOVE 1 TO z

    CALL "rm_cosmo_luminosity_distance" USING RM-COSMO-PARAMS BY VALUE z
        BY REFERENCE answer RM-COSMO-ERROR-DETAIL RETURNING code-value
    IF code-value = RM-COSMO-OK
        MOVE answer TO shown
        DISPLAY "luminosity distance (Mpc): " FUNCTION TRIM(shown)
    END-IF

    CALL "rm_cosmo_age" USING RM-COSMO-PARAMS BY VALUE z
        BY REFERENCE answer RM-COSMO-ERROR-DETAIL RETURNING code-value
    IF code-value = RM-COSMO-OK
        MOVE answer TO shown
        DISPLAY "age (Gyr): " FUNCTION TRIM(shown)
    END-IF

    MOVE -2 TO z
    CALL "rm_cosmo_age" USING RM-COSMO-PARAMS BY VALUE z
        BY REFERENCE answer RM-COSMO-ERROR-DETAIL RETURNING code-value
    CALL "rm_cosmo_error_kind" USING BY VALUE code-value RETURNING status-value
    CALL "rm_cosmo_status_name" USING BY VALUE status-value RETURNING name-ptr
    SET ADDRESS OF c-text TO name-ptr
    MOVE SPACES TO status-name
    UNSTRING c-text DELIMITED BY X"00" INTO status-name
    DISPLAY "error: " FUNCTION TRIM(status-name)
    STOP RUN.
