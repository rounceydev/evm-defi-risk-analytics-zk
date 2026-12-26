// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

interface IRiskProofVerifier {
    struct RiskPublicValues {
        uint256 chainId;
        uint256 snapshotBlockNumber;
        bytes32 snapshotBlockHash;
        bytes32 portfolioCommitment;
        bytes32 priceCommitment;
        bytes32 policyId;
        uint32 riskModelVersion;
        bytes32 programId;
        uint8 authenticityMode;
        uint256 minHealthFactor;
        uint256 maxLtv;
        uint256 healthFactor;
        uint256 ltv;
        uint256 collateralUsd;
        uint256 debtUsd;
        uint256 liquidationAdjustedCollateralUsd;
        bool thresholdSatisfied;
        uint64 validUntil;
    }

    function verifyRiskProof(bytes calldata publicValues, bytes calldata proofBytes)
        external
        view
        returns (RiskPublicValues memory);
}
