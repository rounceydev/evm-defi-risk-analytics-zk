// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

import {AccessControl} from "@openzeppelin/contracts/access/AccessControl.sol";
import {EIP712} from "@openzeppelin/contracts/utils/cryptography/EIP712.sol";
import {ECDSA} from "@openzeppelin/contracts/utils/cryptography/ECDSA.sol";
import {RiskErrors} from "./libraries/RiskErrors.sol";
import {RiskRoles} from "./access/RiskRoles.sol";

/// @notice Registers attested snapshot commitments.
/// @dev An attestation is not a proof that the commitment matches a block state root.
contract RiskSnapshotRegistry is AccessControl, EIP712 {
    bytes32 private constant ATTESTATION_TYPEHASH = keccak256(
        "SnapshotAttestation(bytes32 portfolioCommitment,bytes32 priceCommitment,uint256 chainId,uint256 blockNumber,bytes32 blockHash,uint256 nonce,uint256 deadline)"
    );

    struct Snapshot {
        bytes32 portfolioCommitment;
        bytes32 priceCommitment;
        uint256 chainId;
        uint256 blockNumber;
        bytes32 blockHash;
        address attestor;
        uint8 authenticityMode;
    }

    mapping(bytes32 snapshotId => Snapshot) public snapshots;
    mapping(address attestor => mapping(uint256 nonce => bool)) public usedNonces;

    event SnapshotRegistered(bytes32 indexed snapshotId, address indexed attestor, uint8 authenticityMode);

    constructor(address admin) EIP712("RiskSnapshotRegistry", "1") {
        if (admin == address(0)) revert RiskErrors.ZeroAddress();
        _grantRole(DEFAULT_ADMIN_ROLE, admin);
        _grantRole(RiskRoles.ADMIN_ROLE, admin);
        _grantRole(RiskRoles.ATTESTOR_ROLE, admin);
    }

    function registerUserCommitment(
        bytes32 portfolioCommitment,
        bytes32 priceCommitment,
        uint256 chainId,
        uint256 blockNumber,
        bytes32 blockHash
    ) external returns (bytes32 snapshotId) {
        snapshotId = _store(portfolioCommitment, priceCommitment, chainId, blockNumber, blockHash, msg.sender, 1);
    }

    function registerAttestedSnapshot(
        bytes32 portfolioCommitment,
        bytes32 priceCommitment,
        uint256 chainId,
        uint256 blockNumber,
        bytes32 blockHash,
        uint256 nonce,
        uint256 deadline,
        bytes calldata signature
    ) external returns (bytes32 snapshotId) {
        if (block.timestamp > deadline) revert RiskErrors.AttestationExpired();
        bytes32 digest = _hashTypedDataV4(
            keccak256(
                abi.encode(
                    ATTESTATION_TYPEHASH,
                    portfolioCommitment,
                    priceCommitment,
                    chainId,
                    blockNumber,
                    blockHash,
                    nonce,
                    deadline
                )
            )
        );
        address signer = ECDSA.recover(digest, signature);
        if (!hasRole(RiskRoles.ATTESTOR_ROLE, signer)) revert RiskErrors.InvalidSignature();
        if (usedNonces[signer][nonce]) revert RiskErrors.NonceUsed();
        usedNonces[signer][nonce] = true;
        snapshotId = _store(portfolioCommitment, priceCommitment, chainId, blockNumber, blockHash, signer, 2);
    }

    function domainSeparator() external view returns (bytes32) {
        return _domainSeparatorV4();
    }

    function _store(
        bytes32 portfolioCommitment,
        bytes32 priceCommitment,
        uint256 chainId,
        uint256 blockNumber,
        bytes32 blockHash,
        address attestor,
        uint8 mode
    ) internal returns (bytes32 snapshotId) {
        snapshotId = keccak256(abi.encode(portfolioCommitment, priceCommitment, chainId, blockNumber, blockHash, mode));
        snapshots[snapshotId] = Snapshot({
            portfolioCommitment: portfolioCommitment,
            priceCommitment: priceCommitment,
            chainId: chainId,
            blockNumber: blockNumber,
            blockHash: blockHash,
            attestor: attestor,
            authenticityMode: mode
        });
        emit SnapshotRegistered(snapshotId, attestor, mode);
    }
}
