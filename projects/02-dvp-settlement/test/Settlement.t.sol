// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import {Test} from "forge-std/Test.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {PermissionedToken} from "@shared/PermissionedToken.sol";
import {Settlement} from "../src/Settlement.sol";

// Spec for an atomic delivery-vs-payment swap of two permissioned tokens.
// This test is the definition of done -- implement Settlement.settle until green.
contract SettlementTest is Test {
    PermissionedToken cash;   // leg A: partyA delivers this
    PermissionedToken asset;  // leg B: partyB delivers this
    Settlement settlement;

    address partyA = address(0xA11CE);
    address partyB = address(0xB0B);

    uint256 constant AMOUNT_A = 1000e18;
    uint256 constant AMOUNT_B = 5e18;

    function setUp() public {
        cash = new PermissionedToken("Cash", "CASH");
        asset = new PermissionedToken("Asset", "ASST");
        settlement = new Settlement();

        // Both parties are allowed to hold both tokens.
        cash.addToAllowlist(partyA);
        cash.addToAllowlist(partyB);
        asset.addToAllowlist(partyA);
        asset.addToAllowlist(partyB);

        // Endow each party with the leg it owes.
        cash.mint(partyA, AMOUNT_A);
        asset.mint(partyB, AMOUNT_B);

        // Each party authorises the settlement contract to pull its leg.
        vm.prank(partyA);
        cash.approve(address(settlement), AMOUNT_A);
        vm.prank(partyB);
        asset.approve(address(settlement), AMOUNT_B);
    }

    function test_AtomicSwap_Succeeds() public {
        settlement.settle(cash, asset, partyA, partyB, AMOUNT_A, AMOUNT_B);

        assertEq(cash.balanceOf(partyB), AMOUNT_A, "partyB should receive the cash leg");
        assertEq(cash.balanceOf(partyA), 0, "partyA delivered all cash");
        assertEq(asset.balanceOf(partyA), AMOUNT_B, "partyA should receive the asset leg");
        assertEq(asset.balanceOf(partyB), 0, "partyB delivered all asset");
    }

    // If the second leg cannot complete, the first leg must roll back too.
    function test_OneLegFails_RevertsBoth() public {
        // partyB no longer has enough asset to deliver (transferred it away).
        vm.prank(partyB);
        asset.transfer(partyA, AMOUNT_B);

        vm.expectRevert();
        settlement.settle(cash, asset, partyA, partyB, AMOUNT_A, AMOUNT_B);

        // Leg A must not have persisted.
        assertEq(cash.balanceOf(partyA), AMOUNT_A, "cash leg should have rolled back");
        assertEq(cash.balanceOf(partyB), 0, "partyB should not have received cash");
    }

    // Settlement to a non-allowlisted party is blocked by the token itself.
    function test_SettleToNonAllowlistedParty_Reverts() public {
        cash.removeFromAllowlist(partyB);

        vm.expectRevert();
        settlement.settle(cash, asset, partyA, partyB, AMOUNT_A, AMOUNT_B);

        assertEq(cash.balanceOf(partyA), AMOUNT_A, "nothing should move");
        assertEq(asset.balanceOf(partyB), AMOUNT_B, "nothing should move");
    }

    // Without a sufficient allowance, the pull fails.
    function test_InsufficientAllowance_Reverts() public {
        vm.prank(partyA);
        cash.approve(address(settlement), AMOUNT_A - 1);

        vm.expectRevert();
        settlement.settle(cash, asset, partyA, partyB, AMOUNT_A, AMOUNT_B);
    }
}
