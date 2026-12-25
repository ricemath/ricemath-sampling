*> Tests of von_mises. Each row of tests/data/von_mises.tsv (read in place; the folder is the command-line
*> argument) gives a concentration k and the mean of cos x. The mean of cos over many draws through the C library
*> with the SplitMix64 source must be within 5 standard errors of it. Also: one invalid input must give the
*> kind InvalidInput, and a source with no word left must give a status and no crash.
*> The program exits with 1 when a check fails.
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
       01 SEED BINARY-DOUBLE UNSIGNED. 01 I BINARY-LONG. 01 DRAWS BINARY-LONG VALUE 8000.
       01 ST BINARY-LONG. 01 KIND BINARY-LONG.
       01 CHECKED BINARY-LONG VALUE 0. 01 FAILED BINARY-LONG VALUE 0.
       01 NEXT-PTR USAGE PROGRAM-POINTER. 01 EMPTY-PTR USAGE PROGRAM-POINTER.
       01 LOC COMP-2 VALUE 0. 01 KK COMP-2. 01 WANT COMP-2. 01 OUTX COMP-2. 01 TOTAL COMP-2.
       01 GOT COMP-2. 01 BOUND COMP-2. 01 DIFF COMP-2. 01 PI-V COMP-2 VALUE 3.14159265358979.
       01 NEG COMP-2 VALUE -1. 01 KONE COMP-2 VALUE 1.
       01 EMPTY-TAB. 05 ET BINARY-DOUBLE UNSIGNED OCCURS 3 VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT DATA-DIR FROM COMMAND-LINE
           CALL "rm_cobol_splitmix_address" RETURNING NEXT-PTR
           COMPUTE BOUND = 5 * 0.71 / FUNCTION SQRT(DRAWS)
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
           PERFORM EMPTY-SOURCE
           DISPLAY "cobol von_mises: checked " CHECKED " failed " FAILED
           MOVE 0 TO RETURN-CODE
           IF FAILED > 0 OR CHECKED < 7
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       ONE-ROW.
           IF CASE-REC(1:1) = "#" OR CASE-REC(1:9) NOT = "von_mises"
              EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F1 F2 F3 F4
           UNSTRING CASE-REC DELIMITED BY TAB INTO F1 F2 F3 F4
           COMPUTE KK = FUNCTION NUMVAL(F2)
           COMPUTE WANT = FUNCTION NUMVAL(F3)
           MOVE 11 TO SEED
           MOVE 0 TO TOTAL
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > DRAWS
              INITIALIZE RM-SAMPLING-ERROR-DETAIL
              CALL "rm_sampling_von_mises" USING BY VALUE LOC KK NEXT-PTR
                 BY REFERENCE SEED OUTX RM-SAMPLING-ERROR-DETAIL RETURNING ST
              IF ST NOT = 0 OR OUTX <= -3.1415926535 OR OUTX > PI-V
                 ADD 1 TO FAILED
                 DISPLAY "FAIL von_mises k " FUNCTION TRIM(F2) " status " ST
                 EXIT PERFORM
              END-IF
              COMPUTE TOTAL = TOTAL + FUNCTION COS(OUTX)
           END-PERFORM
           COMPUTE GOT = TOTAL / DRAWS
           COMPUTE DIFF = FUNCTION ABS(GOT - WANT)
           ADD 1 TO CHECKED
           IF DIFF >= BOUND
              ADD 1 TO FAILED
              DISPLAY "FAIL mean cos k " FUNCTION TRIM(F2) " got " GOT " want " WANT
           END-IF.
       BAD-INPUT.
           MOVE 3 TO SEED
           MOVE 7 TO OUTX
           INITIALIZE RM-SAMPLING-ERROR-DETAIL
           CALL "rm_sampling_von_mises" USING BY VALUE LOC NEG NEXT-PTR
              BY REFERENCE SEED OUTX RM-SAMPLING-ERROR-DETAIL RETURNING ST
           CALL "rm_sampling_error_kind" USING BY VALUE ST RETURNING KIND
           ADD 1 TO CHECKED
           IF ST = 0 OR KIND NOT = RM-SAMPLING-INVALID-INPUT OR OUTX NOT = 7
              ADD 1 TO FAILED
              DISPLAY "FAIL invalid concentration status " ST
           END-IF.
*> The table source of the shim returns 0 when it has no word left: the call must give a status and return.
       EMPTY-SOURCE.
           CALL "rm_cobol_next_word_address" RETURNING EMPTY-PTR
           MOVE 0 TO ET(1)
           MOVE 0 TO ET(2)
           INITIALIZE RM-SAMPLING-ERROR-DETAIL
           CALL "rm_sampling_von_mises" USING BY VALUE LOC KONE EMPTY-PTR
              BY REFERENCE EMPTY-TAB OUTX RM-SAMPLING-ERROR-DETAIL RETURNING ST
           ADD 1 TO CHECKED
           IF ST < 0
              ADD 1 TO FAILED
              DISPLAY "FAIL empty source status " ST
           END-IF.
