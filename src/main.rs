use std::{env, fmt, fs::File};

use actix_web::{
	App,
	HttpResponse,
	HttpServer,
	Responder,
	error::ResponseError,
	get,
	http::{StatusCode, header::ContentType},
	web,
};
use ringo::{Lord, RingFormat};
use ruma::{OwnedServerName, OwnedUserId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct ErrorResponse {
	error: String,
}

#[derive(Debug)]
struct ApiError {
	status: StatusCode,
	message: String,
}

impl ApiError {
	fn new(status: StatusCode, message: impl Into<String>) -> Self {
		Self { status, message: message.into() }
	}

	fn bad_request(message: impl Into<String>) -> Self {
		Self::new(StatusCode::BAD_REQUEST, message)
	}

	fn not_found(message: impl Into<String>) -> Self {
		Self::new(StatusCode::NOT_FOUND, message)
	}
}

impl fmt::Display for ApiError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(&self.message)
	}
}

impl ResponseError for ApiError {
	fn status_code(&self) -> StatusCode {
		self.status
	}

	fn error_response(&self) -> HttpResponse {
		HttpResponse::build(self.status)
			.content_type(ContentType::json())
			.json(ErrorResponse { error: self.message.clone() })
	}
}

#[derive(Deserialize)]
struct FormattedQuery {
	ring_format: RingFormat,
}

#[derive(Serialize)]
struct FormattedResponse {
	text: String,
}

#[get("/{ring_id}/{user_id}/format")]
async fn formatted(
	path: web::Path<(String, OwnedUserId)>,
	query: web::Query<FormattedQuery>,
	data: web::Data<Lord>,
) -> Result<impl Responder, ApiError> {
	let Some(ring) = data.0.get(&path.0) else {
		return Err(ApiError::not_found("lord does not have the ring!"));
	};

	if !ring.contains(&path.1) {
		return Err(ApiError::not_found("user is not in the ring!"));
	}

	let Some(text) = ring.format_for(&path.1, &path.0, query.ring_format)
	else {
		return Err(ApiError::not_found("user does not have neighbors!"));
	};

	Ok(HttpResponse::Ok().json(FormattedResponse { text }))
}

#[derive(Serialize)]
struct NeighborsResponse {
	neighbors: [OwnedUserId; 2],
	vias: [OwnedServerName; 3],
}

#[get("/{ring_id}/{user_id}/neighbors")]
async fn neighbors(
	path: web::Path<(String, OwnedUserId)>,
	data: web::Data<Lord>,
) -> Result<impl Responder, ApiError> {
	let Some(ring) = data.0.get(&path.0) else {
		return Err(ApiError::not_found("lord does not have the ring!"));
	};

	if !ring.contains(&path.1) {
		return Err(ApiError::not_found("user is not in the ring!"));
	}

	let Some(neighbors) = ring.neighbors_of(&path.1) else {
		return Err(ApiError::not_found("user does not have neighbors!"));
	};

	let Some(vias) = ring.choose_vias_for(&path.1) else {
		return Err(ApiError::not_found("cannot get distinct vias for user!"));
	};

	Ok(HttpResponse::Ok().json(NeighborsResponse { neighbors, vias }))
}

#[get("/{ring_id}/users")]
async fn get_users(
	path: web::Path<(String,)>,
	data: web::Data<Lord>,
) -> Result<impl Responder, ApiError> {
	let Some(ring) = data.0.get(&path.0) else {
		return Err(ApiError::not_found("lord does not have the ring!"));
	};

	Ok(HttpResponse::Ok().json(ring))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
	let bio_rings_file = File::options()
		.read(true)
		.write(true)
		.create(true)
		.truncate(false)
		.open(
			env::var("RINGO_RINGS_FILE")
				.unwrap_or_else(|_| "ringo.json".to_string()),
		)?;
	let bio_rings: Lord = serde_json::from_reader(bio_rings_file)?;

	let bind_addr = env::var("RINGO_BIND_ADDR")
		.unwrap_or_else(|_| "localhost".to_string());
	let bind_port = env::var("RINGO_BIND_PORT")
		.ok()
		.and_then(|v| v.parse().ok())
		.unwrap_or(8080);

	HttpServer::new(move || {
		App::new()
			.app_data(web::Data::new(bio_rings.clone()))
			.app_data(web::JsonConfig::default().error_handler(|err, _| {
				ApiError::bad_request(format!("invalid JSON: {err}")).into()
			}))
			.app_data(web::PathConfig::default().error_handler(|err, _| {
				ApiError::bad_request(format!(
					"invalid path parameters: {err}"
				))
				.into()
			}))
			.app_data(web::QueryConfig::default().error_handler(|err, _| {
				ApiError::bad_request(format!(
					"invalid query parameters: {err}"
				))
				.into()
			}))
			.service(formatted)
			.service(neighbors)
			.service(get_users)
			.default_service(web::route().to(|| async {
				ApiError::not_found("not found").error_response()
			}))
	})
	.bind((bind_addr, bind_port))?
	.run()
	.await
}
