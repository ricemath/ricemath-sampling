*> Test of von_mises through the C library. The rows of tests/data/von_mises.tsv (read in place; the folder is
*> the command-line argument) give k and the mean of cos x. The mean of 20000 draws must be within 5 standard
*> errors of it. One call with a negative concentration must fail with the kind InvalidInput.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VONMISES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO CASE-PATH ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES.
       01 CASE-REC PIC X(400).
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMDETAIL.
       01 DATA-DIR PIC X(200). 01 CASE-PATH PIC X(256). 01 AT-END PIC X.
       01 TAB PIC X VALUE X"09".
       01 F1 PIC X(40). 01 F2 PIC X(80). 01 F3 PIC X(80). 01 F4 PIC X(80).
       01 MAXN BINARY-DOUBLE VALUE 1. 01 CNT BINARY-DOUBLE.
       01 KCON COMP-2. 01 WANT COMP-2. 01 LOC COMP-2 VALUE 0.7. 01 ANGLE COMP-2.
       01 SUM1 COMP-2. 01 SUM2 COMP-2. 01 C COMP-2. 01 MEAN COMP-2. 01 SE COMP-2. 01 DIFF COMP-2.
       01 NDRAW BINARY-LONG VALUE 20000. 01 I BINARY-LONG.
       01 N BINARY-DOUBLE UNSIGNED.
       01 ST BINARY-LONG. 01 KIND BINARY-LONG.
       01 NEXT-PTR USAGE PROGRAM-POINTER.
       01 CHECKED BINARY-LONG VALUE 0. 01 FAILED BINARY-LONG VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT DATA-DIR FROM COMMAND-LINE
           CALL "rm_cobol_splitmix_address" RETURNING NEXT-PTR
           MOVE SPACES TO CASE-PATH
           STRING FUNCTION TRIM(DATA-DIR) "/von_mises.tsv" DELIMITED BY SIZE INTO CASE-PATH
           MOVE "N" TO AT-END
           OPEN INPUT CASES
           PERFORM UNTIL AT-END = "Y"
              READ CASES
                 AT END MOVE "Y" TO AT-END
                 NOT AT END PERFORM ONE-ROW
              END-READ
           END-PERFORM
           CLOSE CASES
           PERFORM BAD-INPUT
           DISPLAY "cobol von_mises: checked " CHECKED " failed " FAILED
           MOVE 0 TO RETURN-CODE
           IF FAILED > 0 OR CHECKED = 0
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       ONE-ROW.
           IF CASE-REC(1:9) NOT = "von_mises"
              EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F1 F2 F3 F4
           UNSTRING CASE-REC DELIMITED BY TAB INTO F1 F2 F3 F4
           CALL "rm_cobol_parse_doubles" USING F2 KCON BY VALUE MAXN RETURNING CNT
           CALL "rm_cobol_parse_doubles" USING F3 WANT BY VALUE MAXN RETURNING CNT
           IF KCON < 0.3 OR KCON > 20
              EXIT PARAGRAPH
           END-IF
           MOVE 7 TO N
           MOVE 0 TO SUM1 SUM2
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NDRAW
              INITIALIZE RM-SAMPLING-ERROR-DETAIL
              CALL "rm_sampling_von_mises" USING BY VALUE LOC KCON NEXT-PTR
                 BY REFERENCE N ANGLE RM-SAMPLING-ERROR-DETAIL RETURNING ST
              IF ST NOT = 0
                 ADD 1 TO FAILED
                 DISPLAY "FAIL von_mises status " ST
                 EXIT PARAGRAPH
              END-IF
              COMPUTE C = FUNCTION COS(ANGLE - LOC)
              ADD C TO SUM1
              COMPUTE SUM2 = SUM2 + C * C
           END-PERFORM
           COMPUTE MEAN = SUM1 / NDRAW
           COMPUTE SE = FUNCTION SQRT((SUM2 / NDRAW - MEAN * MEAN) / (NDRAW - 1))
           COMPUTE DIFF = FUNCTION ABS(MEAN - WANT)
           ADD 1 TO CHECKED
           IF DIFF > 5 * SE
              ADD 1 TO FAILED
              DISPLAY "FAIL von_mises k " KCON " mean " MEAN " want " WANT
           END-IF.
       BAD-INPUT.
           MOVE -1 TO KCON
           MOVE 1 TO N
           INITIALIZE RM-SAMPLING-ERROR-DETAIL
           CALL "rm_sampling_von_mises" USING BY VALUE LOC KCON NEXT-PTR
              BY REFERENCE N ANGLE RM-SAMPLING-ERROR-DETAIL RETURNING ST
           CALL "rm_sampling_error_kind" USING BY VALUE ST RETURNING KIND
           ADD 1 TO CHECKED
           IF ST = 0 OR KIND NOT = RM-SAMPLING-INVALID-INPUT
              ADD 1 TO FAILED
              DISPLAY "FAIL von_mises bad input status " ST
           END-IF.
