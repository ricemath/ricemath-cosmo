      *> Structs of ricemath_cosmo.h, with the same byte layout.
       01 RM-COSMO-PARAMS.
          05 RM-H0              COMP-2.
          05 RM-OM0             COMP-2.
          05 RM-ODE0            COMP-2.
          05 RM-T-CMB0          COMP-2.
          05 RM-N-EFF           COMP-2.
          05 RM-W0              COMP-2.
          05 RM-WA              COMP-2.
          05 RM-KIND            BINARY-LONG SIGNED.
          05 RM-DARK-ENERGY     BINARY-LONG SIGNED.
       01 RM-COSMO-PARAMS-F32.
          05 RM-F32-H0          COMP-1.
          05 RM-F32-OM0         COMP-1.
          05 RM-F32-ODE0        COMP-1.
          05 RM-F32-T-CMB0      COMP-1.
          05 RM-F32-N-EFF       COMP-1.
          05 RM-F32-W0          COMP-1.
          05 RM-F32-WA          COMP-1.
          05 RM-F32-KIND        BINARY-LONG SIGNED.
          05 RM-F32-DARK-ENERGY BINARY-LONG SIGNED.
       01 RM-COSMO-MODEL-VALUES.
          05 RM-MV-H0           COMP-2.
          05 RM-MV-OM0          COMP-2.
          05 RM-MV-ODE0         COMP-2.
          05 RM-MV-OGAMMA0      COMP-2.
          05 RM-MV-ONU0         COMP-2.
          05 RM-MV-OR0          COMP-2.
          05 RM-MV-OK0          COMP-2.
          05 RM-MV-FLAT         BINARY-LONG SIGNED.
          05 FILLER             PIC X(4).
       01 RM-COSMO-MODEL-VALUES-F32.
          05 RM-MVF-H0          COMP-1.
          05 RM-MVF-OM0         COMP-1.
          05 RM-MVF-ODE0        COMP-1.
          05 RM-MVF-OGAMMA0     COMP-1.
          05 RM-MVF-ONU0        COMP-1.
          05 RM-MVF-OR0         COMP-1.
          05 RM-MVF-OK0         COMP-1.
          05 RM-MVF-FLAT        BINARY-LONG SIGNED.
       01 RM-COSMO-ERROR-DETAIL.
          05 RM-ERR-CODE            BINARY-LONG SIGNED.
          05 RM-ERR-SET             BINARY-LONG UNSIGNED.
          05 RM-ERR-EXPECTED        BINARY-DOUBLE UNSIGNED.
          05 RM-ERR-FOUND           BINARY-DOUBLE UNSIGNED.
          05 RM-ERR-INDEX           BINARY-DOUBLE UNSIGNED.
          05 RM-ERR-EXPECTED-VALUE  COMP-2.
          05 RM-ERR-FOUND-VALUE     COMP-2.
          05 RM-ERR-FIELD           PIC X(32).
          05 RM-ERR-REASON          PIC X(128).
