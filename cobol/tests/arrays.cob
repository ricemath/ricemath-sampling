*> Tests of the functions with lists: cholesky_lower, alias_weights_from_float and alias_build_float.
*> Each row of the reference files in tests/data/ (read in place; the folder is the command-line argument)
*> is called through the C library and compared with the reference value. A row with an error is called
*> too: the status must have the kind InvalidInput. The program exits with 1 when a row differs.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARRAYS.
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
       01 F5 PIC X(2000). 01 F6 PIC X(40). 01 F7 PIC X(40). 01 F8 PIC X(40).
       01 NTXT PIC X(20). 01 LISTTXT PIC X(2000). 01 V1 PIC X(40). 01 V2 PIC X(40). 01 V3 PIC X(40).
       01 N BINARY-DOUBLE UNSIGNED. 01 LEN BINARY-DOUBLE UNSIGNED. 01 LEN2 BINARY-DOUBLE UNSIGNED.
       01 IDX BINARY-LONG. 01 CNT BINARY-DOUBLE. 01 K BINARY-LONG. 01 MAXN BINARY-DOUBLE VALUE 64.
       01 ST BINARY-LONG. 01 KIND BINARY-LONG. 01 OK BINARY-LONG.
       01 SKIPPED BINARY-LONG VALUE 0. 01 CHECKED BINARY-LONG VALUE 0. 01 FAILED BINARY-LONG VALUE 0. 01 ERRS BINARY-LONG VALUE 0.
       01 KFAC COMP-2. 01 SCALE COMP-2. 01 OEXP COMP-2.
       01 COV-TAB. 05 COV COMP-2 OCCURS 64.
       01 LOWER-TAB. 05 LOWER COMP-2 OCCURS 64.
       01 W-TAB. 05 WT COMP-2 OCCURS 64.
       01 SC-TAB. 05 SC BINARY-DOUBLE UNSIGNED OCCURS 64.
       01 TH-TAB. 05 TH BINARY-DOUBLE UNSIGNED OCCURS 64.
       01 AL-TAB. 05 AL BINARY-LONG UNSIGNED OCCURS 64.
       01 WK-TAB. 05 WK BINARY-LONG UNSIGNED OCCURS 64.
       01 EXP-TAB. 05 EXP-U BINARY-DOUBLE UNSIGNED OCCURS 200.
       01 OUT-U64 BINARY-DOUBLE UNSIGNED. 01 OUT-U32 BINARY-LONG UNSIGNED.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT DATA-DIR FROM COMMAND-LINE
           MOVE SPACES TO CASE-PATH
           STRING FUNCTION TRIM(DATA-DIR) "/multivariate_normal.tsv" DELIMITED BY SIZE INTO CASE-PATH
           PERFORM RUN-FILE
           MOVE SPACES TO CASE-PATH
           STRING FUNCTION TRIM(DATA-DIR) "/alias_float.tsv" DELIMITED BY SIZE INTO CASE-PATH
           PERFORM RUN-FILE
           DISPLAY "cobol arrays: checked " CHECKED " errors " ERRS " skipped " SKIPPED " failed " FAILED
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
              WHEN "cholesky_lower" PERFORM DO-CHOLESKY
              WHEN "alias_weights_from_float" IF F2(1:3) = "f64" PERFORM DO-WEIGHTS END-IF
              WHEN "alias_build_float" IF F2(1:3) = "f64" PERFORM DO-BUILD END-IF
           END-EVALUATE.
*> The row says InvalidInput: the status must be an error of that kind. Returns OK = 1 when the row is done.
       CHECK-ERROR-ROW.
           ADD 1 TO CHECKED ADD 1 TO ERRS
           CALL "rm_sampling_error_kind" USING BY VALUE ST RETURNING KIND
           IF ST = 0 OR KIND NOT = RM-SAMPLING-INVALID-INPUT
              ADD 1 TO FAILED
              DISPLAY "FAIL error row " FUNCTION TRIM(F1) " " FUNCTION TRIM(F3(1:40)) " status " ST
           END-IF.
       DO-CHOLESKY.
           MOVE SPACES TO NTXT LISTTXT V1 V2 V3
           UNSTRING F3 DELIMITED BY ";" INTO NTXT LISTTXT
           COMPUTE N = FUNCTION NUMVAL(NTXT)
           COMPUTE LEN = N * N
           CALL "rm_cobol_parse_doubles" USING LISTTXT COV-TAB BY VALUE MAXN RETURNING CNT
           UNSTRING F2 DELIMITED BY "/" INTO V1 V2 V3
           COMPUTE IDX = FUNCTION NUMVAL(V3(2:))
*> The row badlower gives the output list the wrong length (3).
           IF V1(1:8) = "badlower"
              MOVE 3 TO LEN
           END-IF
           INITIALIZE RM-SAMPLING-ERROR-DETAIL
           CALL "rm_sampling_cholesky_lower" USING BY REFERENCE COV-TAB BY VALUE CNT N
              BY REFERENCE LOWER-TAB BY VALUE LEN BY REFERENCE RM-SAMPLING-ERROR-DETAIL RETURNING ST
           IF F4(1:1) NOT = "-"
              PERFORM CHECK-ERROR-ROW
              EXIT PARAGRAPH
           END-IF
           ADD 1 TO CHECKED
           CALL "rm_cobol_parse_doubles" USING F5 OEXP BY VALUE MAXN RETURNING CNT
           CALL "rm_cobol_parse_doubles" USING F7 SCALE BY VALUE MAXN RETURNING CNT
           CALL "rm_cobol_parse_doubles" USING F8 KFAC BY VALUE MAXN RETURNING CNT
           CALL "rm_cobol_close" USING BY VALUE LOWER(IDX + 1) OEXP KFAC SCALE RETURNING OK
           IF ST NOT = 0 OR OK = 0
              ADD 1 TO FAILED
              DISPLAY "FAIL cholesky_lower " FUNCTION TRIM(F2) " status " ST
           END-IF.
       DO-WEIGHTS.
           CALL "rm_cobol_parse_doubles" USING F3 W-TAB BY VALUE MAXN RETURNING CNT
           MOVE CNT TO LEN
           INITIALIZE RM-SAMPLING-ERROR-DETAIL
           CALL "rm_cobol_alias_weights_ff" USING BY REFERENCE W-TAB BY VALUE LEN
              BY REFERENCE SC-TAB BY VALUE LEN BY REFERENCE OUT-U32 RM-SAMPLING-ERROR-DETAIL RETURNING ST
           IF F4(1:1) NOT = "-"
              PERFORM CHECK-ERROR-ROW
              EXIT PARAGRAPH
           END-IF
           ADD 1 TO CHECKED
           CALL "rm_cobol_parse_u64s" USING F5 EXP-TAB BY VALUE 200 RETURNING CNT
           MOVE 1 TO OK
           IF ST NOT = 0 OR EXP-U(1) NOT = OUT-U32
              MOVE 0 TO OK
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > LEN
              IF EXP-U(K + 1) NOT = SC(K)
                 MOVE 0 TO OK
              END-IF
           END-PERFORM
           IF OK = 0
              ADD 1 TO FAILED
              DISPLAY "FAIL alias_weights_from_float " FUNCTION TRIM(F3) " status " ST
           END-IF.
       DO-BUILD.
           CALL "rm_cobol_parse_doubles" USING F3 W-TAB BY VALUE MAXN RETURNING CNT
           MOVE CNT TO LEN
           INITIALIZE RM-SAMPLING-ERROR-DETAIL
           CALL "rm_sampling_alias_build_float" USING BY REFERENCE W-TAB BY VALUE LEN
              BY REFERENCE SC-TAB BY VALUE LEN BY REFERENCE TH-TAB BY VALUE LEN
              BY REFERENCE AL-TAB BY VALUE LEN BY REFERENCE WK-TAB BY VALUE LEN
              BY REFERENCE OUT-U64 RM-SAMPLING-ERROR-DETAIL RETURNING ST
           IF F4(1:1) NOT = "-"
              PERFORM CHECK-ERROR-ROW
              EXIT PARAGRAPH
           END-IF
           ADD 1 TO CHECKED
           CALL "rm_cobol_parse_u64s" USING F5 EXP-TAB BY VALUE 200 RETURNING CNT
           MOVE 1 TO OK
           IF ST NOT = 0 OR EXP-U(1) NOT = OUT-U64
              MOVE 0 TO OK
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > LEN
              IF EXP-U(K + 1) NOT = TH(K) OR EXP-U(K + 1 + LEN) NOT = AL(K)
                 MOVE 0 TO OK
              END-IF
           END-PERFORM
           IF OK = 0
              ADD 1 TO FAILED
              DISPLAY "FAIL alias_build_float " FUNCTION TRIM(F3) " status " ST
           END-IF.
