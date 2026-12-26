// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

import {Test} from "forge-std/Test.sol";
import {RiskSnapshotRegistry} from "../src/RiskSnapshotRegistry.sol";

contract RiskSnapshotRegistryTest is Test {
    RiskSnapshotRegistry internal registry;
    uint256 internal attestorKey = 0xA11CE;
    address internal attestor;

    function setUp() public {
        attestor = vm.addr(attestorKey);
        registry = new RiskSnapshotRegistry(attestor);
    }

    function testUserCommitmentIsModeOne() public {
        bytes32 id =
            registry.registerUserCommitment(bytes32(uint256(1)), bytes32(uint256(2)), 31337, 10, bytes32(uint256(3)));
        (,,,,, address stored, uint8 mode) = registry.snapshots(id);
        assertEq(stored, address(this));
        assertEq(mode, 1);
    }

    function testAttestedSnapshot() public {
        bytes32 portfolio = bytes32(uint256(11));
        bytes32 price = bytes32(uint256(12));
        uint256 chainId = 31337;
        uint256 blockNumber = 20;
        bytes32 blockHash = bytes32(uint256(13));
        uint256 nonce = 1;
        uint256 deadline = block.timestamp + 1 days;
        bytes32 typehash = keccak256(
            "SnapshotAttestation(bytes32 portfolioCommitment,bytes32 priceCommitment,uint256 chainId,uint256 blockNumber,bytes32 blockHash,uint256 nonce,uint256 deadline)"
        );
        bytes32 structHash =
            keccak256(abi.encode(typehash, portfolio, price, chainId, blockNumber, blockHash, nonce, deadline));
        bytes32 digest = keccak256(abi.encodePacked("\x19\x01", registry.domainSeparator(), structHash));
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(attestorKey, digest);
        bytes memory signature = abi.encodePacked(r, s, v);
        bytes32 id = registry.registerAttestedSnapshot(
            portfolio, price, chainId, blockNumber, blockHash, nonce, deadline, signature
        );
        (,,,,,, uint8 mode) = registry.snapshots(id);
        assertEq(mode, 2);
    }

    function testReplayNonceFails() public {
        bytes32 portfolio = bytes32(uint256(11));
        bytes32 price = bytes32(uint256(12));
        uint256 nonce = 7;
        uint256 deadline = block.timestamp + 1 days;
        bytes32 typehash = keccak256(
            "SnapshotAttestation(bytes32 portfolioCommitment,bytes32 priceCommitment,uint256 chainId,uint256 blockNumber,bytes32 blockHash,uint256 nonce,uint256 deadline)"
        );
        bytes32 structHash = keccak256(
            abi.encode(typehash, portfolio, price, uint256(1), uint256(1), bytes32(uint256(1)), nonce, deadline)
        );
        bytes32 digest = keccak256(abi.encodePacked("\x19\x01", registry.domainSeparator(), structHash));
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(attestorKey, digest);
        bytes memory signature = abi.encodePacked(r, s, v);
        registry.registerAttestedSnapshot(portfolio, price, 1, 1, bytes32(uint256(1)), nonce, deadline, signature);
        vm.expectRevert();
        registry.registerAttestedSnapshot(portfolio, price, 1, 1, bytes32(uint256(1)), nonce, deadline, signature);
    }
}
