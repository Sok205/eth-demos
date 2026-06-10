// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import {Test} from "forge-std/Test.sol";
import {PermissionedToken} from "@shared/PermissionedToken.sol";
import {Settlement} from "../src/Settlement.sol";

// Spec for the lifecycle events. Add the three events to Settlement and emit
// them from propose / accept / cancel until this suite is green.
contract TradeEventsTest is Test {
    PermissionedToken cash;
    PermissionedToken asset;
    Settlement settlement;

    address partyA = address(0xA11CE);
    address partyB = address(0xB0B);

    uint256 constant AMOUNT_A = 1000e18;
    uint256 constant AMOUNT_B = 5e18;

    // The events the contract is expected to emit, with these EXACT signatures.
    // Declared here so the test compiles before you add them to Settlement --
    // expectEmit matches by topic/data, not by where the event is declared.
    event TradeProposed(uint256 indexed tradeId, address indexed partyA, address indexed partyB);
    event TradeSettled(uint256 indexed tradeId);
    event TradeCancelled(uint256 indexed tradeId);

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

        vm.prank(partyA);
        cash.approve(address(settlement), AMOUNT_A);
        vm.prank(partyB);
        asset.approve(address(settlement), AMOUNT_B);
    }

    function test_ProposeEmitsTradeProposed() public {
        // Check all three indexed topics; first trade id is 0.
        vm.expectEmit(true, true, true, false);
        emit TradeProposed(0, partyA, partyB);

        vm.prank(partyA);
        settlement.propose(cash, asset, partyB, AMOUNT_A, AMOUNT_B);
    }

    function test_AcceptEmitsTradeSettled() public {
        vm.prank(partyA);
        uint256 id = settlement.propose(cash, asset, partyB, AMOUNT_A, AMOUNT_B);

        vm.expectEmit(true, false, false, false);
        emit TradeSettled(id);

        vm.prank(partyB);
        settlement.accept(id);
    }

    function test_CancelEmitsTradeCancelled() public {
        vm.prank(partyA);
        uint256 id = settlement.propose(cash, asset, partyB, AMOUNT_A, AMOUNT_B);

        vm.expectEmit(true, false, false, false);
        emit TradeCancelled(id);

        vm.prank(partyA);
        settlement.cancel(id);
    }
}
