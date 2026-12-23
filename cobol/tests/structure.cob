>>SOURCE FORMAT IS FREE
*> Compares the transfer, power spectrum, sigma8 and redshift functions with the reference
*> files of tests/data/ (read in place) at the bound of the Rust tests, checks the f32 entry
*> points and rejected input. RMC_DATA names the folder tests/data.
IDENTIFICATION DIVISION.
PROGRAM-ID. structure.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT ref-file ASSIGN TO DYNAMIC ref-path
        ORGANIZATION LINE SEQUENTIAL FILE STATUS file-state.
DATA DIVISION.
FILE SECTION.
FD ref-file.
01 ref-line PIC X(400).
WORKING-STORAGE SECTION.
COPY "rmcosmo-const.cpy".
COPY "rmcosmo-types.cpy".
01 data-dir PIC X(400).
01 ref-path PIC X(450).
01 file-state PIC XX.
01 fld OCCURS 10 TIMES PIC X(48).
01 j BINARY-LONG.
01 num-text PIC X(48).
01 code-value BINARY-LONG SIGNED.
01 status-value BINARY-LONG SIGNED.
01 rows-run BINARY-LONG VALUE 0.
01 rows-bad BINARY-LONG VALUE 0.
01 which PIC 9.
01 v COMP-2 OCCURS 8 TIMES.
01 want COMP-2.
01 rel COMP-2.
01 extra COMP-2.
01 got COMP-2.
01 diff COMP-2.
01 bound COMP-2.
01 gotf COMP-1.
01 f1 COMP-1.
01 f2 COMP-1.
01 f3 COMP-1.
01 f4 COMP-1.
01 f5 COMP-1.
01 f6 COMP-1.
01 amplitude COMP-2 VALUE 25000.
01 amplitude-f COMP-1 VALUE 25000.
01 half-pct COMP-2 VALUE 0.
PROCEDURE DIVISION.
main-start.
    ACCEPT data-dir FROM ENVIRONMENT "RMC_DATA"
    INITIALIZE RM-COSMO-PARAMS RM-COSMO-PARAMS-F32
    MOVE RM-COSMO-KIND-FLAT TO RM-KIND RM-F32-KIND
    MOVE RM-COSMO-DE-LAMBDA TO RM-DARK-ENERGY RM-F32-DARK-ENERGY
    MOVE 2.725 TO RM-T-CMB0
    MOVE 2.725 TO RM-F32-T-CMB0
    MOVE 1 TO which
    PERFORM replay-file
    MOVE 2 TO which
    PERFORM replay-file
    MOVE 3 TO which
    PERFORM replay-file
    PERFORM rejects
    DISPLAY "cobol structure: rows " rows-run " failed " rows-bad
    IF rows-bad > 0 OR rows-run < 160
        STOP RUN RETURNING 1
    END-IF
    STOP RUN.

replay-file.
    MOVE SPACES TO ref-path
    EVALUATE which
        WHEN 1 STRING FUNCTION TRIM(data-dir) "/transfer_eh98.tsv" INTO ref-path
        WHEN 2 STRING FUNCTION TRIM(data-dir) "/power_spectrum.tsv" INTO ref-path
        WHEN 3 STRING FUNCTION TRIM(data-dir) "/recombination.tsv" INTO ref-path
    END-EVALUATE
    OPEN INPUT ref-file
    IF file-state NOT = "00"
        DISPLAY "cannot open " FUNCTION TRIM(ref-path)
        STOP RUN RETURNING 1
    END-IF
    PERFORM UNTIL 1 = 2
        READ ref-file AT END EXIT PERFORM END-READ
        IF ref-line(1:1) NOT = "#" AND ref-line(1:8) NOT = "function"
            PERFORM VARYING j FROM 1 BY 1 UNTIL j > 10
                MOVE SPACES TO fld(j)
            END-PERFORM
            UNSTRING ref-line DELIMITED BY X"09" INTO fld(1) fld(2) fld(3) fld(4) fld(5)
                fld(6) fld(7) fld(8) fld(9) fld(10)
            END-UNSTRING
            EVALUATE which
                WHEN 1 PERFORM row-transfer
                WHEN 2 PERFORM row-power
                WHEN 3 PERFORM row-redshift
            END-EVALUATE
        END-IF
    END-PERFORM
    CLOSE ref-file.

to-number.
    COMPUTE got = FUNCTION NUMVAL-F(FUNCTION TRIM(num-text)).

check-f64.
    ADD 1 TO rows-run
    COMPUTE diff = FUNCTION ABS(got - want)
    COMPUTE bound = rel * (FUNCTION ABS(want) + extra)
    IF code-value NOT = 0 OR NOT (diff <= bound)
        ADD 1 TO rows-bad
        DISPLAY "FAIL f64 " FUNCTION TRIM(fld(1)) " " FUNCTION TRIM(ref-line(1:80))
    END-IF.

check-f32.
    ADD 1 TO rows-run
    MOVE gotf TO got
    COMPUTE diff = FUNCTION ABS(got - want)
    COMPUTE bound = rel * (FUNCTION ABS(want) + extra)
    IF code-value NOT = 0 OR NOT (diff <= bound)
        ADD 1 TO rows-bad
        DISPLAY "FAIL f32 " FUNCTION TRIM(fld(1)) " " FUNCTION TRIM(ref-line(1:80))
    END-IF.

load-numbers.
    PERFORM VARYING j FROM 2 BY 1 UNTIL j > 9
        MOVE fld(j) TO num-text
        PERFORM to-number
        MOVE got TO v(j - 1)
    END-PERFORM.

row-transfer.
    *> function omega_m omega_b h t_cmb k o rel
    PERFORM load-numbers
    MOVE v(6) TO want
    MOVE v(7) TO rel
    MOVE 0.001 TO extra
    MOVE v(1) TO f1
    MOVE v(2) TO f2
    MOVE v(3) TO f3
    MOVE v(4) TO f4
    MOVE v(5) TO f5
    IF FUNCTION TRIM(fld(1)) = "transfer_eh98"
        CALL "rm_cosmo_transfer_eh98" USING BY VALUE v(5) v(1) v(2) v(3) v(4)
            BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    ELSE
        CALL "rm_cosmo_transfer_eh98_nowiggle" USING BY VALUE v(5) v(1) v(2) v(3) v(4)
            BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    END-IF
    PERFORM check-f64
    MOVE v(7) TO rel
    COMPUTE rel = rel * 1000000000
    IF FUNCTION TRIM(fld(1)) = "transfer_eh98"
        CALL "rm_cosmo_transfer_eh98_f32_ref" USING f5 f1 f2 f3 f4
            gotf RM-COSMO-ERROR-DETAIL RETURNING code-value
    ELSE
        CALL "rm_cosmo_transfer_eh98_nowiggle_f32_ref" USING f5 f1 f2 f3 f4
            gotf RM-COSMO-ERROR-DETAIL RETURNING code-value
    END-IF
    PERFORM check-f32.

row-power.
    *> function omega_m omega_b h t_cmb ns arg1 arg2 o rel
    PERFORM load-numbers
    MOVE v(8) TO rel
    MOVE v(7) TO want
    MOVE 0 TO extra
    COMPUTE RM-H0 = v(3) * 100
    MOVE v(1) TO RM-OM0
    MOVE v(4) TO RM-T-CMB0
    MOVE RM-H0 TO RM-F32-H0
    MOVE v(1) TO RM-F32-OM0
    MOVE v(4) TO RM-F32-T-CMB0
    MOVE v(5) TO f1
    MOVE v(6) TO f2
    MOVE v(2) TO f3
    MOVE v(4) TO f4
    MOVE v(3) TO f5
    EVALUATE FUNCTION TRIM(fld(1))
        WHEN "power"
            CALL "rm_cosmo_power_spectrum_eh98" USING RM-COSMO-PARAMS BY VALUE
                v(5) v(6) v(4) amplitude v(2) v(4) BY REFERENCE got RM-COSMO-ERROR-DETAIL
                RETURNING code-value
        WHEN "sigma8"
            CALL "rm_cosmo_sigma8_from_amplitude" USING RM-COSMO-PARAMS BY VALUE
                v(4) v(5) v(2) v(4) BY REFERENCE got RM-COSMO-ERROR-DETAIL
                RETURNING code-value
        WHEN OTHER
            CALL "rm_cosmo_amplitude_from_sigma8" USING RM-COSMO-PARAMS BY VALUE
                v(4) v(5) v(2) v(4) BY REFERENCE got RM-COSMO-ERROR-DETAIL
                RETURNING code-value
    END-EVALUATE
    PERFORM check-f64
    COMPUTE rel = rel * 100000
    MOVE v(4) TO f1
    MOVE v(5) TO f2
    MOVE v(6) TO f3
    MOVE v(2) TO f4
    MOVE v(4) TO f5
    EVALUATE FUNCTION TRIM(fld(1))
        WHEN "power"
            CALL "rm_cosmo_power_spectrum_eh98_f32_ref" USING RM-COSMO-PARAMS-F32
                f2 f3 f1 amplitude-f f4 f5 gotf RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "sigma8"
            CALL "rm_cosmo_sigma8_from_amplitude_f32_ref" USING RM-COSMO-PARAMS-F32
                f1 f2 f4 f5 gotf RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN OTHER
            CALL "rm_cosmo_amplitude_from_sigma8_f32_ref" USING RM-COSMO-PARAMS-F32
                f1 f2 f4 f5 gotf RM-COSMO-ERROR-DETAIL RETURNING code-value
    END-EVALUATE
    PERFORM check-f32.

row-redshift.
    *> function type baryon_h2 matter_h2 o x k
    IF FUNCTION TRIM(fld(2)) = "f64"
        MOVE fld(3) TO num-text
        PERFORM to-number
        MOVE got TO v(1)
        MOVE fld(4) TO num-text
        PERFORM to-number
        MOVE got TO v(2)
        MOVE fld(5) TO num-text
        PERFORM to-number
        MOVE got TO want
        MOVE fld(7) TO num-text
        PERFORM to-number
        COMPUTE rel = got * 2.220446049250313E-16
        MOVE 0 TO extra
        MOVE v(1) TO f1
        MOVE v(2) TO f2
        IF FUNCTION TRIM(fld(1)) = "recombination_redshift_hs96"
            CALL "rm_cosmo_recombination_redshift_hs96" USING BY VALUE v(1) v(2)
                BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
        ELSE
            CALL "rm_cosmo_drag_redshift_eh98" USING BY VALUE v(1) v(2)
                BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
        END-IF
        PERFORM check-f64
        MOVE 0.001 TO rel
        IF FUNCTION TRIM(fld(1)) = "recombination_redshift_hs96"
            CALL "rm_cosmo_recombination_redshift_hs96_f32_ref" USING f1 f2
                gotf RM-COSMO-ERROR-DETAIL RETURNING code-value
        ELSE
            CALL "rm_cosmo_drag_redshift_eh98_f32_ref" USING f1 f2
                gotf RM-COSMO-ERROR-DETAIL RETURNING code-value
        END-IF
        PERFORM check-f32
    END-IF.

expect-invalid.
    ADD 1 TO rows-run
    CALL "rm_cosmo_error_kind" USING BY VALUE code-value RETURNING status-value
    IF status-value NOT = RM-COSMO-INVALID-INPUT
        ADD 1 TO rows-bad
        DISPLAY "FAIL reject: " FUNCTION TRIM(fld(1)) " code " code-value
    END-IF.

rejects.
    MOVE "transfer_eh98 omega_b 0" TO fld(1)
    MOVE 0.1 TO v(1)
    MOVE 0.3 TO v(2)
    MOVE 0 TO v(3)
    MOVE 0.7 TO v(4)
    MOVE 2.725 TO v(5)
    CALL "rm_cosmo_transfer_eh98" USING BY VALUE v(1) v(2) v(3) v(4) v(5)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "sigma8 amplitude < 0" TO fld(1)
    MOVE 0.96 TO v(1)
    MOVE -1 TO v(2)
    MOVE 70 TO RM-H0
    MOVE 0.3 TO RM-OM0
    MOVE 0.05 TO v(3)
    CALL "rm_cosmo_sigma8_from_amplitude" USING RM-COSMO-PARAMS BY VALUE
        v(1) v(2) v(3) v(5) BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "drag matter 0" TO fld(1)
    MOVE 0.02 TO v(1)
    MOVE 0 TO v(2)
    CALL "rm_cosmo_drag_redshift_eh98" USING BY VALUE v(1) v(2)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "hs96 baryon < 0 f32" TO fld(1)
    MOVE -0.02 TO f1
    MOVE 0.14 TO f2
    CALL "rm_cosmo_recombination_redshift_hs96_f32_ref" USING f1 f2
        gotf RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid.
