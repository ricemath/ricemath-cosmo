>>SOURCE FORMAT IS FREE
*> Compares the halo functions with tests/data/halo.tsv (read in place; RMC_DATA names the folder)
*> at the bound of tests/halo.rs, checks the observer functions and the named parameter sets,
*> and gives each function one invalid input. The f64 rows are replayed; the f32 rows are not.
IDENTIFICATION DIVISION.
PROGRAM-ID. halotest.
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
COPY "rmcosmo-settings.cpy".
01 settings-rows BINARY-LONG VALUE 0.
01 data-dir PIC X(400).
01 ref-path PIC X(450).
01 file-state PIC XX.
01 fld OCCURS 10 TIMES PIC X(48).
01 j BINARY-LONG.
01 num-text PIC X(48).
01 key-text PIC X(64).
01 code-value BINARY-LONG SIGNED.
01 status-value BINARY-LONG SIGNED.
01 rows-run BINARY-LONG VALUE 0.
01 rows-bad BINARY-LONG VALUE 0.
01 replayed BINARY-LONG VALUE 0.
01 v COMP-2 OCCURS 5 TIMES.
01 want COMP-2.
01 rel COMP-2.
01 got COMP-2.
01 second COMP-2.
01 diff COMP-2.
01 bound COMP-2.
01 z-a COMP-2.
01 z-b COMP-2.
01 set-count BINARY-DOUBLE UNSIGNED.
01 set-index BINARY-DOUBLE UNSIGNED.
01 set-capacity BINARY-DOUBLE UNSIGNED VALUE 128.
01 set-number BINARY-LONG.
01 use-radiation BINARY-LONG SIGNED.
01 name-text PIC X(48).
PROCEDURE DIVISION.
main-start.
    PERFORM RM-SETTINGS-ALLOCATE
    IF RM-S-CODE NOT = 0 STOP RUN RETURNING 1 END-IF
    ACCEPT data-dir FROM ENVIRONMENT "RMC_DATA"
    INITIALIZE RM-COSMO-PARAMS
    MOVE RM-COSMO-KIND-FLAT TO RM-KIND
    MOVE RM-COSMO-DE-LAMBDA TO RM-DARK-ENERGY
    PERFORM replay-file
    PERFORM identities
    PERFORM sets
    PERFORM rejects
    DISPLAY "cobol halo: rows " rows-run " failed " rows-bad " replayed " replayed
    IF rows-bad > 0 OR replayed < 65
        STOP RUN RETURNING 1
    END-IF
    DISPLAY "cobol settings halo replay: " settings-rows " rows"
    IF settings-rows < 20 STOP RUN RETURNING 1 END-IF
    FREE RM-S-POINTER
    STOP RUN.

replay-file.
    MOVE SPACES TO ref-path
    STRING FUNCTION TRIM(data-dir) "/halo.tsv" INTO ref-path
    OPEN INPUT ref-file
    IF file-state NOT = "00"
        DISPLAY "cannot open " FUNCTION TRIM(ref-path)
        STOP RUN RETURNING 1
    END-IF
    PERFORM FOREVER
        READ ref-file AT END EXIT PERFORM END-READ
        IF ref-line(1:1) NOT = "#" AND ref-line(1:8) NOT = "function"
            PERFORM VARYING j FROM 1 BY 1 UNTIL j > 10
                MOVE SPACES TO fld(j)
            END-PERFORM
            UNSTRING ref-line DELIMITED BY X"09" INTO fld(1) fld(2) fld(3) fld(4) fld(5)
                fld(6) fld(7) fld(8) fld(9) fld(10)
            END-UNSTRING
            IF FUNCTION TRIM(fld(2)) = "f64" AND FUNCTION TRIM(fld(1)) NOT = "tinker_alpha"
                PERFORM row-halo
            END-IF
        END-IF
    END-PERFORM
    CLOSE ref-file.

to-number.
    CALL "rmc_strtod" USING num-text BY REFERENCE got.

make-key.
    MOVE SPACES TO key-text
    STRING FUNCTION TRIM(name-text) X"00" INTO key-text.

check-f64.
    ADD 1 TO rows-run
    COMPUTE diff = FUNCTION ABS(got - want)
    COMPUTE bound = rel * FUNCTION ABS(want)
    IF code-value NOT = 0 OR NOT (diff <= bound)
        ADD 1 TO rows-bad
        DISPLAY "FAIL f64 " FUNCTION TRIM(ref-line(1:100))
    END-IF.

expect-invalid.
    ADD 1 TO rows-run
    CALL "rm_cosmo_error_kind" USING BY VALUE code-value RETURNING status-value
    IF status-value NOT = RM-COSMO-INVALID-INPUT
        ADD 1 TO rows-bad
        DISPLAY "FAIL reject: " FUNCTION TRIM(name-text) " code " code-value
    END-IF.

expect-error.
    ADD 1 TO rows-run
    IF code-value = 0
        ADD 1 TO rows-bad
        DISPLAY "FAIL no error: " FUNCTION TRIM(name-text)
    END-IF.

expect-near.
    ADD 1 TO rows-run
    COMPUTE diff = FUNCTION ABS(got - want)
    COMPUTE bound = rel * FUNCTION ABS(want)
    IF code-value NOT = 0 OR NOT (diff <= bound)
        ADD 1 TO rows-bad
        DISPLAY "FAIL identity: " FUNCTION TRIM(name-text)
    END-IF.

row-halo.
    *> function type key a1 a2 a3 a4 a5 value k
    PERFORM VARYING j FROM 1 BY 1 UNTIL j > 5
        MOVE 0 TO v(j)
        IF FUNCTION TRIM(fld(3 + j)) NOT = "-"
            MOVE fld(3 + j) TO num-text
            PERFORM to-number
            MOVE got TO v(j)
        END-IF
    END-PERFORM
    MOVE fld(9) TO num-text
    PERFORM to-number
    MOVE got TO want
    MOVE fld(10) TO num-text
    PERFORM to-number
    COMPUTE rel = got * 2.220446049250313E-16
    MOVE v(1) TO RM-H0
    MOVE v(2) TO RM-OM0
    MOVE FUNCTION TRIM(fld(3)) TO name-text
    PERFORM make-key
    ADD 1 TO replayed
    EVALUATE FUNCTION TRIM(fld(1))
        WHEN "virial_overdensity_bn98"
            CALL "rm_cosmo_virial_overdensity_bn98" USING RM-COSMO-PARAMS BY VALUE v(3)
                BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "halo_radius_kpc"
            CALL "rm_cosmo_halo_radius_kpc" USING RM-COSMO-PARAMS BY VALUE v(3) v(4) v(5)
                BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "halo_mass_msun"
            CALL "rm_cosmo_halo_mass_msun" USING RM-COSMO-PARAMS BY VALUE v(3) v(4) v(5)
                BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "nfw_density_msun_kpc3"
            CALL "rm_cosmo_nfw_density_msun_kpc3" USING BY VALUE v(1) v(2) v(3) v(4)
                BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "nfw_enclosed_mass_msun"
            CALL "rm_cosmo_nfw_enclosed_mass_msun" USING BY VALUE v(1) v(2) v(3) v(4)
                BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "nfw_circular_velocity_km_s"
            CALL "rm_cosmo_nfw_circular_velocity_km_s" USING BY VALUE v(1) v(2) v(3) v(4)
                BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "nfw_potential_km2_s2"
            CALL "rm_cosmo_nfw_potential_km2_s2" USING BY VALUE v(1) v(2) v(3) v(4)
                BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "nfw_convert_concentration"
            CALL "rm_cosmo_nfw_convert_concentration" USING BY VALUE v(1) v(2) v(3)
                BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "halo_concentration"
            CALL "rm_cosmo_halo_concentration" USING BY REFERENCE key-text
                BY VALUE v(1) v(2) BY REFERENCE got RM-COSMO-ERROR-DETAIL
                RETURNING code-value
        WHEN "halo_multiplicity"
            CALL "rm_cosmo_halo_multiplicity" USING BY REFERENCE key-text
                BY VALUE v(1) v(2) BY REFERENCE got RM-COSMO-ERROR-DETAIL
                RETURNING code-value
        WHEN OTHER
            DISPLAY "unknown function " FUNCTION TRIM(fld(1))
            STOP RUN RETURNING 1
    END-EVALUATE
    PERFORM check-f64
    PERFORM settings-replay.

identities.
    MOVE 70 TO RM-H0
    MOVE 0.3 TO RM-OM0
    MOVE 1.0E-12 TO v(1)
    MOVE 0.5 TO z-a
    MOVE "luminosity and flux round trip" TO name-text
    CALL "rm_cosmo_luminosity_erg_s" USING RM-COSMO-PARAMS BY VALUE z-a v(1)
        BY REFERENCE second RM-COSMO-ERROR-DETAIL RETURNING code-value
    IF code-value = 0
        CALL "rm_cosmo_flux_erg_s_cm2" USING RM-COSMO-PARAMS BY VALUE z-a second
            BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    END-IF
    MOVE v(1) TO want
    MOVE 1.0E-12 TO rel
    PERFORM expect-near
    MOVE "band luminosity, index 2" TO name-text
    MOVE 2 TO v(2)
    CALL "rm_cosmo_band_luminosity_erg_s" USING RM-COSMO-PARAMS BY VALUE z-a v(1) v(2)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    MOVE second TO want
    PERFORM expect-near
    MOVE "lookback additivity" TO name-text
    MOVE 2 TO z-b
    CALL "rm_cosmo_lookback_time_between" USING RM-COSMO-PARAMS BY VALUE z-a z-b
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    CALL "rm_cosmo_lookback_time" USING RM-COSMO-PARAMS BY VALUE z-b
        BY REFERENCE want RM-COSMO-ERROR-DETAIL RETURNING status-value
    CALL "rm_cosmo_lookback_time" USING RM-COSMO-PARAMS BY VALUE z-a
        BY REFERENCE second RM-COSMO-ERROR-DETAIL RETURNING status-value
    COMPUTE want = want - second
    PERFORM expect-near
    MOVE "kpc per arcsec" TO name-text
    MOVE 1 TO z-a
    CALL "rm_cosmo_proper_kpc_per_arcsec" USING RM-COSMO-PARAMS BY VALUE z-a
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    CALL "rm_cosmo_proper_kpc_per_arcmin" USING RM-COSMO-PARAMS BY VALUE z-a
        BY REFERENCE want RM-COSMO-ERROR-DETAIL RETURNING status-value
    COMPUTE want = want / 60
    PERFORM expect-near
    MOVE "survey volume, small area" TO name-text
    MOVE 0.5 TO z-a
    MOVE 1 TO z-b
    MOVE 100 TO v(3)
    CALL "rm_cosmo_survey_comoving_volume" USING RM-COSMO-PARAMS BY VALUE z-a z-b v(3)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    CALL "rm_cosmo_comoving_volume_between" USING RM-COSMO-PARAMS BY VALUE z-a z-b
        BY REFERENCE want RM-COSMO-ERROR-DETAIL RETURNING status-value
    IF code-value = 0 AND NOT (got > 0 AND got < want)
        MOVE 1 TO code-value
    END-IF
    MOVE got TO want
    PERFORM expect-near.

sets.
    CALL "rm_cosmo_set_count" RETURNING set-count
    ADD 1 TO rows-run
    IF set-count < 4
        ADD 1 TO rows-bad
        DISPLAY "FAIL set count"
    END-IF
    PERFORM VARYING set-index FROM 0 BY 1 UNTIL set-index >= set-count
        MOVE LOW-VALUES TO key-text
        CALL "rm_cosmo_set_key" USING BY VALUE set-index BY REFERENCE key-text
            BY VALUE set-capacity RETURNING code-value
        MOVE "set key" TO name-text
        ADD 1 TO rows-run
        IF code-value NOT = 0
            ADD 1 TO rows-bad
            DISPLAY "FAIL set key " set-index
        END-IF
        CALL "rm_cosmo_set_values_of" USING BY REFERENCE key-text RM-COSMO-SET-VALUES
            RM-COSMO-ERROR-DETAIL RETURNING code-value
        MOVE "set values" TO name-text
        COMPUTE got = RM-SET-OM0-VALUE + RM-SET-ODE0-VALUE
        MOVE 1 TO want
        MOVE 0.001 TO rel
        PERFORM expect-near
        MOVE 1 TO use-radiation
        CALL "rm_cosmo_set_params" USING BY REFERENCE key-text BY VALUE use-radiation
            BY REFERENCE RM-COSMO-PARAMS RM-COSMO-ERROR-DETAIL RETURNING code-value
        MOVE "set params" TO name-text
        MOVE RM-SET-H0-VALUE TO want
        MOVE RM-H0 TO got
        MOVE 1.0E-12 TO rel
        PERFORM expect-near
    END-PERFORM
    MOVE "set key out of range" TO name-text
    MOVE set-count TO set-index
    CALL "rm_cosmo_set_key" USING BY VALUE set-index BY REFERENCE key-text
        BY VALUE set-capacity RETURNING code-value
    PERFORM expect-error
    MOVE "no_such_set" TO name-text
    PERFORM make-key
    CALL "rm_cosmo_set_values_of" USING BY REFERENCE key-text RM-COSMO-SET-VALUES
        RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-error
    CALL "rm_cosmo_set_params" USING BY REFERENCE key-text BY VALUE use-radiation
        BY REFERENCE RM-COSMO-PARAMS RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-error
    INITIALIZE RM-COSMO-PARAMS
    MOVE RM-COSMO-KIND-FLAT TO RM-KIND
    MOVE RM-COSMO-DE-LAMBDA TO RM-DARK-ENERGY.

reject-model.
    INITIALIZE RM-COSMO-PARAMS
    MOVE 70 TO RM-H0
    MOVE 0.3 TO RM-OM0
    MOVE RM-COSMO-KIND-FLAT TO RM-KIND
    MOVE RM-COSMO-DE-LAMBDA TO RM-DARK-ENERGY.

rejects.
    PERFORM reject-model
    MOVE -2 TO v(1)
    MOVE 1 TO v(2)
    MOVE 0.5 TO v(3)
    MOVE 200 TO v(4)
    MOVE -1000000000000 TO v(5)
    MOVE "proper_kpc_per_arcsec" TO name-text
    CALL "rm_cosmo_proper_kpc_per_arcsec" USING RM-COSMO-PARAMS BY VALUE v(1)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "lookback_time_between" TO name-text
    CALL "rm_cosmo_lookback_time_between" USING RM-COSMO-PARAMS BY VALUE v(2) v(1)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "survey_comoving_volume" TO name-text
    CALL "rm_cosmo_survey_comoving_volume" USING RM-COSMO-PARAMS BY VALUE v(3) v(2) v(1)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "virial_overdensity_bn98" TO name-text
    CALL "rm_cosmo_virial_overdensity_bn98" USING RM-COSMO-PARAMS BY VALUE v(1)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "halo_radius_kpc" TO name-text
    CALL "rm_cosmo_halo_radius_kpc" USING RM-COSMO-PARAMS BY VALUE v(3) v(5) v(4)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "halo_mass_msun" TO name-text
    CALL "rm_cosmo_halo_mass_msun" USING RM-COSMO-PARAMS BY VALUE v(3) v(1) v(4)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "luminosity_erg_s" TO name-text
    CALL "rm_cosmo_luminosity_erg_s" USING RM-COSMO-PARAMS BY VALUE v(1) v(3)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "flux_erg_s_cm2" TO name-text
    CALL "rm_cosmo_flux_erg_s_cm2" USING RM-COSMO-PARAMS BY VALUE v(1) v(3)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "band_luminosity_erg_s" TO name-text
    CALL "rm_cosmo_band_luminosity_erg_s" USING RM-COSMO-PARAMS BY VALUE v(1) v(3) v(2)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "nfw_density_msun_kpc3" TO name-text
    CALL "rm_cosmo_nfw_density_msun_kpc3" USING BY VALUE v(5) v(4) v(4) v(4)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "nfw_enclosed_mass_msun" TO name-text
    CALL "rm_cosmo_nfw_enclosed_mass_msun" USING BY VALUE v(5) v(4) v(4) v(4)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "nfw_circular_velocity_km_s" TO name-text
    CALL "rm_cosmo_nfw_circular_velocity_km_s" USING BY VALUE v(5) v(4) v(4) v(4)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "nfw_potential_km2_s2" TO name-text
    CALL "rm_cosmo_nfw_potential_km2_s2" USING BY VALUE v(5) v(4) v(4) v(4)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "nfw_convert_concentration" TO name-text
    CALL "rm_cosmo_nfw_convert_concentration" USING BY VALUE v(1) v(4) v(4)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "duffy2008_200c_full_z0_2" TO name-text
    PERFORM make-key
    MOVE "halo_concentration" TO name-text
    CALL "rm_cosmo_halo_concentration" USING BY REFERENCE key-text BY VALUE v(5) v(3)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid
    MOVE "tinker2008_table2_delta200" TO name-text
    PERFORM make-key
    MOVE "halo_multiplicity" TO name-text
    CALL "rm_cosmo_halo_multiplicity" USING BY REFERENCE key-text BY VALUE v(1) v(3)
        BY REFERENCE got RM-COSMO-ERROR-DETAIL RETURNING code-value
    PERFORM expect-invalid.

*> Given halo reference data, when the settings form runs with the same
*> model and relation, then the oracle value remains within its row bound.
settings-replay.
    EVALUATE FUNCTION TRIM(fld(1))
        WHEN "halo_radius_kpc" WHEN "halo_mass_msun"
            PERFORM configure-settings
            MOVE Z"halo_overdensity" TO RM-S-KEY
            MOVE v(5) TO RM-S-X
            PERFORM set-numeric
            MOVE v(3) TO RM-S-X
            MOVE v(4) TO RM-S-Y
            IF FUNCTION TRIM(fld(1)) = "halo_radius_kpc"
                PERFORM RM-SETTINGS-HALO-RADIUS-KPC
            ELSE
                PERFORM RM-SETTINGS-HALO-MASS-MSUN
            END-IF
        WHEN "halo_concentration"
            PERFORM RM-SETTINGS-DEFAULT
            MOVE Z"halo_reference" TO RM-S-KEY
            MOVE Z"critical" TO RM-S-NAME
            IF FUNCTION TRIM(fld(3)) = "duffy2008_vir_full_z0_2"
                OR "duttonmaccio2014_nfw_vir"
                MOVE Z"virial_bn98" TO RM-S-NAME
            END-IF
            PERFORM RM-SETTINGS-SET-NAMED
            IF RM-S-CODE NOT = 0 STOP RUN RETURNING 1 END-IF
            MOVE Z"concentration_relation" TO RM-S-KEY
            MOVE key-text TO RM-S-NAME
            PERFORM RM-SETTINGS-SET-NAMED
            IF RM-S-CODE NOT = 0 STOP RUN RETURNING 1 END-IF
            MOVE Z"parameters.h0" TO RM-S-KEY
            MOVE 100 TO RM-S-X
            PERFORM set-numeric
            MOVE v(1) TO RM-S-X
            MOVE v(2) TO RM-S-Y
            PERFORM RM-SETTINGS-HALO-CONCENTRATION
        WHEN "halo_multiplicity"
            PERFORM RM-SETTINGS-DEFAULT
            MOVE Z"multiplicity_function" TO RM-S-KEY
            MOVE key-text TO RM-S-NAME
            PERFORM RM-SETTINGS-SET-NAMED
            IF RM-S-CODE NOT = 0 STOP RUN RETURNING 1 END-IF
            MOVE v(1) TO RM-S-X
            MOVE v(2) TO RM-S-Y
            PERFORM RM-SETTINGS-HALO-MULTIPLICITY
        WHEN OTHER EXIT PARAGRAPH
    END-EVALUATE
    MOVE RM-S-CODE TO code-value
    MOVE RM-S-RESULT TO got
    ADD 1 TO settings-rows
    PERFORM check-f64.
COPY "settings-config.cpy".
COPY "rmcosmo-settings-calls.cpy".
