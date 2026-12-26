// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

import {AccessControl} from "@openzeppelin/contracts/access/AccessControl.sol";
import {Pausable} from "@openzeppelin/contracts/utils/Pausable.sol";
import {IRiskProofVerifier} from "./interfaces/IRiskProofVerifier.sol";
import {RiskPolicyManager} from "./RiskPolicyManager.sol";
import {RiskErrors} from "./libraries/RiskErrors.sol";
import {RiskRoles} from "./access/RiskRoles.sol";

contract RiskProofRegistry is AccessControl, Pausable {
    struct Registration {
        bytes32 portfolioCommitment;
        bytes32 policyId;
        uint256 snapshotBlockNumber;
        bool thresholdSatisfied;
        uint8 authenticityMode;
        uint64 registeredAt;
    }

    IRiskProofVerifier public immutable riskVerifier;
    RiskPolicyManager public immutable policyManager;
    mapping(bytes32 registrationId => Registration) public registrations;

    event RiskProofRegistered(
        bytes32 indexed registrationId,
        bytes32 indexed portfolioCommitment,
        bytes32 indexed policyId,
        bool thresholdSatisfied,
        uint8 authenticityMode
    );

    constructor(address admin, address verifier, address policyManager_) {
        if (admin == address(0) || verifier == address(0) || policyManager_ == address(0)) {
            revert RiskErrors.ZeroAddress();
        }
        riskVerifier = IRiskProofVerifier(verifier);
        policyManager = RiskPolicyManager(policyManager_);
        _grantRole(DEFAULT_ADMIN_ROLE, admin);
        _grantRole(RiskRoles.PAUSER_ROLE, admin);
        _grantRole(RiskRoles.ADMIN_ROLE, admin);
    }

    function register(bytes calldata publicValues, bytes calldata proofBytes)
        external
        whenNotPaused
        returns (bytes32 registrationId)
    {
        IRiskProofVerifier.RiskPublicValues memory values = riskVerifier.verifyRiskProof(publicValues, proofBytes);
        policyManager.requireActive(values.policyId, values.riskModelVersion, values.programId);
        registrationId = keccak256(
            abi.encode(
                values.chainId,
                values.portfolioCommitment,
                values.policyId,
                values.snapshotBlockNumber,
                values.programId
            )
        );
        if (registrations[registrationId].registeredAt != 0) revert RiskErrors.DuplicateRegistration();
        registrations[registrationId] = Registration({
            portfolioCommitment: values.portfolioCommitment,
            policyId: values.policyId,
            snapshotBlockNumber: values.snapshotBlockNumber,
            thresholdSatisfied: values.thresholdSatisfied,
            authenticityMode: values.authenticityMode,
            registeredAt: uint64(block.timestamp)
        });
        emit RiskProofRegistered(
            registrationId,
            values.portfolioCommitment,
            values.policyId,
            values.thresholdSatisfied,
            values.authenticityMode
        );
    }

    function pause() external onlyRole(RiskRoles.PAUSER_ROLE) {
        _pause();
    }

    function unpause() external onlyRole(RiskRoles.ADMIN_ROLE) {
        _unpause();
    }
}
