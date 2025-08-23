import Nat "mo:base/Nat";
import Text "mo:base/Text";
import Array "mo:base/Array";
actor {
  var policies : [Text] = [];
  public func addPolicy(policy : Text) {
    policies := Array.append(policies, [policy]);
  };
  public query func getPolicies() : async [Text] {
    return policies;
  };
};
