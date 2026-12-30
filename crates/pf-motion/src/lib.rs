//! Movimento humanoide. Converte mocap (BVH) e clipes (GLB) para um esqueleto canônico
//! único e gera os movimentos procedurais.
//!
//! CONVENÇÃO (congelada): destro, Y para cima, personagem olhando para +Z (para o
//! observador). O lado ESQUERDO do personagem fica em +X (direita de quem olha).
//! Pose canônica: tronco e cabeça apontam +Y, braços e pernas pendem em -Y, pés
//! apontam +Z, arma aponta +Y. `ClipFrame::rot[b]` é a rotação GLOBAL que leva a
//! pose canônica à pose do quadro.

pub mod skeleton;
pub mod library;
pub mod spring;

pub mod body;
pub mod bvh;
pub mod clips;
pub mod cycle;
pub mod glb;
pub mod retarget;

pub use glam::{Quat, Vec2, Vec3};
pub use library::{ClipOpt, Library};
pub use skeleton::{Bone, Clip, ClipEvent, ClipFrame, BONES};
