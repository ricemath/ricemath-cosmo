      *> Replays the fixture results of the repository through CALL, f64 and f32,
      *> and checks rejected inputs and the decode functions.
IDENTIFICATION DIVISION.
PROGRAM-ID. replay.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT results ASSIGN TO DYNAMIC results-path
        ORGANIZATION LINE SEQUENTIAL FILE STATUS file-state.
DATA DIVISION.
FILE SECTION.
FD results.
01 results-line PIC X(600).
WORKING-STORAGE SECTION.
COPY "rmcosmo-const.cpy".
COPY "rmcosmo-types.cpy".
COPY "rmcosmo-settings.cpy".
01 settings-rows BINARY-LONG VALUE 0.
01 settings-scale COMP-2.
01 luminosity-result COMP-2.
01 luminosity-code BINARY-LONG SIGNED.
01 results-path PIC X(500).
01 file-state PIC XX.
01 tag PIC X(4).
01 prec PIC X(4).
01 fn-name PIC X(48).
01 fn-where PIC X(80).
01 args-hex PIC X(220).
01 want-status-text PIC X(4).
01 want-hex PIC X(160).
01 c-name PIC X(64).
01 arg-count PIC 99.
01 args-table.
   05 arg COMP-2 OCCURS 12 TIMES.
01 bits-like PIC X(8).
01 bits-like-value REDEFINES bits-like COMP-2.
01 single-like PIC X(4).
01 single-like-value REDEFINES single-like COMP-1.
01 hex-text PIC X(16).
01 bits-bytes.
   05 bits-byte PIC X OCCURS 8 TIMES.
01 bits-value REDEFINES bits-bytes COMP-2.
01 nibbles PIC X(16) VALUE "0123456789abcdef".
01 i PIC 99.
01 j PIC 99.
01 k PIC 99.
01 hi PIC 99.
01 lo PIC 99.
01 byte-value USAGE BINARY-CHAR UNSIGNED.
01 byte-char REDEFINES byte-value PIC X.
01 x1 COMP-2.
01 x2 COMP-2.
01 y COMP-2.
01 f1 COMP-1.
01 f2 COMP-1.
01 fy COMP-1.
01 code-value BINARY-LONG SIGNED.
01 status-value BINARY-LONG SIGNED.
01 want-status BINARY-LONG SIGNED.
01 want-count PIC 99.
01 out-size PIC 99.
01 rows-run PIC 9(8) VALUE 0.
01 rows-bad PIC 9(8) VALUE 0.
01 bad-checks PIC 9(4) VALUE 0.
01 text-ptr USAGE POINTER.
01 seen-table.
   05 seen OCCURS 200 TIMES PIC X(64).
01 seen-count PIC 999 VALUE 0.
01 s PIC 999.
LINKAGE SECTION.
01 c-text PIC X(64).
PROCEDURE DIVISION.
main.
    PERFORM RM-SETTINGS-ALLOCATE
    IF RM-S-CODE NOT = 0 STOP RUN RETURNING 1 END-IF
    ACCEPT results-path FROM ENVIRONMENT "RMC_RESULTS"
    OPEN INPUT results
    IF file-state NOT = "00"
        DISPLAY "FAIL cannot open results, state " file-state
        STOP RUN RETURNING 1
    END-IF
    PERFORM UNTIL file-state NOT = "00"
        READ results
            AT END CONTINUE
            NOT AT END
                IF results-line(1:1) = "R" PERFORM replay-row END-IF
        END-READ
    END-PERFORM
    CLOSE results
    PERFORM rejected-inputs
    PERFORM decode-functions
    DISPLAY "cobol replay: rows " rows-run " failed " rows-bad
        " functions " seen-count " failed checks " bad-checks
    *> 37 functions of the header take params, each in f64 and f32.
    IF rows-bad > 0 OR bad-checks > 0 OR seen-count NOT = 74 OR rows-run < 17000
        STOP RUN RETURNING 1
    END-IF
    DISPLAY "cobol settings numerical replay: " settings-rows " rows"
    IF settings-rows < 100 STOP RUN RETURNING 1 END-IF
    FREE RM-S-POINTER
    STOP RUN.

replay-row.
    MOVE SPACES TO args-hex want-hex
    UNSTRING results-line DELIMITED BY X"09"
        INTO tag prec fn-name fn-where args-hex want-status-text want-hex
    END-UNSTRING
    MOVE FUNCTION NUMVAL(want-status-text) TO want-status
    MOVE 0 TO arg-count
    PERFORM VARYING k FROM 0 BY 1 UNTIL k > 11 OR args-hex(k * 17 + 1:1) = SPACE
        MOVE args-hex(k * 17 + 1:16) TO hex-text
        PERFORM decode-hex
        ADD 1 TO arg-count
        MOVE bits-value TO arg(arg-count)
    END-PERFORM
    *> arg order: kind, dark energy, h0, om0, ode0, t_cmb0, n_eff, w0, wa, extras
    MOVE arg(1) TO RM-KIND RM-F32-KIND
    MOVE arg(2) TO RM-DARK-ENERGY RM-F32-DARK-ENERGY
    MOVE arg(3) TO RM-H0 RM-F32-H0
    MOVE arg(4) TO RM-OM0 RM-F32-OM0
    MOVE arg(5) TO RM-ODE0 RM-F32-ODE0
    MOVE arg(6) TO RM-T-CMB0 RM-F32-T-CMB0
    MOVE arg(7) TO RM-N-EFF RM-F32-N-EFF
    MOVE arg(8) TO RM-W0 RM-F32-W0
    MOVE arg(9) TO RM-WA RM-F32-WA
    MOVE SPACES TO c-name
    IF prec = "f32"
        STRING "rm_cosmo_" FUNCTION TRIM(fn-name) "_f32" INTO c-name
        MOVE arg(10) TO f1
        MOVE arg(11) TO f2
    ELSE
        STRING "rm_cosmo_" FUNCTION TRIM(fn-name) INTO c-name
        MOVE arg(10) TO x1
        MOVE arg(11) TO x2
    END-IF
    PERFORM note-seen
    COPY "calls.cpy".
    PERFORM settings-replay
    ADD 1 TO rows-run
    CALL "rm_cosmo_error_kind" USING BY VALUE code-value RETURNING status-value
    IF status-value NOT = want-status
        PERFORM report-row
    ELSE
        IF status-value = RM-COSMO-OK PERFORM compare-result END-IF
    END-IF.

compare-result.
    *> The results file holds f64 bit patterns; f32 results compare after widening.
    MOVE 1 TO want-count
    IF fn-name = "model" MOVE 8 TO want-count END-IF
    PERFORM VARYING j FROM 1 BY 1 UNTIL j > want-count
        MOVE want-hex((j - 1) * 17 + 1:16) TO hex-text
        PERFORM decode-hex
        EVALUATE TRUE
            WHEN fn-name NOT = "model" AND prec = "f64"
                MOVE y TO x2
            WHEN fn-name NOT = "model"
                MOVE fy TO x2
            WHEN j = 8 AND prec = "f64"
                MOVE RM-MV-FLAT TO x2
            WHEN j = 8
                MOVE RM-MVF-FLAT TO x2
            WHEN prec = "f64"
                MOVE RM-COSMO-MODEL-VALUES((j - 1) * 8 + 1:8) TO bits-like
                MOVE bits-like-value TO x2
            WHEN OTHER
                MOVE RM-COSMO-MODEL-VALUES-F32((j - 1) * 4 + 1:4) TO single-like
                MOVE single-like-value TO x2
        END-EVALUATE
        IF x2 NOT = bits-value PERFORM report-row END-IF
    END-PERFORM.

report-row.
    ADD 1 TO rows-bad
    IF rows-bad < 6
        DISPLAY "FAIL " FUNCTION TRIM(prec) " " FUNCTION TRIM(fn-name) " "
            FUNCTION TRIM(fn-where) " code " code-value
    END-IF.

decode-hex.
    PERFORM VARYING i FROM 1 BY 1 UNTIL i > 8
        MOVE 0 TO hi lo
        INSPECT nibbles TALLYING hi FOR CHARACTERS BEFORE INITIAL hex-text(i * 2 - 1:1)
        INSPECT nibbles TALLYING lo FOR CHARACTERS BEFORE INITIAL hex-text(i * 2:1)
        COMPUTE byte-value = hi * 16 + lo
        *> little-endian machine: the first text pair is the last byte
        MOVE byte-char TO bits-byte(9 - i)
    END-PERFORM.

note-seen.
    PERFORM VARYING s FROM 1 BY 1 UNTIL s > seen-count OR seen(s) = c-name
        CONTINUE
    END-PERFORM
    IF s > seen-count
        ADD 1 TO seen-count
        MOVE c-name TO seen(seen-count)
    END-IF.

rejected-inputs.
    INITIALIZE RM-COSMO-PARAMS
    MOVE 70 TO RM-H0
    MOVE 0.3 TO RM-OM0
    MOVE -2 TO x1
    MOVE 123 TO y
    CALL "rm_cosmo_age" USING RM-COSMO-PARAMS BY VALUE x1
        BY REFERENCE y RM-COSMO-ERROR-DETAIL RETURNING code-value
    CALL "rm_cosmo_error_kind" USING BY VALUE code-value RETURNING status-value
    IF status-value NOT = RM-COSMO-INVALID-INPUT OR y NOT = 123
        DISPLAY "FAIL negative redshift, code " code-value
        ADD 1 TO bad-checks
    END-IF
    MOVE -70 TO RM-H0
    CALL "rm_cosmo_hubble_time" USING RM-COSMO-PARAMS y RM-COSMO-ERROR-DETAIL
        RETURNING code-value
    CALL "rm_cosmo_error_kind" USING BY VALUE code-value RETURNING status-value
    IF status-value NOT = RM-COSMO-INVALID-INPUT
        DISPLAY "FAIL negative Hubble constant, code " code-value
        ADD 1 TO bad-checks
    END-IF
    CALL "rm_cosmo_hubble_time" USING OMITTED y RM-COSMO-ERROR-DETAIL
        RETURNING code-value
    CALL "rm_cosmo_error_kind" USING BY VALUE code-value RETURNING status-value
    IF status-value NOT = RM-COSMO-NULL-POINTER
        DISPLAY "FAIL null pointer, code " code-value
        ADD 1 TO bad-checks
    END-IF.

decode-functions.
    MOVE 1 TO code-value
    CALL "rm_cosmo_error_kind_name" USING BY VALUE code-value RETURNING text-ptr
    PERFORM check-text
    CALL "rm_cosmo_status_name" USING BY VALUE code-value RETURNING text-ptr
    PERFORM check-text
    CALL "rm_cosmo_version" RETURNING text-ptr
    PERFORM check-text.

check-text.
    IF text-ptr = NULL
        ADD 1 TO bad-checks
    ELSE
        SET ADDRESS OF c-text TO text-ptr
        IF c-text(1:1) = X"00" OR c-text(1:1) = SPACE ADD 1 TO bad-checks END-IF
    END-IF.

*> Given flat fixture models, when the settings form runs, then its result and
*> status equal the plain call whose bits are checked against the fixture.
settings-replay.
    IF prec NOT = "f64" OR RM-KIND NOT = 0
        OR RM-OM0 <= 0 OR RM-OM0 >= 1
        EXIT PARAGRAPH
    END-IF
    IF fn-name NOT = "comoving_distance" AND "luminosity_distance"
        AND "angular_diameter_distance" AND "distance_modulus"
        AND "lookback_time" AND "age" AND "proper_kpc_per_arcmin"
        EXIT PARAGRAPH
    END-IF
    PERFORM configure-settings
    MOVE x1 TO RM-S-X
    EVALUATE fn-name
        WHEN "comoving_distance" PERFORM RM-SETTINGS-COMOVING-DISTANCE
        WHEN "luminosity_distance" PERFORM RM-SETTINGS-LUMINOSITY-DISTANCE
        WHEN "angular_diameter_distance" PERFORM RM-SETTINGS-ANGULAR-DIAMETER-DISTANCE
        WHEN "distance_modulus" PERFORM RM-SETTINGS-DISTANCE-MODULUS
        WHEN "lookback_time" PERFORM RM-SETTINGS-LOOKBACK-TIME
        WHEN "age" PERFORM RM-SETTINGS-AGE
        WHEN "proper_kpc_per_arcmin" PERFORM RM-SETTINGS-PROPER-KPC-PER-ARCSEC
    END-EVALUATE
    ADD 1 TO settings-rows
    IF FUNCTION MOD(RM-S-CODE, 256) NOT = FUNCTION MOD(code-value, 256)
        PERFORM report-row
    ELSE
        IF code-value = 0
            IF fn-name = "proper_kpc_per_arcmin"
                COMPUTE settings-scale = y / 60
                IF FUNCTION ABS(RM-S-RESULT - settings-scale) >
                    32 * 2.220446049250313E-16 * FUNCTION ABS(settings-scale)
                    PERFORM report-row
                END-IF
            ELSE
                IF RM-S-RESULT NOT = y PERFORM report-row END-IF
            END-IF
        END-IF
    END-IF
    IF fn-name = "luminosity_distance"
        MOVE 1.0E-12 TO RM-S-Y
        CALL "rm_cosmo_luminosity_erg_s" USING RM-COSMO-PARAMS
            BY VALUE RM-S-X RM-S-Y BY REFERENCE luminosity-result
            RM-COSMO-ERROR-DETAIL RETURNING luminosity-code
        PERFORM RM-SETTINGS-LUMINOSITY-ERG-S
        IF RM-S-CODE NOT = luminosity-code
            PERFORM report-row
        ELSE
            IF RM-S-CODE = 0 AND RM-S-RESULT NOT = luminosity-result
                PERFORM report-row
            END-IF
        END-IF
    END-IF.
COPY "settings-config.cpy".
COPY "rmcosmo-settings-calls.cpy".
