// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import {Test} from "forge-std/Test.sol";
import {PermissionedToken} from "@shared/PermissionedToken.sol";

contract PermissionedTokenTest is Test {
    PermissionedToken token;
    address owner   = address(this);
    address alice   = address(0xA11CE);
    address bob     = address(0xB0B);
    address mallory = address(0x404); // never allowlisted

    function setUp() public {
        token = new PermissionedToken("UBS Money Market", "uMINT");
        token.addToAllowlist(alice);
        token.addToAllowlist(bob);
        token.mint(alice, 1_000e18);
    }

    // allowed -> allowed succeeds
    function test_AllowedToAllowed_Succeeds() public {
        vm.prank(alice);
        token.transfer(bob, 100e18);
        assertEq(token.balanceOf(bob), 100e18);
        assertEq(token.balanceOf(alice), 900e18);
    }

    // allowed -> blocked reverts (proves the gate sits on a shared path)
    function test_AllowedToBlocked_Reverts() public {
        vm.prank(alice);
        vm.expectRevert();
        token.transfer(mallory, 100e18);
    }

    // transferFrom must ALSO be gated (the reason the check belongs in _update, not transfer)
    function test_TransferFromToBlocked_Reverts() public {
        vm.prank(alice);
        token.approve(bob, 100e18);
        vm.prank(bob);
        vm.expectRevert();
        token.transferFrom(alice, mallory, 100e18);
    }

    // mint to a non-allowlisted address reverts
    function test_MintToNonAllowlisted_Reverts() public {
        vm.expectRevert();
        token.mint(mallory, 1e18);
    }

    // only owner can change the allowlist
    function test_NonOwnerCannotAllowlist_Reverts() public {
        vm.prank(alice);
        vm.expectRevert();
        token.addToAllowlist(mallory);
    }

    // supply is conserved across a legal transfer (sum-of-balances sanity)
    function test_SupplyConservedAcrossTransfer() public {
        vm.prank(alice);
        token.transfer(bob, 250e18);
        assertEq(token.totalSupply(), token.balanceOf(alice) + token.balanceOf(bob));
    }
}
