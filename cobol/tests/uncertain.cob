>>SOURCE FORMAT IS FREE
*> Replays tests/data/uncertain_reference.tsv (read in place) through the -U entries with the
*> default and a supplied identity correlation, and checks nominal bits, errors and notes.
*> RMC_DATA names the folder tests/data.
IDENTIFICATION DIVISION.
PROGRAM-ID. uncertain.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT ref-file ASSIGN TO DYNAMIC ref-path
        ORGANIZATION LINE SEQUENTIAL FILE STATUS file-state.
DATA DIVISION.
FILE SECTION.
FD ref-file.
01 ref-line PIC X(3000).
WORKING-STORAGE SECTION.
COPY "rmcosmo-const.cpy".
COPY "rmcosmo-types.cpy".
COPY "rmcosmo-uncertain.cpy".
01 data-dir PIC X(400).
01 ref-path PIC X(450).
01 file-state PIC XX.
01 fld PIC X(96) OCCURS 28 TIMES.
01 num-text PIC X(96).
01 ptr BINARY-LONG.
01 j BINARY-LONG.
01 nums COMP-2 OCCURS 25 TIMES.
01 got COMP-2.
01 want COMP-2.
01 diff COMP-2.
01 bound COMP-2.
01 plain COMP-2.
01 floor-abs COMP-2 VALUE 1.0E-25.
01 z COMP-2.
01 rows-run BINARY-LONG VALUE 0.
01 rows-bad BINARY-LONG VALUE 0.
01 checks BINARY-LONG VALUE 0.
01 fails BINARY-LONG VALUE 0.
01 pass BINARY-LONG.
01 is-pair BINARY-LONG.
01 n-args BINARY-LONG.
01 hits BINARY-LONG.
01 bad-bits BINARY-DOUBLE UNSIGNED.
01 bad-value REDEFINES bad-bits COMP-2.
01 nan-bits BINARY-DOUBLE UNSIGNED VALUE 9221120237041090560.
01 nan-value REDEFINES nan-bits COMP-2.
01 inf-bits BINARY-DOUBLE UNSIGNED VALUE 9218868437227405312.
01 inf-value REDEFINES inf-bits COMP-2.
01 plain-code BINARY-LONG SIGNED.
LINKAGE SECTION.
COPY "rmcosmo-uncertain-linkage.cpy".
PROCEDURE DIVISION.
main-start.
    ACCEPT data-dir FROM ENVIRONMENT "RMC_DATA"
    PERFORM replay-file
    PERFORM errors-and-notes
    DISPLAY "cobol uncertain: rows " rows-run " failed " rows-bad " checks " checks " failed " fails
    IF rows-bad > 0 OR fails > 0 OR rows-run < 70
        STOP RUN RETURNING 1
    END-IF
    DISPLAY "cobol uncertain: all checks passed"
    STOP RUN.

replay-file.
    MOVE SPACES TO ref-path
    STRING FUNCTION TRIM(data-dir) "/uncertain_reference.tsv" INTO ref-path
    OPEN INPUT ref-file
    IF file-state NOT = "00"
        DISPLAY "cannot open " FUNCTION TRIM(ref-path)
        STOP RUN RETURNING 1
    END-IF
    PERFORM UNTIL 1 = 2
        READ ref-file AT END EXIT PERFORM END-READ
        IF ref-line(1:1) NOT = "#"
            PERFORM one-row
        END-IF
    END-PERFORM
    CLOSE ref-file.

to-number.
    CALL "rmc_strtod" USING num-text BY REFERENCE got.

one-row.
    MOVE 1 TO ptr
    PERFORM VARYING j FROM 1 BY 1 UNTIL j > 28
        MOVE SPACES TO fld(j)
        UNSTRING ref-line DELIMITED BY X"09" INTO fld(j) WITH POINTER ptr
    END-PERFORM
    PERFORM VARYING j FROM 4 BY 1 UNTIL j > 28
        MOVE fld(j) TO num-text
        PERFORM to-number
        MOVE got TO nums(j - 3)
    END-PERFORM
    MOVE FUNCTION TRIM(fld(3)) TO RM-U-NAME
    MOVE 0 TO is-pair
    IF RM-U-NAME(1:20) = "recombination_redshi" OR RM-U-NAME(1:17) = "drag_redshift_eh9"
        MOVE 1 TO is-pair
    END-IF
    INITIALIZE RM-COSMO-PARAMS
    MOVE nums(1) TO RM-H0
    MOVE nums(2) TO RM-OM0
    MOVE nums(3) TO RM-ODE0
    MOVE nums(4) TO RM-T-CMB0
    MOVE nums(5) TO RM-N-EFF
    MOVE nums(6) TO RM-W0
    MOVE nums(7) TO RM-WA
    IF FUNCTION TRIM(fld(1)) = "1"
        MOVE RM-COSMO-KIND-FLAT TO RM-KIND
    ELSE
        MOVE RM-COSMO-KIND-CURVED TO RM-KIND
    END-IF
    EVALUATE FUNCTION TRIM(fld(2))
        WHEN "lambda" MOVE RM-COSMO-DE-LAMBDA TO RM-DARK-ENERGY
        WHEN "constant" MOVE RM-COSMO-DE-CONSTANT-W TO RM-DARK-ENERGY
        WHEN OTHER MOVE RM-COSMO-DE-W0WA TO RM-DARK-ENERGY
    END-EVALUATE
    PERFORM VARYING j FROM 1 BY 1 UNTIL j > 7
        MOVE 0 TO RM-U-MODEL-STD-DEV(j)
    END-PERFORM
    MOVE 0 TO RM-U-USE-CORR
    MOVE 1 TO n-args
    IF is-pair = 1
        MOVE 2 TO n-args
        MOVE nums(1) TO RM-U-IN-VALUE(1)
        MOVE nums(2) TO RM-U-IN-VALUE(2)
        MOVE nums(9) TO RM-U-IN-STD-DEV(1)
        MOVE nums(10) TO RM-U-IN-STD-DEV(2)
    ELSE
        PERFORM VARYING j FROM 1 BY 1 UNTIL j > 7
            MOVE nums(8 + j) TO RM-U-MODEL-STD-DEV(j)
        END-PERFORM
        MOVE nums(8) TO RM-U-IN-VALUE(1)
        MOVE nums(16) TO RM-U-IN-STD-DEV(1)
    END-IF
    MOVE 1 TO pass
    PERFORM run-and-compare
    *> A supplied identity correlation gives the same result as the default.
    MOVE 1 TO RM-U-USE-CORR
    PERFORM VARYING j FROM 1 BY 1 UNTIL j > 6
        MOVE 0 TO RM-U-IN-CORR(1 j) RM-U-IN-CORR(2 j)
    END-PERFORM
    MOVE 1 TO RM-U-IN-CORR(1 1)
    IF is-pair = 1
        MOVE 1 TO RM-U-IN-CORR(2 2)
    END-IF
    MOVE 2 TO pass
    PERFORM run-and-compare
    ADD 1 TO rows-run.

run-and-compare.
    PERFORM RM-RUN-DISPATCH
    IF RM-U-CODE NOT = 0
        ADD 1 TO rows-bad
        DISPLAY "FAIL status " RM-U-CODE " " FUNCTION TRIM(RM-U-NAME)
        EXIT PARAGRAPH
    END-IF
    IF is-pair = 1
        PERFORM VARYING j FROM 1 BY 1 UNTIL j > 2
            MOVE nums(16 + j) TO want
            MOVE RM-U-GRAD(j) TO got
            MOVE 1.0E-15 TO floor-abs
            PERFORM close-enough
        END-PERFORM
        MOVE nums(25) TO want
    ELSE
        PERFORM VARYING j FROM 1 BY 1 UNTIL j > 8
            MOVE nums(16 + j) TO want
            MOVE RM-U-GRAD(j) TO got
            MOVE 1.0E-15 TO floor-abs
            PERFORM close-enough
        END-PERFORM
        MOVE nums(25) TO want
    END-IF
    MOVE RM-U-OUT-STD-DEV TO got
    MOVE 1.0E-25 TO floor-abs
    PERFORM close-enough.

RM-RUN-DISPATCH.
    COPY "uncertain-dispatch.cpy".

close-enough.
    *> A computed zero can be -0, and decimal arithmetic of GnuCOBOL does not take -0: compare first.
    IF got = want
        EXIT PARAGRAPH
    END-IF
    COMPUTE diff = FUNCTION ABS(got - want)
    COMPUTE bound = 1.0E-9 * FUNCTION ABS(want) + floor-abs
    IF NOT (diff <= bound)
        ADD 1 TO rows-bad
        DISPLAY "FAIL " FUNCTION TRIM(RM-U-NAME) " pass " pass " j " j " got " got " want " want
    END-IF.

check.
    ADD 1 TO checks.

errors-and-notes.
    INITIALIZE RM-COSMO-PARAMS
    MOVE 70 TO RM-H0
    MOVE 0.3 TO RM-OM0
    MOVE RM-COSMO-KIND-FLAT TO RM-KIND
    MOVE RM-COSMO-DE-LAMBDA TO RM-DARK-ENERGY
    MOVE 0 TO RM-U-USE-CORR
    PERFORM VARYING j FROM 1 BY 1 UNTIL j > 7
        MOVE 0 TO RM-U-MODEL-STD-DEV(j)
    END-PERFORM

    *> Nominal bits equal the plain call; the plain call is unchanged.
    MOVE 1 TO z
    CALL "rm_cosmo_comoving_distance" USING RM-COSMO-PARAMS BY VALUE z
        BY REFERENCE plain RM-COSMO-ERROR-DETAIL RETURNING plain-code
    MOVE 1 TO RM-U-IN-VALUE(1)
    MOVE 0.01 TO RM-U-IN-STD-DEV(1)
    PERFORM RM-COMOVING-DISTANCE-U
    PERFORM check
    IF RM-U-CODE NOT = 0 OR plain-code NOT = 0 OR RM-U-OUT-VALUE NOT = plain
        ADD 1 TO fails
        DISPLAY "FAIL nominal bits"
    END-IF
    PERFORM check
    IF NOT (RM-U-OUT-STD-DEV > 0) OR RM-U-NOTE NOT = 0
        ADD 1 TO fails
        DISPLAY "FAIL std_dev or note at z = 1"
    END-IF

    *> Exact input: zero deviation.
    MOVE 0 TO RM-U-IN-STD-DEV(1)
    PERFORM RM-COMOVING-DISTANCE-U
    PERFORM check
    IF RM-U-CODE NOT = 0 OR RM-U-OUT-STD-DEV NOT = 0
        ADD 1 TO fails
        DISPLAY "FAIL exact input"
    END-IF

    *> Negative, infinite and NaN deviations name std_dev.
    PERFORM VARYING j FROM 1 BY 1 UNTIL j > 3
        EVALUATE j
            WHEN 1 MOVE -0.01 TO RM-U-IN-STD-DEV(1)
            WHEN 2 MOVE inf-value TO RM-U-IN-STD-DEV(1)
            WHEN 3 MOVE nan-value TO RM-U-IN-STD-DEV(1)
        END-EVALUATE
        PERFORM RM-COMOVING-DISTANCE-U
        PERFORM check
        IF FUNCTION MOD(RM-U-CODE, 256) NOT = RM-U-BAD-STD-DEV
            ADD 1 TO fails
            DISPLAY "FAIL bad std_dev status " RM-U-CODE
        END-IF
        PERFORM check
        IF RM-ERR-FIELD(1:7) NOT = "std_dev"
            ADD 1 TO fails
            DISPLAY "FAIL field " RM-ERR-FIELD(1:16)
        END-IF
    END-PERFORM

    *> An invalid nominal value keeps the plain reason (invalid_input).
    MOVE -1 TO RM-U-IN-VALUE(1)
    MOVE 0.01 TO RM-U-IN-STD-DEV(1)
    PERFORM RM-COMOVING-DISTANCE-U
    PERFORM check
    IF FUNCTION MOD(RM-U-CODE, 256) NOT = RM-COSMO-INVALID-INPUT
        ADD 1 TO fails
        DISPLAY "FAIL invalid nominal status " RM-U-CODE
    END-IF

    *> In range, but two deviations leave the range: near_limit, full result, note text.
    MOVE 0.01 TO RM-U-IN-VALUE(1)
    MOVE 0.01 TO RM-U-IN-STD-DEV(1)
    PERFORM RM-COMOVING-DISTANCE-U
    PERFORM RM-U-NOTE-TEXT
    PERFORM check
    IF RM-U-CODE NOT = 0 OR RM-U-NOTE-KIND NOT = RM-U-NOTE-NEAR-LIMIT OR RM-U-NOTE-INPUT < 0
        ADD 1 TO fails
        DISPLAY "FAIL near_limit " RM-U-CODE " " RM-U-NOTE-KIND
    END-IF
    MOVE 0 TO hits
    INSPECT RM-U-NOTE-TEXT-OUT TALLYING hits FOR ALL "near_limit"
    PERFORM check
    IF hits = 0
        ADD 1 TO fails
        DISPLAY "FAIL note text " FUNCTION TRIM(RM-U-NOTE-TEXT-OUT)
    END-IF
    DISPLAY "note: " FUNCTION TRIM(RM-U-NOTE-TEXT-OUT).

COPY "rmcosmo-uncertain-calls.cpy".
