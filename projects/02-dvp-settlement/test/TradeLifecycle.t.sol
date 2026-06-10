// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import {Test} from "forge-std/Test.sol";
import {PermissionedToken} from "@shared/PermissionedToken.sol";
import {Settlement} from "../src/Settlement.sol";

// Spec for the propose / accept / cancel lifecycle.
// Implement propose, accept, and cancel until this suite is green.
contract TradeLifecycleTest is Test {
    PermissionedToken cash;   // partyA (proposer) delivers this
    PermissionedToken asset;  // partyB (counterparty) delivers this
    Settlement settlement;

    address partyA   = address(0xA11CE);  // proposer
    address partyB   = address(0xB0B);    // counterparty
    address mallory  = address(0xBAD);    // uninvolved third party

    uint256 constant AMOUNT_A = 1000e18;
    uint256 constant AMOUNT_B = 5e18;

    function setUp() public {
        cash = new PermissionedToken("Cash", "CASH");
        asset = new PermissionedToken("Asset", "ASST");
        settlement = new Settlement();

        cash.addToAllowlist(partyA);
        cash.addToAllowlist(partyB);
        asset.addToAllowlist(partyA);
        asset.addToAllowlist(partyB);

        cash.mint(partyA, AMOUNT_A);
        asset.mint(partyB, AMOUNT_B);

        // Both grant the settlement contract their leg up front.
        vm.prank(partyA);
        cash.approve(address(settlement), AMOUNT_A);
        vm.prank(partyB);
        asset.approve(address(settlement), AMOUNT_B);
    }

    function _propose() internal returns (uint256 id) {
        vm.prank(partyA);
        id = settlement.propose(cash, asset, partyB, AMOUNT_A, AMOUNT_B);
    }

    function test_Propose_StoresTrade() public {
        uint256 id = _propose();

        (address pA, address pB,,, uint256 aA, uint256 aB, Settlement.State st) =
            settlement.trades(id);

        assertEq(pA, partyA, "proposer recorded");
        assertEq(pB, partyB, "counterparty recorded");
        assertEq(aA, AMOUNT_A, "leg A amount");
        assertEq(aB, AMOUNT_B, "leg B amount");
        assertEq(uint256(st), uint256(Settlement.State.Proposed), "starts Proposed");
        assertEq(settlement.nextTradeId(), id + 1, "id counter advanced");
    }

    function test_Accept_SettlesAtomically() public {
        uint256 id = _propose();

        vm.prank(partyB);
        settlement.accept(id);

        assertEq(cash.balanceOf(partyB), AMOUNT_A, "partyB received cash");
        assertEq(cash.balanceOf(partyA), 0, "partyA delivered cash");
        assertEq(asset.balanceOf(partyA), AMOUNT_B, "partyA received asset");
        assertEq(asset.balanceOf(partyB), 0, "partyB delivered asset");

        (,,,,,, Settlement.State st) = settlement.trades(id);
        assertEq(uint256(st), uint256(Settlement.State.Settled), "now Settled");
    }

    function test_OnlyCounterpartyCanAccept() public {
        uint256 id = _propose();

        vm.prank(mallory);
        vm.expectRevert();
        settlement.accept(id);
    }

    function test_Cancel_ByProposer_BlocksAccept() public {
        uint256 id = _propose();

        vm.prank(partyA);
        settlement.cancel(id);

        (,,,,,, Settlement.State st) = settlement.trades(id);
        assertEq(uint256(st), uint256(Settlement.State.Cancelled), "now Cancelled");

        // A cancelled trade can no longer be accepted.
        vm.prank(partyB);
        vm.expectRevert();
        settlement.accept(id);
    }

    function test_OnlyProposerCanCancel() public {
        uint256 id = _propose();

        vm.prank(partyB);
        vm.expectRevert();
        settlement.cancel(id);
    }

    function test_CannotAcceptTwice() public {
        uint256 id = _propose();

        vm.prank(partyB);
        settlement.accept(id);

        vm.prank(partyB);
        vm.expectRevert();
        settlement.accept(id);
    }
}
