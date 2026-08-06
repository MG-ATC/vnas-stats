import { describe, expect, it } from "vitest";
import { buildActiveControllerLookup } from "./active-controllers";
import type { ActiveControllerProfileDto } from "@/bindings";

const profile = (callsign: string): ActiveControllerProfileDto => ({
  callsign,
  cid: "123456",
  name: "Alex Example",
  rating: "Controller3",
  controllerInfo: "Working practical",
});

describe("buildActiveControllerLookup", () => {
  it("keys profiles by uppercased callsign", () => {
    const lookup = buildActiveControllerLookup([profile("phx_twr")]);
    expect(lookup["PHX_TWR"]).toEqual(profile("phx_twr"));
  });

  it("returns an empty object for an empty list", () => {
    expect(buildActiveControllerLookup([])).toEqual({});
  });
});
