>>SOURCE FORMAT IS FREE
*> Given allocated settings, when each public settings paragraph runs,
*> then values, metadata, serialization and failure recovery agree.
IDENTIFICATION DIVISION.
PROGRAM-ID. settingstest.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "rmcosmo-types.cpy".
COPY "rmcosmo-settings.cpy".
01 before-hash BINARY-DOUBLE UNSIGNED.
01 checks BINARY-LONG VALUE 0.
01 direct-result COMP-2.
01 direct-code BINARY-LONG SIGNED.
01 i USAGE BINARY-LONG.
PROCEDURE DIVISION.
main-start.
    PERFORM RM-SETTINGS-ALLOCATE
    PERFORM require-success
    PERFORM RM-SETTINGS-VALIDATE
    PERFORM require-success
    PERFORM RM-SETTINGS-FINGERPRINT
    PERFORM require-success
    MOVE RM-S-FINGERPRINT TO before-hash
    MOVE Z"parameters.h0" TO RM-S-KEY
    MOVE 68 TO RM-S-X
    MOVE 0.5 TO RM-S-SD
    PERFORM RM-SETTINGS-SET-WITH-SD
    PERFORM require-success
    PERFORM RM-SETTINGS-GET
    PERFORM require-success
    IF RM-S-RESULT NOT = RM-S-X DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1 END-IF
    MOVE Z"parameters.h0_sd" TO RM-S-KEY
    PERFORM RM-SETTINGS-GET
    PERFORM require-success
    IF RM-S-RESULT NOT = RM-S-SD DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1 END-IF
    MOVE Z"parameters.h0" TO RM-S-KEY
    MOVE -1 TO RM-S-X
    PERFORM RM-SETTINGS-SET
    PERFORM require-error
    PERFORM RM-SETTINGS-GET
    PERFORM require-success
    IF RM-S-RESULT NOT = 68 DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1 END-IF
    MOVE Z"parameters" TO RM-S-KEY
    MOVE Z"planck2018_ttteee_lowe_lensing_bao" TO RM-S-NAME
    PERFORM RM-SETTINGS-SET-NAMED
    PERFORM require-success
    MOVE FUNCTION CONCATENATE("cosmo:" X"0a" "  include_radiation: 0" X"00") TO RM-S-TEXT
    PERFORM RM-SETTINGS-APPLY-YAML
    PERFORM require-success
    IF RM-S-APPLIED NOT = 1 DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1 END-IF
    PERFORM RM-SETTINGS-YAML
    PERFORM require-success
    IF RM-S-NEEDED < 1 OR RM-S-NEEDED > RM-S-CAPACITY
        DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1
    END-IF
    PERFORM RM-SETTINGS-FINGERPRINT
    PERFORM require-success
    IF RM-S-FINGERPRINT = before-hash DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1 END-IF
    MOVE RM-S-FINGERPRINT TO before-hash
    MOVE RM-S-BUFFER TO RM-S-TEXT
    PERFORM RM-SETTINGS-DEFAULT
    PERFORM require-success
    PERFORM RM-SETTINGS-APPLY-YAML
    PERFORM require-success
    PERFORM RM-SETTINGS-FINGERPRINT
    PERFORM require-success
    IF RM-S-FINGERPRINT NOT = before-hash
        DISPLAY "FAIL YAML round trip" STOP RUN RETURNING 1
    END-IF
    MOVE FUNCTION CONCATENATE("cosmo:" X"0a" "  not_a_key: 1" X"00") TO RM-S-TEXT
    PERFORM RM-SETTINGS-APPLY-YAML
    PERFORM require-error
    PERFORM RM-SETTINGS-FINGERPRINT
    PERFORM require-success
    IF RM-S-FINGERPRINT NOT = before-hash DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1 END-IF
    PERFORM RM-SETTINGS-INFO-COUNT
    IF RM-S-COUNT < 1 DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1 END-IF
    PERFORM VARYING RM-S-INDEX FROM 0 BY 1 UNTIL RM-S-INDEX >= RM-S-COUNT
        PERFORM RM-SETTINGS-INFO
        PERFORM require-success
        IF RM-S-INFO-KEY(1:1) = LOW-VALUES DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1 END-IF
    END-PERFORM
    PERFORM RM-SETTINGS-INFO
    PERFORM require-error
    PERFORM RM-SETTINGS-COSMOLOGY
    PERFORM require-success
    MOVE 1 TO RM-S-X
    MOVE 1.0E-12 TO RM-S-Y
    PERFORM RM-SETTINGS-LUMINOSITY-ERG-S
    PERFORM require-success
    CALL "rm_cosmo_luminosity_erg_s" USING RM-COSMO-PARAMS
        BY VALUE RM-S-X RM-S-Y BY REFERENCE direct-result
        RM-COSMO-ERROR-DETAIL RETURNING direct-code
    IF direct-code NOT = 0 OR RM-S-RESULT NOT = direct-result
        DISPLAY "FAIL luminosity CALL arguments" STOP RUN RETURNING 1
    END-IF
    IF RM-S-RESULT <= 0 DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1 END-IF
    PERFORM VARYING i FROM 1 BY 1 UNTIL i > 7
        MOVE -1 TO RM-S-X
        EVALUATE i
            WHEN 1 PERFORM RM-SETTINGS-COMOVING-DISTANCE
            WHEN 2 PERFORM RM-SETTINGS-LUMINOSITY-DISTANCE
            WHEN 3 PERFORM RM-SETTINGS-ANGULAR-DIAMETER-DISTANCE
            WHEN 4 PERFORM RM-SETTINGS-DISTANCE-MODULUS
            WHEN 5 PERFORM RM-SETTINGS-LOOKBACK-TIME
            WHEN 6 PERFORM RM-SETTINGS-AGE
            WHEN 7 PERFORM RM-SETTINGS-PROPER-KPC-PER-ARCSEC
        END-EVALUATE
        PERFORM require-error
    END-PERFORM
    FREE RM-S-POINTER
    DISPLAY "cobol settings: " checks " checks passed"
    STOP RUN.
require-success.
    ADD 1 TO checks
    IF RM-S-CODE NOT = 0
        DISPLAY "FAIL settings check " checks " code " RM-S-CODE
        DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1
    END-IF.
require-error.
    ADD 1 TO checks
    IF RM-S-CODE = 0
        DISPLAY "FAIL settings expected error at " checks
        DISPLAY "FAIL settings assertion after check " checks
        STOP RUN RETURNING 1
    END-IF.
COPY "rmcosmo-settings-calls.cpy".
