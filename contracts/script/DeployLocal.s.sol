// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

import {Script} from "forge-std/Script.sol";
import {console2} from "forge-std/console2.sol";
import {RiskPolicyManager} from "../src/RiskPolicyManager.sol";
import {RiskSnapshotRegistry} from "../src/RiskSnapshotRegistry.sol";
import {RiskProofRegistry} from "../src/RiskProofRegistry.sol";
import {RiskProofVerifier} from "../src/RiskProofVerifier.sol";

/// @notice Deploys application contracts against an already deployed SP1 verifier.
/// @dev Do not point this at mainnet from automation. Set VERIFIER, PROGRAM_VKEY, and ADMIN explicitly.
contract DeployLocal is Script {
    function run() external {
        address admin = vm.envAddress("ADMIN");
        address verifier = vm.envAddress("SP1_VERIFIER");
        bytes32 programVKey = vm.envBytes32("PROGRAM_VKEY");
        bytes32 programId = keccak256("risk-guest-v1");
        uint256 chainId = block.chainid;

        vm.startBroadcast();
        RiskPolicyManager policies = new RiskPolicyManager(admin);
        RiskSnapshotRegistry snapshots = new RiskSnapshotRegistry(admin);
        RiskProofVerifier riskVerifier = new RiskProofVerifier(verifier, programVKey, programId, chainId, 1);
        RiskProofRegistry registry = new RiskProofRegistry(admin, address(riskVerifier), address(policies));
        policies.setModelApproved(1, true);
        policies.setProgramApproved(programId, true);
        policies.registerPolicy(keccak256("policy-default-v1"), 1, 1e18, 8e17, programId);
        vm.stopBroadcast();

        console2.log("RiskPolicyManager", address(policies));
        console2.log("RiskSnapshotRegistry", address(snapshots));
        console2.log("RiskProofVerifier", address(riskVerifier));
        console2.log("RiskProofRegistry", address(registry));
    }
}
