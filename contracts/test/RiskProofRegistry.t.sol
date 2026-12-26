// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

import {Test} from "forge-std/Test.sol";
import {RiskProofRegistry} from "../src/RiskProofRegistry.sol";
import {RiskPolicyManager} from "../src/RiskPolicyManager.sol";
import {RiskProofVerifier} from "../src/RiskProofVerifier.sol";
import {ISP1Verifier} from "@sp1-contracts/ISP1Verifier.sol";

contract AcceptingVerifier is ISP1Verifier {
    function verifyProof(bytes32, bytes calldata, bytes calldata) external pure {}
}

contract RiskProofRegistryTest is Test {
    RiskProofRegistry internal registry;
    address internal admin = address(0xA11CE);
    address internal stranger = address(0xBEEF);

    function setUp() public {
        RiskPolicyManager policies = new RiskPolicyManager(admin);
        bytes32 programId = keccak256("risk-guest-v1");
        RiskProofVerifier riskVerifier =
            new RiskProofVerifier(address(new AcceptingVerifier()), bytes32(uint256(7)), programId, 31337, 1);
        registry = new RiskProofRegistry(admin, address(riskVerifier), address(policies));
    }

    function testUnauthorizedCannotPause() public {
        vm.prank(stranger);
        vm.expectRevert();
        registry.pause();
    }

    function testAdminCanPause() public {
        vm.prank(admin);
        registry.pause();
        vm.expectRevert();
        registry.register(hex"00", hex"01020304");
    }
}
