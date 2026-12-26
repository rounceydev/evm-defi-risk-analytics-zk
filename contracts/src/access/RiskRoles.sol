// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

library RiskRoles {
    bytes32 internal constant ADMIN_ROLE = keccak256("ADMIN_ROLE");
    bytes32 internal constant POLICY_MANAGER_ROLE = keccak256("POLICY_MANAGER_ROLE");
    bytes32 internal constant ATTESTOR_ROLE = keccak256("ATTESTOR_ROLE");
    bytes32 internal constant PAUSER_ROLE = keccak256("PAUSER_ROLE");
}
