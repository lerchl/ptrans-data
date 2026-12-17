use chrono::{DateTime, Utc};
use csv::ReaderBuilder;
use itertools::Itertools;
use reqwest::Client;

use crate::{
    dtos::internal::{DepartureDto, RemarkDto, RemarkKind, TripDto},
    models::{
        internal::{Dio, Lio, Station},
        wl::{
            Departure, Line, MonitorData, MonitorResponse, StationCsvRow, TrafficInfoData,
            TrafficInfoResponse,
        },
    },
};

pub async fn get_stations() -> Result<Vec<Station>, Box<dyn std::error::Error>> {
    let resp = Client::new()
        .get("https://www.wienerlinien.at/ogd_realtime/doku/ogd/wienerlinien-ogd-haltestellen.csv")
        .send()
        .await?
        .text()
        .await?;

    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .delimiter(b';')
        .from_reader(resp.as_bytes());

    let mut rows = Vec::new();
    for result in rdr.deserialize() {
        let row: StationCsvRow = result?;
        rows.push(Station {
            id: row.diva,
            name: row.platform_text,
            provider: "Wiener Linien".to_string(),
        });
    }

    Ok(rows)
}

pub async fn fetch_trips_for_dios(dios: &Vec<&Dio>) -> Vec<TripDto> {
    let divas = dios
        .iter()
        .map(|l| l.provider_id.clone())
        .unique()
        .collect::<Vec<String>>()
        .join(",");

    let url = format!(
        "https://www.wienerlinien.at/ogd_realtime/monitor?diva={}",
        divas
    );

    let monitor_response = match Client::new().get(url).send().await {
        Ok(response) => response
            .json::<MonitorResponse>()
            .await
            .unwrap_or_else(|_| MonitorResponse {
                data: MonitorData { monitors: vec![] },
            }),
        Err(_) => MonitorResponse {
            data: MonitorData { monitors: vec![] },
        },
    };

    let lines = monitor_response
        .data
        .monitors
        .iter()
        .filter_map(|m| m.lines.first())
        .collect::<Vec<&Line>>();

    dios.iter()
        .map(|dio| (*dio, find_line_matching_dio(&lines, dio)))
        .map(|pair| dio_line_pair_to_trip_dto(&pair))
        .collect::<Vec<TripDto>>()
}

fn find_line_matching_dio<'a>(lines: &'a Vec<&Line>, dio: &'a Dio) -> Option<&'a Line> {
    lines
        .iter()
        .filter(|line| {
            line.name
                .trim()
                .to_lowercase()
                .contains(&dio.line.to_lowercase())
                && line
                    .towards
                    .trim()
                    .to_lowercase()
                    .contains(&dio.direction.to_lowercase())
        })
        .next()
        .map(|line| *line)
}

fn dio_line_pair_to_trip_dto(pair: &(&Dio, Option<&Line>)) -> TripDto {
    let (dio, line) = pair;

    TripDto {
        line: dio.line.clone(),
        direction: dio.direction.clone(),
        departures: line.map_or(vec![], |l| {
            l.departures
                .departure
                .iter()
                .map(|d| line_departure_to_departure_dto(d))
                .collect::<Vec<DepartureDto>>()
        }),
    }
}

fn line_departure_to_departure_dto(d: &Departure) -> DepartureDto {
    let real_time = d
        .clone()
        .vehicle
        .map(|v| v.realtime_supported)
        .unwrap_or(false);

    let late = if !real_time {
        false
    } else {
        d.clone()
            .departure_time
            .time_real
            .map(|tr| {
                let time_real = tr.parse::<DateTime<Utc>>().unwrap();
                let time_planned = d
                    .departure_time
                    .time_planned
                    .parse::<DateTime<Utc>>()
                    .unwrap();

                time_real > time_planned
            })
            .unwrap_or(false)
    };

    DepartureDto {
        direction: d.clone().vehicle.map(|v| v.towards.trim().to_string()),
        countdown: d.departure_time.countdown,
        real_time: real_time,
        late: late,
        traffic_jam: d.clone().vehicle.map(|v| v.traffic_jam).unwrap_or(false),
    }
}

pub async fn fetch_traffic_info(dios: &Vec<&Dio>, lios: &Vec<&Lio>) -> Vec<RemarkDto> {
    let lios_line_names = lios.iter().map(|l| l.line.clone());
    let dios_line_names = dios.iter().map(|d| d.line.clone()).unique();

    let lines = lios_line_names
        .chain(dios_line_names)
        .collect::<Vec<String>>()
        .join(",");

    let url = format!(
        "https://www.wienerlinien.at/ogd_realtime/trafficInfoList?relatedLine={}",
        lines
    );

    let traffic_info_response = match Client::new().get(url).send().await {
        Ok(response) => response
            .json::<TrafficInfoResponse>()
            .await
            .unwrap_or_else(|_| TrafficInfoResponse {
                data: TrafficInfoData {
                    traffic_infos: vec![],
                },
            }),
        Err(_) => TrafficInfoResponse {
            data: TrafficInfoData {
                traffic_infos: vec![],
            },
        },
    };

    traffic_info_response
        .data
        .traffic_infos
        .iter()
        .filter(|ti| ti.category_id > 1)
        .map(|ti| RemarkDto {
            lines: ti.related_lines.clone(),
            kind: if ti.category_id == 2 {
                RemarkKind::DisruptionShort
            } else {
                RemarkKind::DisruptionLong
            },
            title: Some(
                ti.title
                    .chars()
                    .map(|c| if c.is_control() { ' ' } else { c })
                    .collect::<String>(),
            ),
        })
        .unique()
        .collect::<Vec<RemarkDto>>()
}
