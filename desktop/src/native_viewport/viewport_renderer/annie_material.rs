//! One shared Bevy material. All colours are linear, the fourth vertex
//! component is reflectivity. UVs are measured in the local forging frame.
use super::*;
use bevy::{
    asset as bevy_asset,
    asset::uuid_handle,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    render as bevy_render,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::{Shader, ShaderRef},
};
const SHADER: Handle<Shader> = uuid_handle!("839acb5b-6826-4fa3-baca-43def8a715c5");

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(super) struct Forged {
    #[uniform(0)]
    pub studio: Vec4,
}

impl Material for Forged {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

pub(in super::super) fn install(app: &mut App) {
    app.world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(
            SHADER.id(),
            Shader::from_wesl(include_str!("annie.wesl"), "embedded://limo_cad/annie.wesl"),
        )
        .expect("unique Annie shader handle");
    app.add_plugins(MaterialPlugin::<Forged>::default());
}
