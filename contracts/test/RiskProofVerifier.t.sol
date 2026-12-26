// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

import {Test} from "forge-std/Test.sol";
import {RiskProofVerifier} from "../src/RiskProofVerifier.sol";
import {ISP1Verifier} from "@sp1-contracts/ISP1Verifier.sol";
import {RiskErrors} from "../src/libraries/RiskErrors.sol";

contract RejectingVerifier is ISP1Verifier {
    function verifyProof(bytes32, bytes calldata, bytes calldata) external pure {
        revert("invalid proof");
    }
}

contract RiskProofVerifierTest is Test {
    RiskProofVerifier internal verifier;
    bytes32 internal programId = keccak256("risk-guest-v1");

    function setUp() public {
        verifier = new RiskProofVerifier(address(new RejectingVerifier()), bytes32(uint256(1)), programId, 31337, 1);
    }

    function testRejectsShortProof() public {
        vm.expectRevert(RiskErrors.MalformedPublicValues.selector);
        verifier.verifyRiskProof(hex"00", hex"00");
    }

    function testRejectsInvalidProofFromVerifier() public {
        vm.expectRevert(bytes("invalid proof"));
        verifier.verifyRiskProof(hex"00", hex"01020304");
    }

    function testZeroVerifierReverts() public {
        vm.expectRevert(RiskErrors.ZeroAddress.selector);
        new RiskProofVerifier(address(0), bytes32(uint256(1)), programId, 31337, 1);
    }
}
