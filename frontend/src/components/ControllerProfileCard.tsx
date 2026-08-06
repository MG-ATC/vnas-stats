import type { ActiveControllerProfileDto } from "@/bindings";

export function ControllerProfileCard(props: { profile: ActiveControllerProfileDto }) {
  return (
    <div class="flex flex-col gap-1">
      <div class="flex items-baseline justify-between gap-2">
        <span class="font-semibold">{props.profile.name}</span>
        <span class="text-xs text-muted-foreground">{props.profile.rating}</span>
      </div>
      <div class="text-xs text-muted-foreground">CID {props.profile.cid}</div>
      <p class="mt-1 text-sm">
        {props.profile.controllerInfo.trim().length > 0
          ? props.profile.controllerInfo
          : "No remarks"}
      </p>
    </div>
  );
}
