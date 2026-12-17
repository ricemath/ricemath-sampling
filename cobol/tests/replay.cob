*> Replay of the reference rows of the library (the stream that tools/cobol/run_tests.sh makes).
*> Each row holds the inputs, the random words, the status and the bits of the result.
*> This program calls the C function with CALL and compares status and result bits.
*> Rows of functions that this program does not call are counted as skipped.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO CASE-PATH ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES.
       01 CASE-REC PIC X(4000).
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMDETAIL.
       01 CASE-PATH PIC X(256).
       01 AT-END PIC X VALUE "N".
       01 TAG PIC X(8).
       01 PREC PIC X(8).
       01 NAME PIC X(40).
       01 CASE-ID PIC X(40).
       01 ARGS PIC X(4000).
       01 RES PIC X(64).
       01 STATUS-TXT PIC X(16).
       01 FIELD-TXT PIC X(40).
       01 FN PIC X(80).
       01 N-ARGS BINARY-LONG.
       01 NFIX BINARY-LONG.
       01 N-WORDS BINARY-LONG.
       01 K BINARY-LONG.
       01 I BINARY-LONG.
       01 CHECKED BINARY-LONG VALUE 0.
       01 SKIPPED BINARY-LONG VALUE 0.
       01 FAILED BINARY-LONG VALUE 0.
       01 KNOWN PIC X.
       01 IS-F32 PIC X.
       01 NUMERIC-RESULT PIC X.
       01 HEX16 PIC X(16).
       01 HI BINARY-LONG.
       01 LO BINARY-LONG.
       01 CHV BINARY-LONG.
       01 POS BINARY-LONG.
       01 SLOT-X PIC X(8).
       01 ARG-AREA.
          05 ARG-X PIC X(8) OCCURS 8.
       01 ARG-VIEW REDEFINES ARG-AREA.
          05 ARG-D COMP-2 OCCURS 8.
       01 ARG-VIEW-U REDEFINES ARG-AREA.
          05 ARG-U BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 ARG-F-AREA.
          05 ARG-F COMP-1 OCCURS 8.
       01 WORD-AREA.
          05 W-COUNT BINARY-DOUBLE UNSIGNED.
          05 W-POS BINARY-DOUBLE UNSIGNED.
          05 W-X PIC X(8) OCCURS 3000.
       01 NEXT-PTR USAGE POINTER.
       01 OUT-AREA.
          05 OUT-D COMP-2.
       01 OUT-AREA-X REDEFINES OUT-AREA PIC X(8).
       01 OUT-AREA-U REDEFINES OUT-AREA.
          05 OUT-U BINARY-DOUBLE UNSIGNED.
       01 OUT-F COMP-1.
       01 OUT-I BINARY-LONG.
       01 EXP-X PIC X(8).
       01 EXP-VIEW REDEFINES EXP-X.
          05 EXP-D COMP-2.
       01 ST BINARY-LONG.
       01 WANT-ST BINARY-LONG.
       01 ERR-KIND BINARY-LONG.
       01 NAME-PTR USAGE POINTER.
       01 PROBE-RATE COMP-2 VALUE -1.0.
       LINKAGE SECTION.
       01 ERR-KIND-NAME PIC X(32).
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT CASE-PATH FROM COMMAND-LINE
           CALL "rm_cobol_next_word_address" RETURNING NEXT-PTR
           OPEN INPUT CASES
           PERFORM UNTIL AT-END = "Y"
              READ CASES
                 AT END MOVE "Y" TO AT-END
                 NOT AT END PERFORM ONE-ROW
              END-READ
           END-PERFORM
           CLOSE CASES
           PERFORM REJECT-PROBE
           DISPLAY "cobol replay: checked " CHECKED " skipped " SKIPPED
              " failed " FAILED
           MOVE 0 TO RETURN-CODE
           IF FAILED > 0 OR CHECKED = 0
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       ONE-ROW.
           MOVE SPACES TO ARGS RES STATUS-TXT FIELD-TXT
           UNSTRING CASE-REC DELIMITED BY ALL SPACE
              INTO TAG PREC NAME CASE-ID ARGS RES STATUS-TXT FIELD-TXT
           IF TAG NOT = "R"
              EXIT PARAGRAPH
           END-IF
           PERFORM CLASSIFY
           IF KNOWN = "N"
              ADD 1 TO SKIPPED
              EXIT PARAGRAPH
           END-IF
           MOVE "N" TO IS-F32
           IF PREC = "f32"
              MOVE "Y" TO IS-F32
           END-IF
           MOVE SPACES TO FN
           IF IS-F32 = "Y"
              STRING "rm_sampling_" FUNCTION TRIM(NAME) "_f32"
                 DELIMITED BY SIZE INTO FN
           ELSE
              STRING "rm_sampling_" FUNCTION TRIM(NAME)
                 DELIMITED BY SIZE INTO FN
           END-IF
*> libcob cannot resolve a name of more than 31 characters by a variable: count the row as skipped.
           IF FUNCTION LENGTH(FUNCTION TRIM(FN)) > 31
              ADD 1 TO SKIPPED
              EXIT PARAGRAPH
           END-IF
           PERFORM LOAD-SLOTS
           PERFORM CALL-IT
           PERFORM COMPARE-IT
           ADD 1 TO CHECKED.

*> NFIX is the count of the leading input slots, KNOWN says that this program calls it.
       CLASSIFY.
           MOVE "Y" TO KNOWN
           MOVE "N" TO NUMERIC-RESULT
           EVALUATE FUNCTION TRIM(NAME)
              WHEN "standard_normal" WHEN "uniform_fine"
                 MOVE 0 TO NFIX
              WHEN "normal_tail" WHEN "exponential" WHEN "chi_squared"
              WHEN "student_t" WHEN "reservoir_skip_start"
                 MOVE 1 TO NFIX
              WHEN "normal" WHEN "weibull" WHEN "gumbel" WHEN "logistic"
              WHEN "cauchy" WHEN "pareto" WHEN "gamma" WHEN "beta"
              WHEN "normal_truncated" WHEN "fisher_f"
                 MOVE 2 TO NFIX
              WHEN "normal_between"
                 MOVE 4 TO NFIX
              WHEN "uniform_open" WHEN "geometric" WHEN "uniform_below"
              WHEN "poisson"
                 MOVE 1 TO NFIX
              WHEN "bernoulli"
                 MOVE 1 TO NFIX
                 MOVE "Y" TO NUMERIC-RESULT
              WHEN "bernoulli_ratio"
                 MOVE 2 TO NFIX
                 MOVE "Y" TO NUMERIC-RESULT
              WHEN "binomial"
                 MOVE 2 TO NFIX
              WHEN "hypergeometric"
                 MOVE 3 TO NFIX
              WHEN OTHER
                 MOVE "N" TO KNOWN
           END-EVALUATE.

*> Turn the hex slots into 8 byte values: the first NFIX go to ARG-X, the rest to W-X.
       LOAD-SLOTS.
           MOVE 0 TO N-ARGS
           IF ARGS(1:1) NOT = "-"
              COMPUTE N-ARGS =
                 (FUNCTION LENGTH(FUNCTION TRIM(ARGS TRAILING)) + 1) / 17
           END-IF
           IF N-ARGS < NFIX
              MOVE NFIX TO N-ARGS
           END-IF
           MOVE LOW-VALUES TO ARG-AREA
           COMPUTE N-WORDS = N-ARGS - NFIX
           IF FUNCTION TRIM(NAME) = "uniform_open"
              MOVE 0 TO N-WORDS
           END-IF
           MOVE N-WORDS TO W-COUNT
           MOVE 0 TO W-POS
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > N-ARGS
              MOVE ARGS((K - 1) * 17 + 1:16) TO HEX16
              PERFORM HEX-TO-SLOT
              IF K <= NFIX
                 MOVE SLOT-X TO ARG-X(K)
              ELSE
                 IF K - NFIX <= N-WORDS
                    MOVE SLOT-X TO W-X(K - NFIX)
                 END-IF
              END-IF
           END-PERFORM
           IF RES(1:1) NOT = "-"
              MOVE RES(1:16) TO HEX16
              PERFORM HEX-TO-SLOT
              MOVE SLOT-X TO EXP-X
           ELSE
              MOVE LOW-VALUES TO EXP-X
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
              IF IS-F32 = "Y"
                 CALL "rm_cobol_narrow" USING ARG-D(K) ARG-F(K)
              END-IF
           END-PERFORM.

*> HEX16 holds a 64 bit value, high digit first; SLOT-X gets the bytes in memory order.
       HEX-TO-SLOT.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
              COMPUTE POS = 2 * (8 - I) + 1
              COMPUTE CHV = FUNCTION ORD(HEX16(POS:1)) - 1
              IF CHV > 96
                 COMPUTE HI = CHV - 87
              ELSE
                 COMPUTE HI = CHV - 48
              END-IF
              COMPUTE CHV = FUNCTION ORD(HEX16(POS + 1:1)) - 1
              IF CHV > 96
                 COMPUTE LO = CHV - 87
              ELSE
                 COMPUTE LO = CHV - 48
              END-IF
              MOVE FUNCTION CHAR(HI * 16 + LO + 1) TO SLOT-X(I:1)
           END-PERFORM.

       CALL-IT.
           MOVE LOW-VALUES TO OUT-AREA
           MOVE 0 TO OUT-F OUT-I
           INITIALIZE RM-SAMPLING-ERROR-DETAIL
           MOVE 0 TO ST
           EVALUATE FUNCTION TRIM(NAME)
              WHEN "uniform_open"
                 PERFORM CALL-UNIFORM-OPEN
              WHEN "bernoulli" WHEN "bernoulli_ratio"
                 PERFORM CALL-INT32-OUT
              WHEN "geometric" WHEN "poisson" WHEN "binomial"
              WHEN "hypergeometric" WHEN "uniform_below"
                 PERFORM CALL-U64-OUT
              WHEN "fisher_f"
                 PERFORM CALL-FISHER
              WHEN OTHER
                 PERFORM CALL-FLOAT-FAMILY
           END-EVALUATE.

*> double (COMP-2) or float (COMP-1) inputs BY VALUE, then the callback, ctx, out, detail.
       CALL-FLOAT-FAMILY.
           IF IS-F32 = "N"
              EVALUATE NFIX
                 WHEN 0
                    CALL FN USING BY VALUE NEXT-PTR BY REFERENCE
                       WORD-AREA OUT-D RM-SAMPLING-ERROR-DETAIL
                       RETURNING ST
                 WHEN 1
                    CALL FN USING BY VALUE ARG-D(1) NEXT-PTR BY REFERENCE
                       WORD-AREA OUT-D RM-SAMPLING-ERROR-DETAIL
                       RETURNING ST
                 WHEN 2
                    CALL FN USING BY VALUE ARG-D(1) ARG-D(2) NEXT-PTR
                       BY REFERENCE WORD-AREA OUT-D
                       RM-SAMPLING-ERROR-DETAIL RETURNING ST
                 WHEN 4
                    CALL FN USING BY VALUE ARG-D(1) ARG-D(2) ARG-D(3)
                       ARG-D(4) NEXT-PTR BY REFERENCE WORD-AREA OUT-D
                       RM-SAMPLING-ERROR-DETAIL RETURNING ST
              END-EVALUATE
           ELSE
              EVALUATE NFIX
                 WHEN 0
                    CALL FN USING BY VALUE NEXT-PTR BY REFERENCE
                       WORD-AREA OUT-F RM-SAMPLING-ERROR-DETAIL
                       RETURNING ST
                 WHEN 1
                    CALL FN USING BY VALUE ARG-F(1) NEXT-PTR BY REFERENCE
                       WORD-AREA OUT-F RM-SAMPLING-ERROR-DETAIL
                       RETURNING ST
                 WHEN 2
                    CALL FN USING BY VALUE ARG-F(1) ARG-F(2) NEXT-PTR
                       BY REFERENCE WORD-AREA OUT-F
                       RM-SAMPLING-ERROR-DETAIL RETURNING ST
                 WHEN 4
                    CALL FN USING BY VALUE ARG-F(1) ARG-F(2) ARG-F(3)
                       ARG-F(4) NEXT-PTR BY REFERENCE WORD-AREA OUT-F
                       RM-SAMPLING-ERROR-DETAIL RETURNING ST
              END-EVALUATE
              CALL "rm_cobol_widen" USING OUT-F OUT-D
           END-IF.

*> fisher_f(d1, d2, out, next_u64, ctx, detail): the output comes before the callback.
       CALL-FISHER.
           IF IS-F32 = "N"
              CALL FN USING BY VALUE ARG-D(1) ARG-D(2) BY REFERENCE OUT-D
                 BY VALUE NEXT-PTR BY REFERENCE WORD-AREA
                 RM-SAMPLING-ERROR-DETAIL RETURNING ST
           ELSE
              CALL FN USING BY VALUE ARG-F(1) ARG-F(2) BY REFERENCE OUT-F
                 BY VALUE NEXT-PTR BY REFERENCE WORD-AREA
                 RM-SAMPLING-ERROR-DETAIL RETURNING ST
              CALL "rm_cobol_widen" USING OUT-F OUT-D
           END-IF.

       CALL-UNIFORM-OPEN.
           IF IS-F32 = "N"
              CALL FN USING BY VALUE ARG-U(1) BY REFERENCE OUT-D
                 RM-SAMPLING-ERROR-DETAIL RETURNING ST
           ELSE
              CALL FN USING BY VALUE ARG-U(1) BY REFERENCE OUT-F
                 RM-SAMPLING-ERROR-DETAIL RETURNING ST
              CALL "rm_cobol_widen" USING OUT-F OUT-D
           END-IF.

*> bernoulli(p, next, ctx, int32 out, detail) and bernoulli_ratio(num, den, next, ctx, out, detail).
       CALL-INT32-OUT.
           IF FUNCTION TRIM(NAME) = "bernoulli_ratio"
              CALL FN USING BY VALUE ARG-U(1) ARG-U(2) NEXT-PTR
                 BY REFERENCE WORD-AREA OUT-I RM-SAMPLING-ERROR-DETAIL
                 RETURNING ST
           ELSE
              IF IS-F32 = "N"
                 CALL FN USING BY VALUE ARG-D(1) NEXT-PTR BY REFERENCE
                    WORD-AREA OUT-I RM-SAMPLING-ERROR-DETAIL RETURNING ST
              ELSE
                 CALL FN USING BY VALUE ARG-F(1) NEXT-PTR BY REFERENCE
                    WORD-AREA OUT-I RM-SAMPLING-ERROR-DETAIL RETURNING ST
              END-IF
           END-IF.

*> Functions with a uint64 result. Each has its own order of arguments.
       CALL-U64-OUT.
           EVALUATE FUNCTION TRIM(NAME)
              WHEN "uniform_below"
                 CALL FN USING BY VALUE ARG-U(1) NEXT-PTR BY REFERENCE
                    WORD-AREA OUT-U RM-SAMPLING-ERROR-DETAIL RETURNING ST
              WHEN "geometric"
                 IF IS-F32 = "N"
                    CALL FN USING BY VALUE ARG-D(1) NEXT-PTR BY REFERENCE
                       WORD-AREA OUT-U RM-SAMPLING-ERROR-DETAIL
                       RETURNING ST
                 ELSE
                    CALL FN USING BY VALUE ARG-F(1) NEXT-PTR BY REFERENCE
                       WORD-AREA OUT-U RM-SAMPLING-ERROR-DETAIL
                       RETURNING ST
                 END-IF
              WHEN "poisson"
                 IF IS-F32 = "N"
                    CALL FN USING BY VALUE ARG-D(1) BY REFERENCE OUT-U
                       BY VALUE NEXT-PTR BY REFERENCE WORD-AREA
                       RM-SAMPLING-ERROR-DETAIL RETURNING ST
                 ELSE
                    CALL FN USING BY VALUE ARG-F(1) BY REFERENCE OUT-U
                       BY VALUE NEXT-PTR BY REFERENCE WORD-AREA
                       RM-SAMPLING-ERROR-DETAIL RETURNING ST
                 END-IF
              WHEN "binomial"
                 IF IS-F32 = "N"
                    CALL FN USING BY VALUE ARG-U(1) ARG-D(2) BY REFERENCE
                       OUT-U BY VALUE NEXT-PTR BY REFERENCE WORD-AREA
                       RM-SAMPLING-ERROR-DETAIL RETURNING ST
                 ELSE
                    CALL FN USING BY VALUE ARG-U(1) ARG-F(2) BY REFERENCE
                       OUT-U BY VALUE NEXT-PTR BY REFERENCE WORD-AREA
                       RM-SAMPLING-ERROR-DETAIL RETURNING ST
                 END-IF
              WHEN "hypergeometric"
                 CALL FN USING BY VALUE ARG-U(1) ARG-U(2) ARG-U(3)
                    BY REFERENCE OUT-U BY VALUE NEXT-PTR BY REFERENCE
                    WORD-AREA RM-SAMPLING-ERROR-DETAIL RETURNING ST
           END-EVALUATE.

*> The row holds the C status. The result bits count only when the status is 0.
       COMPARE-IT.
           COMPUTE WANT-ST = FUNCTION NUMVAL(STATUS-TXT)
           IF ST NOT = WANT-ST
              ADD 1 TO FAILED
              DISPLAY "FAIL status " FUNCTION TRIM(NAME) " "
                 FUNCTION TRIM(CASE-ID) " got " ST " want " WANT-ST
              EXIT PARAGRAPH
           END-IF
           IF ST NOT = 0 OR RES(1:1) = "-"
              EXIT PARAGRAPH
           END-IF
           IF NUMERIC-RESULT = "Y"
              IF EXP-D NOT = OUT-I
                 ADD 1 TO FAILED
                 DISPLAY "FAIL result " FUNCTION TRIM(NAME) " "
                    FUNCTION TRIM(CASE-ID)
              END-IF
           ELSE
              IF EXP-X NOT = OUT-AREA-X
                 ADD 1 TO FAILED
                 DISPLAY "FAIL bits " FUNCTION TRIM(NAME) " "
                    FUNCTION TRIM(CASE-ID)
              END-IF
           END-IF.

*> Input that the library rejects: the caller gets a status, the process goes on.
       REJECT-PROBE.
           MOVE LOW-VALUES TO WORD-AREA
           CALL "rm_sampling_exponential" USING BY VALUE PROBE-RATE
              NEXT-PTR BY REFERENCE WORD-AREA OUT-D
              RM-SAMPLING-ERROR-DETAIL RETURNING ST
           CALL "rm_sampling_error_kind" USING BY VALUE ST RETURNING ERR-KIND
           CALL "rm_sampling_error_kind_name" USING BY VALUE ST
              RETURNING NAME-PTR
           SET ADDRESS OF ERR-KIND-NAME TO NAME-PTR
           IF ST = 0 OR ERR-KIND NOT = RM-SAMPLING-INVALID-INPUT
              ADD 1 TO FAILED
              DISPLAY "FAIL reject probe status " ST
           ELSE
              DISPLAY "rejected input: status " ST " kind " ERR-KIND
           END-IF.
