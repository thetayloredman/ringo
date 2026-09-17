use std::collections::HashMap;

use ruma::{OwnedRoomId, OwnedServerName, OwnedUserId, UserId};
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RingFormat {
	HTML,
	#[serde(alias = "md")]
	Markdown,
	#[serde(alias = "text", alias = "txt")]
	Plaintext,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Lord(pub HashMap<String, Ring>);

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Ring {
	users: Vec<OwnedUserId>,
	room_id: OwnedRoomId,
}

impl Ring {
	pub fn new(users: Vec<OwnedUserId>, room_id: OwnedRoomId) -> Self {
		Ring { users, room_id }
	}

	pub fn contains(&self, user: &OwnedUserId) -> bool {
		self.users.contains(user)
	}

	pub fn position_of(&self, user: &UserId) -> Option<usize> {
		self.users.iter().position(|ring_user| ring_user == user)
	}

	pub fn neighbors_of(&self, user: &UserId) -> Option<[OwnedUserId; 2]> {
		let idx = self.position_of(user)?;
		Some([
			self.users[(idx + self.users.len() - 1) % self.users.len()]
				.clone(),
			self.users[(idx + 1) % self.users.len()].clone(),
		])
	}

	pub fn choose_vias_for(
		&self,
		user: &UserId,
	) -> Option<[OwnedServerName; 3]> {
		let idx = self.position_of(user)?;
		let len = self.users.len();

		let mut vias = Vec::with_capacity(3);

		let mut add_via = |user: &UserId| {
			let server = user.server_name().to_owned();

			if !vias.contains(&server) {
				vias.push(server);
			}

			vias.len() == 3
		};

		add_via(&self.users[idx]);

		for distance in 1..len {
			if add_via(&self.users[(idx + len - distance) % len])
				|| add_via(&self.users[(idx + distance) % len])
			{
				return vias.try_into().ok();
			}
		}

		None
	}

	pub fn format_for(
		&self,
		user: &UserId,
		name: &str,
		ring_format: RingFormat,
	) -> Option<String> {
		let neighbors = self.neighbors_of(user)?;

		let uris =
			(neighbors[0].matrix_uri(false), neighbors[1].matrix_uri(false));
		let vias = self.choose_vias_for(user)?;
		let room_uri = self.room_id.matrix_uri_via(vias.clone(), false);

		Some(match ring_format {
			RingFormat::HTML => format!(
				"<a href=\"{0}\">←</a> <a href=\"{room_uri}\">{1}</a> <a href=\"{2}\">→</a>",
				uris.0, name, uris.1
			),
			RingFormat::Markdown => format!(
				"[←]({0}) [{1}]({room_uri}) [→]({2})",
				uris.0, name, uris.1
			),
			RingFormat::Plaintext => format!(
				"{} ← {} ({}) → {}",
				neighbors[0],
				name,
				self.room_id.matrix_to_uri_via(vias),
				neighbors[1],
			),
		})
	}
}
