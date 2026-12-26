// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.1.1
{
    // the app's status, and whether a signature is required
    var delivered = false;
    var signedFor = true;
    // no safe place named; the scanner logged the parcel at the door
    var hasSafePlace = false;
    var scannedAtDoor = true;

    // && never reads hasSafePlace, because !signedFor is false
    var canLeave = !signedFor && hasSafePlace;
    var leaveWord = canLeave ? "yes" : "no";
    Console.WriteLine($"leave at the door: {leaveWord}");
    var anotherAttempt = !delivered && !canLeave;
    var attemptWord = anotherAttempt ? "yes" : "no";
    Console.WriteLine($"needs another attempt: {attemptWord}");
    // ^ is true when exactly one side is true
    var recordsDisagree = scannedAtDoor ^ delivered;
    var disagreeWord = recordsDisagree ? "yes" : "no";
    Console.WriteLine($"scanner and app disagree: {disagreeWord}");

    // Watch out: && skips the right side, & runs it
    var checks = 0;
    var shortResult = delivered && ++checks > 0 && signedFor;
    if (shortResult || checks != 0) throw new Exception("&& short-circuits");
    var fullResult = delivered & (++checks > 0 & signedFor);
    if (fullResult || checks != 1) throw new Exception("& runs both sides");
    // Watch out: in C#, == binds tighter than &
    if ((delivered & signedFor == false) != false) throw new Exception("precedence");
    // Watch out: ~ on a byte, and lifted & on bool?
    byte noBits = 0;
    if ((byte)~noBits != 255) throw new Exception("bitwise not");
    bool? paid = true;
    bool? insured = null;
    bool? noAnswer = null;
    if ((paid & insured) != null || (noAnswer & false) != false || (noAnswer | true) != true)
        throw new Exception("three-valued logic");
}

// Code 4.1.3
{
    var delivered = false;
    var signedFor = true;
    var recordsDisagree = true;

    // |= folds a condition into a flag; & runs both of its sides
    var review = false;
    review |= recordsDisagree;
    review |= signedFor & !delivered;
    var reviewWord = review ? "yes" : "no";
    Console.WriteLine($"flag for review: {reviewWord}");
}
