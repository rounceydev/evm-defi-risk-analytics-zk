// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

import {AccessControl} from "@openzeppelin/contracts/access/AccessControl.sol";
import {Pausable} from "@openzeppelin/contracts/utils/Pausable.sol";
import {RiskErrors} from "./libraries/RiskErrors.sol";
import {RiskRoles} from "./access/RiskRoles.sol";

contract RiskPolicyManager is AccessControl, Pausable {
    struct Policy {
        uint32 modelVersion;
        uint256 minHealthFactor;
        uint256 maxLtv;
        bytes32 programId;
        bool active;
    }

    mapping(bytes32 policyId => Policy) public policies;
    mapping(bytes32 programId => bool) public approvedPrograms;
    mapping(uint32 modelVersion => bool) public approvedModels;

    event PolicyRegistered(bytes32 indexed policyId, uint32 modelVersion, bytes32 programId);
    event PolicyStatusChanged(bytes32 indexed policyId, bool active);
    event ProgramApproved(bytes32 indexed programId, bool approved);
    event ModelApproved(uint32 indexed modelVersion, bool approved);

    constructor(address admin) {
        if (admin == address(0)) revert RiskErrors.ZeroAddress();
        _grantRole(DEFAULT_ADMIN_ROLE, admin);
        _grantRole(RiskRoles.ADMIN_ROLE, admin);
        _grantRole(RiskRoles.POLICY_MANAGER_ROLE, admin);
        _grantRole(RiskRoles.PAUSER_ROLE, admin);
    }

    function registerPolicy(
        bytes32 policyId,
        uint32 modelVersion,
        uint256 minHealthFactor,
        uint256 maxLtv,
        bytes32 programId
    ) external onlyRole(RiskRoles.POLICY_MANAGER_ROLE) whenNotPaused {
        if (!approvedModels[modelVersion]) revert RiskErrors.InvalidModel();
        if (!approvedPrograms[programId]) revert RiskErrors.InvalidProgram();
        policies[policyId] = Policy({
            modelVersion: modelVersion,
            minHealthFactor: minHealthFactor,
            maxLtv: maxLtv,
            programId: programId,
            active: true
        });
        emit PolicyRegistered(policyId, modelVersion, programId);
    }

    function setPolicyActive(bytes32 policyId, bool active) external onlyRole(RiskRoles.POLICY_MANAGER_ROLE) {
        if (policies[policyId].programId == bytes32(0)) revert RiskErrors.InvalidPolicy();
        policies[policyId].active = active;
        emit PolicyStatusChanged(policyId, active);
    }

    function setProgramApproved(bytes32 programId, bool approved) external onlyRole(RiskRoles.ADMIN_ROLE) {
        approvedPrograms[programId] = approved;
        emit ProgramApproved(programId, approved);
    }

    function setModelApproved(uint32 modelVersion, bool approved) external onlyRole(RiskRoles.ADMIN_ROLE) {
        approvedModels[modelVersion] = approved;
        emit ModelApproved(modelVersion, approved);
    }

    function pause() external onlyRole(RiskRoles.PAUSER_ROLE) {
        _pause();
    }

    function unpause() external onlyRole(RiskRoles.ADMIN_ROLE) {
        _unpause();
    }

    function requireActive(bytes32 policyId, uint32 modelVersion, bytes32 programId) external view {
        Policy memory policy = policies[policyId];
        if (!policy.active) revert RiskErrors.PolicyInactive();
        if (policy.modelVersion != modelVersion || policy.programId != programId) revert RiskErrors.InvalidPolicy();
    }
}
