// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

import {ISP1Verifier} from "@sp1-contracts/ISP1Verifier.sol";
import {IRiskProofVerifier} from "./interfaces/IRiskProofVerifier.sol";
import {RiskErrors} from "./libraries/RiskErrors.sol";

/// @notice Verifies an SP1 proof and decodes the public risk statement.
/// @dev This contract does not accept empty proof bytes. The SP1 mock verifier is not used.
contract RiskProofVerifier is IRiskProofVerifier {
    ISP1Verifier public immutable verifier;
    bytes32 public immutable programVKey;
    bytes32 public immutable expectedProgramId;
    uint256 public immutable expectedChainId;
    uint32 public immutable expectedModelVersion;

    constructor(
        address verifier_,
        bytes32 programVKey_,
        bytes32 expectedProgramId_,
        uint256 expectedChainId_,
        uint32 expectedModelVersion_
    ) {
        if (verifier_ == address(0)) revert RiskErrors.ZeroAddress();
        verifier = ISP1Verifier(verifier_);
        programVKey = programVKey_;
        expectedProgramId = expectedProgramId_;
        expectedChainId = expectedChainId_;
        expectedModelVersion = expectedModelVersion_;
    }

    function verifyRiskProof(bytes calldata publicValues, bytes calldata proofBytes)
        external
        view
        returns (RiskPublicValues memory values)
    {
        if (proofBytes.length < 4) revert RiskErrors.MalformedPublicValues();
        verifier.verifyProof(programVKey, publicValues, proofBytes);
        values = abi.decode(publicValues, (RiskPublicValues));
        if (values.chainId != expectedChainId) revert RiskErrors.InvalidChain(expectedChainId, values.chainId);
        if (values.programId != expectedProgramId) revert RiskErrors.InvalidProgram();
        if (values.riskModelVersion != expectedModelVersion) revert RiskErrors.InvalidModel();
        if (values.authenticityMode == 0 || values.authenticityMode > 2) {
            revert RiskErrors.InvalidAuthenticityMode(values.authenticityMode);
        }
        if (values.validUntil < block.timestamp) {
            revert RiskErrors.SnapshotExpired(values.validUntil, block.timestamp);
        }
    }
}
