// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

import {Test} from "forge-std/Test.sol";
import {RiskPolicyManager} from "../src/RiskPolicyManager.sol";
import {RiskRoles} from "../src/access/RiskRoles.sol";
import {RiskErrors} from "../src/libraries/RiskErrors.sol";

contract RiskPolicyManagerTest is Test {
    RiskPolicyManager internal manager;
    address internal admin = address(0xA11CE);
    address internal stranger = address(0xBEEF);

    function setUp() public {
        manager = new RiskPolicyManager(admin);
    }

    function testUnauthorizedCannotApproveModel() public {
        vm.prank(stranger);
        vm.expectRevert();
        manager.setModelApproved(1, true);
    }

    function testRegisterPolicy() public {
        bytes32 programId = keccak256("risk-guest-v1");
        bytes32 policyId = keccak256("policy-default-v1");
        vm.startPrank(admin);
        manager.setModelApproved(1, true);
        manager.setProgramApproved(programId, true);
        manager.registerPolicy(policyId, 1, 1e18, 8e17, programId);
        vm.stopPrank();
        (uint32 model,,, bytes32 storedProgram, bool active) = manager.policies(policyId);
        assertEq(model, 1);
        assertEq(storedProgram, programId);
        assertTrue(active);
    }

    function testPauseBlocksRegistration() public {
        bytes32 programId = keccak256("risk-guest-v1");
        vm.startPrank(admin);
        manager.setModelApproved(1, true);
        manager.setProgramApproved(programId, true);
        manager.pause();
        vm.expectRevert();
        manager.registerPolicy(keccak256("x"), 1, 1, 1, programId);
        vm.stopPrank();
    }

    function testFuzzThresholds(uint256 minHealth, uint256 maxLtv) public {
        bytes32 programId = keccak256("risk-guest-v1");
        vm.startPrank(admin);
        manager.setModelApproved(1, true);
        manager.setProgramApproved(programId, true);
        manager.registerPolicy(bytes32(uint256(1)), 1, minHealth, maxLtv, programId);
        vm.stopPrank();
        (uint32 model, uint256 storedMin, uint256 storedMax,,) = manager.policies(bytes32(uint256(1)));
        assertEq(model, 1);
        assertEq(storedMin, minHealth);
        assertEq(storedMax, maxLtv);
    }
}
