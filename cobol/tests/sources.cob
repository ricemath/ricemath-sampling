*> Tests of the functions that need a random source: unit_sphere, unit_ball, dirichlet and multinomial.
*> Each row of the reference files in tests/data/ (read in place; the folder is the command-line argument)
*> is called through the C library with the SplitMix64 source of the row and compared with the reference
*> value. A row with an InvalidInput error is called too: the status must have the kind InvalidInput.
*> The program exits with 1 when a row differs.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SOURCES.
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
       01 DATA-DIR PIC X(200). 01 CASE-PATH PIC X(256). 01 AT-END PIC X.
       01 TAB PIC X VALUE X"09".
       01 F1 PIC X(40). 01 F2 PIC X(80). 01 F3 PIC X(2000). 01 F4 PIC X(80).
       01 F5 PIC X(2000). 01 F6 PIC X(2000). 01 F7 PIC X(40). 01 F8 PIC X(40).
       01 V1 PIC X(40). 01 V2 PIC X(40). 01 V3 PIC X(40). 01 NTXT PIC X(20).
       01 N BINARY-DOUBLE UNSIGNED. 01 LEN BINARY-DOUBLE UNSIGNED. 01 DIM BINARY-DOUBLE UNSIGNED.
       01 LEN2 BINARY-DOUBLE UNSIGNED. 01 SEED BINARY-DOUBLE UNSIGNED. 01 IDX BINARY-LONG. 01 CNT BINARY-DOUBLE.
       01 K BINARY-LONG. 01 MAXN BINARY-DOUBLE VALUE 64.
       01 ST BINARY-LONG. 01 KIND BINARY-LONG. 01 OK BINARY-LONG.
       01 NEXT-PTR USAGE PROGRAM-POINTER.
       01 SKIPPED BINARY-LONG VALUE 0. 01 CHECKED BINARY-LONG VALUE 0. 01 FAILED BINARY-LONG VALUE 0. 01 ERRS BINARY-LONG VALUE 0.
       01 KFAC COMP-2. 01 SCALE COMP-2. 01 OEXP COMP-2.
       01 W-TAB. 05 WT COMP-2 OCCURS 64.
       01 WF-TAB. 05 WF COMP-1 OCCURS 64.
       01 OUT-TAB. 05 OUTV COMP-2 OCCURS 64.
       01 CNT-TAB. 05 CT BINARY-DOUBLE UNSIGNED OCCURS 64.
       01 EXP-TAB. 05 EXP-U BINARY-DOUBLE UNSIGNED OCCURS 64.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT DATA-DIR FROM COMMAND-LINE
           CALL "rm_cobol_splitmix_address" RETURNING NEXT-PTR
           MOVE SPACES TO CASE-PATH
           STRING FUNCTION TRIM(DATA-DIR) "/sphere.tsv" DELIMITED BY SIZE INTO CASE-PATH
           PERFORM RUN-FILE
           MOVE SPACES TO CASE-PATH
           STRING FUNCTION TRIM(DATA-DIR) "/dirichlet.tsv" DELIMITED BY SIZE INTO CASE-PATH
           PERFORM RUN-FILE
           MOVE SPACES TO CASE-PATH
           STRING FUNCTION TRIM(DATA-DIR) "/multinomial.tsv" DELIMITED BY SIZE INTO CASE-PATH
           PERFORM RUN-FILE
           DISPLAY "cobol sources: checked " CHECKED " errors " ERRS " skipped " SKIPPED " failed " FAILED
           MOVE 0 TO RETURN-CODE
           IF FAILED > 0 OR CHECKED = 0
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       RUN-FILE.
           MOVE "N" TO AT-END
           OPEN INPUT CASES
           PERFORM UNTIL AT-END = "Y"
              READ CASES
                 AT END MOVE "Y" TO AT-END
                 NOT AT END PERFORM ONE-ROW
              END-READ
           END-PERFORM
           CLOSE CASES.
       ONE-ROW.
*> A row longer than the record (4000 characters) is cut: leave it out and count it.
           IF CASE-REC(3900:1) NOT = SPACE
              ADD 1 TO SKIPPED
              EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F1 F2 F3 F4 F5 F6 F7 F8
           UNSTRING CASE-REC DELIMITED BY TAB INTO F1 F2 F3 F4 F5 F6 F7 F8
           EVALUATE FUNCTION TRIM(F1)
              WHEN "unit_sphere" PERFORM DO-SPHERE
              WHEN "unit_ball" PERFORM DO-SPHERE
              WHEN "dirichlet" PERFORM DO-DIRICHLET
              WHEN "multinomial" PERFORM DO-MULTINOMIAL
           END-EVALUATE.
*> The seed is the segment s<seed> of the variant, the component the segment j<index>.
       PARSE-VARIANT.
           MOVE SPACES TO V1 V2 V3
           UNSTRING F2 DELIMITED BY "/" INTO V1 V2 V3
           COMPUTE SEED = FUNCTION NUMVAL(V2(2:))
           MOVE 0 TO IDX
           IF V3(1:1) = "j"
              COMPUTE IDX = FUNCTION NUMVAL(V3(2:))
           END-IF.
*> Columns 5 to 8: the reference value, its text, the scale and the factor k. Returns OK = 1 when it is close.
       COMPARE-COMPONENT.
           CALL "rm_cobol_parse_doubles" USING F5 OEXP BY VALUE MAXN RETURNING CNT
           CALL "rm_cobol_parse_doubles" USING F7 SCALE BY VALUE MAXN RETURNING CNT
           CALL "rm_cobol_parse_doubles" USING F8 KFAC BY VALUE MAXN RETURNING CNT
           CALL "rm_cobol_close" USING BY VALUE OUTV(IDX + 1) OEXP KFAC SCALE RETURNING OK.
       CHECK-ERROR-ROW.
           ADD 1 TO CHECKED ADD 1 TO ERRS
           CALL "rm_sampling_error_kind" USING BY VALUE ST RETURNING KIND
           IF ST = 0 OR KIND NOT = RM-SAMPLING-INVALID-INPUT
              ADD 1 TO FAILED
              DISPLAY "FAIL error row " FUNCTION TRIM(F1) " " FUNCTION TRIM(F2) " status " ST
           END-IF.
       DO-SPHERE.
           IF F4(1:1) NOT = "-" AND F4(1:12) NOT = "InvalidInput"
              ADD 1 TO SKIPPED
              EXIT PARAGRAPH
           END-IF
           PERFORM PARSE-VARIANT
           COMPUTE DIM = FUNCTION NUMVAL(F3)
           MOVE SEED TO N
           INITIALIZE RM-SAMPLING-ERROR-DETAIL
           IF FUNCTION TRIM(F1) = "unit_sphere"
              CALL "rm_sampling_unit_sphere" USING BY REFERENCE OUT-TAB BY VALUE DIM NEXT-PTR
                 BY REFERENCE N RM-SAMPLING-ERROR-DETAIL RETURNING ST
           ELSE
              CALL "rm_sampling_unit_ball" USING BY REFERENCE OUT-TAB BY VALUE DIM NEXT-PTR
                 BY REFERENCE N RM-SAMPLING-ERROR-DETAIL RETURNING ST
           END-IF
           IF F4(1:1) NOT = "-"
              PERFORM CHECK-ERROR-ROW
              EXIT PARAGRAPH
           END-IF
           ADD 1 TO CHECKED
           PERFORM COMPARE-COMPONENT
           IF ST NOT = 0 OR OK = 0
              ADD 1 TO FAILED
              DISPLAY "FAIL " FUNCTION TRIM(F1) " " FUNCTION TRIM(F2) " status " ST
           END-IF.
       DO-DIRICHLET.
           IF F4(1:1) NOT = "-" AND F4(1:12) NOT = "InvalidInput"
              ADD 1 TO SKIPPED
              EXIT PARAGRAPH
           END-IF
           PERFORM PARSE-VARIANT
           MOVE SEED TO N
           CALL "rm_cobol_parse_doubles" USING F3 W-TAB BY VALUE MAXN RETURNING CNT
           MOVE CNT TO LEN
           INITIALIZE RM-SAMPLING-ERROR-DETAIL
           CALL "rm_sampling_dirichlet" USING BY REFERENCE W-TAB BY VALUE LEN
              BY REFERENCE OUT-TAB BY VALUE LEN NEXT-PTR
              BY REFERENCE N RM-SAMPLING-ERROR-DETAIL RETURNING ST
           IF F4(1:1) NOT = "-"
              PERFORM CHECK-ERROR-ROW
              EXIT PARAGRAPH
           END-IF
           ADD 1 TO CHECKED
           PERFORM COMPARE-COMPONENT
           IF ST NOT = 0 OR OK = 0
              ADD 1 TO FAILED
              DISPLAY "FAIL dirichlet " FUNCTION TRIM(F2) " status " ST
           END-IF.
*> Columns: n, weights, out_len, error, counts, words. The seed is the segment s<seed> of the variant.
       DO-MULTINOMIAL.
           MOVE SPACES TO V1 V2 V3
           UNSTRING F2 DELIMITED BY "/" INTO V1 V2 V3
           COMPUTE SEED = FUNCTION NUMVAL(V2(2:))
           MOVE SEED TO N
           COMPUTE DIM = FUNCTION NUMVAL(F3)
           CALL "rm_cobol_parse_doubles" USING F4 W-TAB BY VALUE MAXN RETURNING CNT
           MOVE CNT TO LEN
           COMPUTE LEN2 = FUNCTION NUMVAL(F5)
           INITIALIZE RM-SAMPLING-ERROR-DETAIL
*> A row of the variant f32 is called through the single-precision function with the weights as float.
           IF V1(1:3) = "f32"
              PERFORM VARYING K FROM 1 BY 1 UNTIL K > LEN
                 COMPUTE WF(K) = WT(K)
              END-PERFORM
              CALL "rm_sampling_multinomial_f32" USING BY VALUE DIM BY REFERENCE WF-TAB BY VALUE LEN
                 BY REFERENCE CNT-TAB BY VALUE LEN2 NEXT-PTR
                 BY REFERENCE N RM-SAMPLING-ERROR-DETAIL RETURNING ST
           ELSE
              CALL "rm_sampling_multinomial" USING BY VALUE DIM BY REFERENCE W-TAB BY VALUE LEN
                 BY REFERENCE CNT-TAB BY VALUE LEN2 NEXT-PTR
                 BY REFERENCE N RM-SAMPLING-ERROR-DETAIL RETURNING ST
           END-IF
           IF F6(1:1) NOT = "-"
              PERFORM CHECK-ERROR-ROW
              EXIT PARAGRAPH
           END-IF
           ADD 1 TO CHECKED
           CALL "rm_cobol_parse_u64s" USING F7 EXP-TAB BY VALUE 64 RETURNING CNT
           MOVE 1 TO OK
           IF ST NOT = 0
              MOVE 0 TO OK
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > LEN2
              IF EXP-U(K) NOT = CT(K)
                 MOVE 0 TO OK
              END-IF
           END-PERFORM
           IF OK = 0
              ADD 1 TO FAILED
              DISPLAY "FAIL multinomial " FUNCTION TRIM(F2) " status " ST
           END-IF.
