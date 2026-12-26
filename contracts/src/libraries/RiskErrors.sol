// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

library RiskErrors {
    error ZeroAddress();
    error Unauthorized();
    error Paused();
    error InvalidProgram();
    error InvalidModel();
    error InvalidPolicy();
    error InvalidChain(uint256 expected, uint256 actual);
    error InvalidAuthenticityMode(uint8 mode);
    error SnapshotExpired(uint64 validUntil, uint256 nowTs);
    error DuplicateRegistration();
    error MalformedPublicValues();
    error PolicyInactive();
    error AttestationExpired();
    error InvalidSignature();
    error NonceUsed();
}
