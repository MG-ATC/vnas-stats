use crate::state::{DatafeedCache, HttpClients};
use crate::v1::error::ApiError;
use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use shared::vnas::datafeed::{DatafeedRoot, UserRating, parse_callsign};
use std::collections::HashSet;

#[derive(Deserialize)]
pub struct ActiveControllersParams {
    callsigns: String,
}

#[derive(Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ActiveControllerProfileDto {
    pub callsign: String,
    pub cid: String,
    pub name: String,
    pub rating: UserRating,
    pub controller_info: String,
}

fn parse_requested_callsigns(raw: &str) -> HashSet<String> {
    raw.split(',')
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty())
        .collect()
}

fn filter_active_controllers(
    feed: &DatafeedRoot,
    requested: &HashSet<String>,
) -> Vec<ActiveControllerProfileDto> {
    feed.controllers
        .iter()
        .filter_map(|c| {
            // Mirrors datafeed_processor's parse_callsign: group by prefix+suffix only,
            // ignoring any sector infix (e.g. "MSP_21_CTR" groups under "MSP_CTR"), since
            // that's the same grouping the leaderboard's callsigns are keyed by.
            let (prefix, _infix, suffix) = parse_callsign(&c.vatsim_data.callsign).ok()?;
            let callsign = format!("{prefix}_{suffix}");
            requested.contains(&callsign.to_uppercase()).then_some((c, callsign))
        })
        .map(|(c, callsign)| ActiveControllerProfileDto {
            callsign,
            cid: c.vatsim_data.cid.clone(),
            name: c.vatsim_data.real_name.clone(),
            rating: c.vatsim_data.user_rating,
            controller_info: c.vatsim_data.controller_info.clone(),
        })
        .collect()
}

/// On success, returns a [`axum::response::Response`] with [`StatusCode::OK`] and a JSON array of [`ActiveControllerProfileDto`]
pub async fn get_active_controllers(
    State(http_clients): State<HttpClients>,
    State(cache): State<DatafeedCache>,
    Query(params): Query<ActiveControllersParams>,
) -> Result<impl IntoResponse, ApiError> {
    let requested = parse_requested_callsigns(&params.callsigns);
    let feed = cache.get_or_fetch(&http_clients.standard).await?;
    let profiles = filter_active_controllers(&feed, &requested);

    Ok((StatusCode::OK, Json(profiles)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use shared::vnas::datafeed::{Controller, Role, VatsimData, VatsimFacilityType};

    fn make_controller(callsign: &str, cid: &str, name: &str) -> Controller {
        Controller {
            artcc_id: "ZZZ".to_string(),
            primary_facility_id: "ZZZ".to_string(),
            primary_position_id: "ZZZ_CTR".to_string(),
            role: Role::Controller,
            positions: vec![],
            is_active: true,
            is_observer: false,
            login_time: Utc.with_ymd_and_hms(2026, 8, 5, 0, 0, 0).unwrap(),
            vatsim_data: VatsimData {
                cid: cid.to_string(),
                real_name: name.to_string(),
                controller_info: "Working practical".to_string(),
                user_rating: UserRating::Controller3,
                requested_rating: UserRating::Controller3,
                callsign: callsign.to_string(),
                facility_type: VatsimFacilityType::Center,
                primary_frequency: 133700,
            },
        }
    }

    #[test]
    fn filters_to_only_requested_callsigns() {
        let feed = DatafeedRoot {
            updated_at: Utc.with_ymd_and_hms(2026, 8, 5, 0, 0, 0).unwrap(),
            controllers: vec![
                make_controller("PHX_TWR", "123456", "Alex Example"),
                make_controller("PHX_GND", "234567", "Sam Sample"),
            ],
        };
        let requested = parse_requested_callsigns("PHX_TWR");

        let result = filter_active_controllers(&feed, &requested);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].callsign, "PHX_TWR");
        assert_eq!(result[0].cid, "123456");
        assert_eq!(result[0].name, "Alex Example");
        assert_eq!(result[0].controller_info, "Working practical");
    }

    #[test]
    fn omits_callsigns_with_no_live_match() {
        let feed = DatafeedRoot {
            updated_at: Utc.with_ymd_and_hms(2026, 8, 5, 0, 0, 0).unwrap(),
            controllers: vec![make_controller("PHX_TWR", "123456", "Alex Example")],
        };
        let requested = parse_requested_callsigns("PHX_TWR,PHX_GND");

        let result = filter_active_controllers(&feed, &requested);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].callsign, "PHX_TWR");
    }

    #[test]
    fn matches_sector_qualified_callsigns_by_prefix_and_suffix() {
        let feed = DatafeedRoot {
            updated_at: Utc.with_ymd_and_hms(2026, 8, 5, 0, 0, 0).unwrap(),
            controllers: vec![make_controller("MSP_21_CTR", "123456", "Alex Example")],
        };
        let requested = parse_requested_callsigns("MSP_CTR");

        let result = filter_active_controllers(&feed, &requested);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].callsign, "MSP_CTR");
    }

    #[test]
    fn skips_callsigns_that_do_not_parse_into_prefix_and_suffix() {
        let feed = DatafeedRoot {
            updated_at: Utc.with_ymd_and_hms(2026, 8, 5, 0, 0, 0).unwrap(),
            controllers: vec![make_controller("TOWER", "123456", "Alex Example")],
        };
        let requested = parse_requested_callsigns("TOWER");

        let result = filter_active_controllers(&feed, &requested);

        assert_eq!(result.len(), 0);
    }

    #[test]
    fn matches_case_insensitively() {
        let feed = DatafeedRoot {
            updated_at: Utc.with_ymd_and_hms(2026, 8, 5, 0, 0, 0).unwrap(),
            controllers: vec![make_controller("phx_twr", "123456", "Alex Example")],
        };
        let requested = parse_requested_callsigns("PHX_TWR");

        let result = filter_active_controllers(&feed, &requested);

        assert_eq!(result.len(), 1);
    }
}
