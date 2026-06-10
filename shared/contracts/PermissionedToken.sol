// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import '@openzeppelin/contracts/token/ERC20/ERC20.sol';
import '@openzeppelin/contracts/access/Ownable.sol';

contract PermissionedToken is ERC20, Ownable{

    constructor(string memory name, string memory symbol) ERC20(name , symbol) Ownable(msg.sender) {}
    
    mapping(address => bool) public permissionedAddress;
    
    function addToAllowlist(address _address) public onlyOwner {
        permissionedAddress[_address] = true;
    }

    function removeFromAllowlist(address _address) public onlyOwner {
        permissionedAddress[_address] = false;
    }

    function mint(address _to, uint256 _amount) public onlyOwner {
        _mint(_to, _amount);   
    }

    function _update(address _from, address _to, uint256 _amount) internal virtual override {
        super._update(_from, _to, _amount);
        if (_to != address(0)) {
            require(permissionedAddress[_to], "ERC20: transfer to non-permissioned address");
        }
    }
}
