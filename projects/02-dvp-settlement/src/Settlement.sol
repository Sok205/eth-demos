// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";

// Atomic delivery-vs-payment settlement.
//
// partyA delivers `amountA` of `tokenA` to partyB, and partyB delivers
// `amountB` of `tokenB` to partyA -- in a single transaction. Both parties
// must have approved this contract for their respective leg beforehand.
contract Settlement {
    
    event TradeProposed(uint256 indexed id, address indexed partyA, address indexed partyB);
    event TradeSettled(uint256 indexed id);
    event TradeCancelled(uint256 indexed id);

    enum State { None, Proposed, Settled, Cancelled }

    struct Trade {
        address partyA;   // proposer, delivers tokenA
        address partyB;   // named counterparty, delivers tokenB
        IERC20 tokenA;
        IERC20 tokenB;
        uint256 amountA;
        uint256 amountB;
        State state;
    }

    mapping(uint256 => Trade) public trades;
    uint256 public nextTradeId;

    function settle(
        IERC20 tokenA,
        IERC20 tokenB,
        address partyA,
        address partyB,
        uint256 amountA,
        uint256 amountB
    ) public {
        tokenA.transferFrom(partyA, partyB, amountA);
        tokenB.transferFrom(partyB, partyA, amountB);
    }

    function propose(
        IERC20 tokenA,
        IERC20 tokenB,
        address partyB,
        uint256 amountA,
        uint256 amountB
    ) external returns (uint256 tradeId) {
       Trade memory proposal = Trade({
            partyA: msg.sender,
            partyB: partyB,
            tokenA: tokenA,
            tokenB: tokenB,
            amountA: amountA,
            amountB: amountB,
            state: State.Proposed
        });
        trades[nextTradeId] = proposal;
        nextTradeId++;
        emit TradeProposed(nextTradeId - 1, msg.sender, partyB);
        return nextTradeId - 1;
    }

    function accept(uint256 tradeId) external {
        Trade storage trade = trades[tradeId];
        require(trade.state == State.Proposed, "trade not Proposed");
        require(msg.sender == trade.partyB, "not the counterparty");
        settle(trade.tokenA, trade.tokenB, trade.partyA, trade.partyB, trade.amountA, trade.amountB);
        trade.state = State.Settled;
        emit TradeSettled(tradeId);
    }

    function cancel(uint256 tradeId) external {
        Trade storage trade = trades[tradeId];
        require(trade.state == State.Proposed, "trade not Proposed");
        require(msg.sender == trade.partyA, "not the proposer");
            
        trade.state = State.Cancelled;
        emit TradeCancelled(tradeId);
    }
}
