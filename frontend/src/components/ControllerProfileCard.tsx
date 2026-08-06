import type { ActiveControllerProfileDto, UserRating } from "@/bindings";

const RATING_LABELS: Record<UserRating, string> = {
  Observer: "OBS",
  Student1: "S1",
  Student2: "S2",
  Student3: "S3",
  Controller1: "C1",
  Controller2: "C2",
  Controller3: "C3",
  Instructor1: "I1",
  Instructor2: "I2",
  Instructor3: "I3",
  Supervisor: "SUP",
  Administrator: "ADM",
};

export function ControllerProfileCard(props: { profile: ActiveControllerProfileDto }) {
  return (
    <div class="flex flex-col gap-1">
      <div class="flex items-baseline justify-between gap-2">
        <span class="font-semibold">{props.profile.name}</span>
        <span class="text-xs text-muted-foreground">
          {RATING_LABELS[props.profile.rating]}
        </span>
      </div>
      <div class="text-xs text-muted-foreground">CID {props.profile.cid}</div>
      <p class="mt-1 text-sm whitespace-pre-line">
        {props.profile.controllerInfo.trim().length > 0
          ? props.profile.controllerInfo
          : "No remarks"}
      </p>
    </div>
  );
}
