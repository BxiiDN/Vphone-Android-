//! The GPU checks: the driver the VM would use (the bundled Turnip) opens the device, draws a
//! textured triangle into an image, and the CPU compares every pixel with what it must be. Then
//! the same draw is timed on the GPU's own clock. Nothing here goes through the guest's path
//! (reims-vgpu, metal2vulkan): it says the driver and the GPU work, not that iOS draws.

use super::{check, Check, Outcome};
use ash::vk;
use std::ffi::CStr;
use std::os::raw::c_void;

const SPIRV: &[u8] = include_bytes!("triangle.spv");
const SIDE: u32 = 256;
const TEXELS: u32 = 8;
/// The timed target's side, and how many times it is covered by half.
const LOAD_SIDE: u32 = 2048;
const LOAD_DRAWS: u32 = 400;

fn vk_err(what: &'static str) -> impl Fn(vk::Result) -> String {
    move |e| format!("{what}: {e:?}")
}

/// Texel (x, y) of the test texture.
fn texel(x: u32, y: u32) -> [u8; 4] {
    [(x * 32 + 8) as u8, (y * 32 + 8) as u8, 128 + (x ^ y) as u8, 255]
}

/// Pixel (x, y) of the picture: the texture inside the triangle, the clear colour outside, and
/// `None` on its edge, where either is right.
fn expected(x: u32, y: u32) -> Option<[u8; 4]> {
    match (x + y + 1).cmp(&SIDE) {
        std::cmp::Ordering::Less => Some(texel(x * TEXELS / SIDE, y * TEXELS / SIDE)),
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Greater => Some([255, 0, 0, 255]),
    }
}

/// How many of the picture's pixels are wrong, and the first.
fn wrong_pixels(rgba: &[u8]) -> (usize, Option<(u32, u32, [u8; 4], [u8; 4])>) {
    let mut first = None;
    let mut wrong = 0;
    for y in 0..SIDE {
        for x in 0..SIDE {
            let at = ((y * SIDE + x) * 4) as usize;
            let got = [rgba[at], rgba[at + 1], rgba[at + 2], rgba[at + 3]];
            let Some(want) = expected(x, y) else { continue };
            if got.iter().zip(want).any(|(g, w)| g.abs_diff(w) > 1) {
                wrong += 1;
                first.get_or_insert((x, y, got, want));
            }
        }
    }
    (wrong, first)
}

/// # Safety
/// `gipa` is a `vkGetInstanceProcAddr` that stays loaded.
pub unsafe fn run(gipa: *mut c_void) -> Result<Vec<Check>, String> {
    let entry = ash::Entry::from_static_fn(ash::StaticFn {
        get_instance_proc_addr: std::mem::transmute::<*mut c_void, vk::PFN_vkGetInstanceProcAddr>(gipa),
    });
    let app = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_1);
    let instance = entry
        .create_instance(&vk::InstanceCreateInfo::default().application_info(&app), None)
        .map_err(vk_err("vkCreateInstance"))?;
    let result = on_instance(&instance);
    instance.destroy_instance(None);
    result
}

unsafe fn on_instance(instance: &ash::Instance) -> Result<Vec<Check>, String> {
    let gpu = *instance
        .enumerate_physical_devices()
        .map_err(vk_err("vkEnumeratePhysicalDevices"))?
        .first()
        .ok_or("driver Vulkan tidak menemukan GPU")?;
    let mut driver = vk::PhysicalDeviceDriverProperties::default();
    let mut props = vk::PhysicalDeviceProperties2::default().push_next(&mut driver);
    instance.get_physical_device_properties2(gpu, &mut props);
    let p = props.properties;
    let name = text(&p.device_name);
    let version = |v: u32| format!("{}.{}.{}", vk::api_version_major(v), vk::api_version_minor(v), vk::api_version_patch(v));
    let (driver_name, driver_info) = (text(&driver.driver_name), text(&driver.driver_info));
    let software = p.device_type == vk::PhysicalDeviceType::CPU;
    let enough = p.api_version >= vk::API_VERSION_1_2;
    let mut out = vec![check(
        "gpu",
        "GPU dan driver Vulkan",
        if software || !enough { Outcome::Gagal } else { Outcome::Lulus },
        format!(
            "{name}, Vulkan {}\nDriver: {driver_name} {driver_info}{}{}",
            version(p.api_version),
            if software { "\nIni GPU perangkat lunak, bukan Adreno" } else { "" },
            if enough { "" } else { "\nEngine butuh Vulkan 1.2 ke atas" },
        ),
    )];

    let extensions = instance.enumerate_device_extension_properties(gpu).map_err(vk_err("ekstensi"))?;
    let has = |n: &CStr| extensions.iter().any(|e| e.extension_name_as_c_str() == Ok(n));
    let mut v12 = vk::PhysicalDeviceVulkan12Features::default();
    let mut features = vk::PhysicalDeviceFeatures2::default().push_next(&mut v12);
    if enough {
        instance.get_physical_device_features2(gpu, &mut features);
    }
    out.push(features_check(
        [
            ("timelineSemaphore", v12.timeline_semaphore == vk::TRUE),
            ("bufferDeviceAddress", v12.buffer_device_address == vk::TRUE),
            ("descriptorIndexing", v12.descriptor_indexing == vk::TRUE),
            ("vulkanMemoryModel", v12.vulkan_memory_model == vk::TRUE),
            ("VK_EXT_robustness2", has(c"VK_EXT_robustness2")),
        ],
        [
            ("VK_EXT_external_memory_host (RAM guest langsung ke GPU)", has(c"VK_EXT_external_memory_host")),
            ("storageBuffer8BitAccess", v12.storage_buffer8_bit_access == vk::TRUE),
            (
                "urutan rasterisasi (pembacaan framebuffer Metal)",
                has(c"VK_EXT_rasterization_order_attachment_access") || has(c"VK_ARM_rasterization_order_attachment_access"),
            ),
            ("VK_EXT_fragment_shader_interlock", has(c"VK_EXT_fragment_shader_interlock")),
        ],
    ));

    let memory = instance.get_physical_device_memory_properties(gpu);
    let heap = memory.memory_heaps[..memory.memory_heap_count as usize].iter().map(|h| h.size).max().unwrap_or(0);
    out.push(check("gpu-memory", "Memori GPU", Outcome::Info, format!("Heap terbesar {} MiB (berbagi dengan RAM)", heap >> 20)));

    let family = instance
        .get_physical_device_queue_family_properties(gpu)
        .iter()
        .position(|q| q.queue_flags.contains(vk::QueueFlags::GRAPHICS))
        .ok_or("tidak ada antrean grafis")? as u32;
    let priority = [1.0];
    let queues = [vk::DeviceQueueCreateInfo::default().queue_family_index(family).queue_priorities(&priority)];
    let imports = has(c"VK_EXT_external_memory_host");
    let names = [c"VK_EXT_external_memory_host".as_ptr()];
    let device = instance
        .create_device(
            gpu,
            &vk::DeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&names[..usize::from(imports)]),
            None,
        )
        .map_err(vk_err("vkCreateDevice"))?;
    let mut made = Made::new(&device, memory);
    let drawn = made.draw(family, p.limits.timestamp_period);
    let shared = match imports {
        true => made.share_guest_ram(instance, family),
        false => Err("driver tidak punya VK_EXT_external_memory_host".to_string()),
    };
    let _ = device.device_wait_idle();
    made.destroy();
    device.destroy_device(None);
    match drawn {
        Ok(checks) => out.extend(checks),
        Err(why) => out.push(check("gpu-render", "Rendering GPU", Outcome::Gagal, why)),
    }
    out.push(match shared {
        Ok(detail) => check("gpu-guest-ram", "RAM guest dipakai langsung oleh GPU", Outcome::Lulus, detail),
        Err(why) => check(
            "gpu-guest-ram",
            "RAM guest dipakai langsung oleh GPU",
            Outcome::Gagal,
            format!("{why}\nTanpa ini layar iOS tidak dapat digambar"),
        ),
    });
    Ok(out)
}

/// `needed`: without one the engine is not expected to open the device. `better`: it has another way.
fn features_check<const N: usize, const M: usize>(needed: [(&str, bool); N], better: [(&str, bool); M]) -> Check {
    let list = |all: &[(&str, bool)], have: bool| {
        all.iter().filter(|(_, h)| *h == have).map(|(n, _)| *n).collect::<Vec<_>>().join(", ")
    };
    let (missing, absent) = (list(&needed, false), list(&better, false));
    let outcome = if !missing.is_empty() {
        Outcome::Gagal
    } else if !absent.is_empty() {
        Outcome::Perhatian
    } else {
        Outcome::Lulus
    };
    let mut detail = format!("Ada: {}", [list(&needed, true), list(&better, true)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "));
    if !missing.is_empty() {
        detail += &format!("\nTidak ada, dan engine membutuhkannya: {missing}");
    }
    if !absent.is_empty() {
        detail += &format!("\nTidak ada (engine memakai jalur lain, mungkin lebih lambat): {absent}");
    }
    check("gpu-features", "Fitur Vulkan untuk engine", outcome, detail)
}

fn text(chars: &[std::os::raw::c_char]) -> String {
    chars.iter().take_while(|c| **c != 0).map(|c| *c as u8 as char).collect()
}

/// What the draws made, to be destroyed whatever failed.
struct Made<'a> {
    device: &'a ash::Device,
    memory: vk::PhysicalDeviceMemoryProperties,
    undo: Vec<Box<dyn FnOnce(&ash::Device) + 'a>>,
}

struct Target {
    image: vk::Image,
    framebuffer: vk::Framebuffer,
    side: u32,
}

impl<'a> Made<'a> {
    fn new(device: &'a ash::Device, memory: vk::PhysicalDeviceMemoryProperties) -> Self {
        Made { device, memory, undo: Vec::new() }
    }

    fn destroy(&mut self) {
        while let Some(f) = self.undo.pop() {
            f(self.device);
        }
    }

    fn defer(&mut self, f: impl FnOnce(&ash::Device) + 'a) {
        self.undo.push(Box::new(f));
    }

    fn memory_type(&self, bits: u32, flags: vk::MemoryPropertyFlags) -> Result<u32, String> {
        (0..self.memory.memory_type_count)
            .find(|i| bits & (1 << i) != 0 && self.memory.memory_types[*i as usize].property_flags.contains(flags))
            .ok_or_else(|| format!("tidak ada jenis memori {flags:?}"))
    }

    unsafe fn allocate(&mut self, need: vk::MemoryRequirements, flags: vk::MemoryPropertyFlags) -> Result<vk::DeviceMemory, String> {
        let info = vk::MemoryAllocateInfo::default()
            .allocation_size(need.size)
            .memory_type_index(self.memory_type(need.memory_type_bits, flags)?);
        let memory = self.device.allocate_memory(&info, None).map_err(vk_err("vkAllocateMemory"))?;
        self.defer(move |d| d.free_memory(memory, None));
        Ok(memory)
    }

    /// A buffer the CPU reads and writes, mapped for as long as it lives.
    unsafe fn buffer(&mut self, size: u64) -> Result<(vk::Buffer, *mut u8), String> {
        let usage = vk::BufferUsageFlags::TRANSFER_SRC | vk::BufferUsageFlags::TRANSFER_DST;
        let buffer = self
            .device
            .create_buffer(&vk::BufferCreateInfo::default().size(size).usage(usage), None)
            .map_err(vk_err("vkCreateBuffer"))?;
        let need = self.device.get_buffer_memory_requirements(buffer);
        let memory = self.allocate(need, vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT)?;
        self.defer(move |d| d.destroy_buffer(buffer, None));
        self.device.bind_buffer_memory(buffer, memory, 0).map_err(vk_err("vkBindBufferMemory"))?;
        let at = self
            .device
            .map_memory(memory, 0, vk::WHOLE_SIZE, vk::MemoryMapFlags::empty())
            .map_err(vk_err("vkMapMemory"))?;
        Ok((buffer, at.cast()))
    }

    unsafe fn image(&mut self, side: u32, usage: vk::ImageUsageFlags) -> Result<(vk::Image, vk::ImageView), String> {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(vk::Format::R8G8B8A8_UNORM)
            .extent(vk::Extent3D { width: side, height: side, depth: 1 })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(usage);
        let image = self.device.create_image(&info, None).map_err(vk_err("vkCreateImage"))?;
        let need = self.device.get_image_memory_requirements(image);
        let memory = self.allocate(need, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
        self.defer(move |d| d.destroy_image(image, None));
        self.device.bind_image_memory(image, memory, 0).map_err(vk_err("vkBindImageMemory"))?;
        let view = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(vk::Format::R8G8B8A8_UNORM)
            .subresource_range(COLOR);
        let view = self.device.create_image_view(&view, None).map_err(vk_err("vkCreateImageView"))?;
        self.defer(move |d| d.destroy_image_view(view, None));
        Ok((image, view))
    }

    unsafe fn target(&mut self, pass: vk::RenderPass, side: u32) -> Result<Target, String> {
        let (image, view) = self.image(side, vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC)?;
        let views = [view];
        let info = vk::FramebufferCreateInfo::default().render_pass(pass).attachments(&views).width(side).height(side).layers(1);
        let framebuffer = self.device.create_framebuffer(&info, None).map_err(vk_err("vkCreateFramebuffer"))?;
        self.defer(move |d| d.destroy_framebuffer(framebuffer, None));
        Ok(Target { image, framebuffer, side })
    }

    /// Has the GPU read and write memory laid out as the VM's: a shared mapping of a file the
    /// process keeps open, its halves in the other order, as the engine maps a guest's scattered
    /// pages. KGSL of Linux 4.19 refuses such an import to a task that has the file open
    /// (`android/patches/mesa/0010`).
    unsafe fn share_guest_ram(&mut self, instance: &ash::Instance, family: u32) -> Result<String, String> {
        const HALF: usize = 1 << 20;
        let d = self.device;
        let ram = GuestRam::new(HALF)?;
        let (view, file) = (ram.view, ram.file_order);
        // What half `half` holds: a different number in each word of both.
        let word = |half: u32, i: usize| (i as u32).wrapping_mul(0x9e37_79b9) ^ half;
        for i in 0..HALF / 4 {
            view.cast::<u32>().add(i).write(word(1, i));
        }

        let host = ash::ext::external_memory_host::Device::new(instance, d);
        let kind = vk::ExternalMemoryHandleTypeFlags::HOST_ALLOCATION_EXT;
        let mut types = vk::MemoryHostPointerPropertiesEXT::default();
        (host.fp().get_memory_host_pointer_properties_ext)(d.handle(), kind, view.cast_const().cast(), &mut types)
            .result()
            .map_err(vk_err("vkGetMemoryHostPointerPropertiesEXT"))?;
        let mut external = vk::ExternalMemoryBufferCreateInfo::default().handle_types(kind);
        let usage = vk::BufferUsageFlags::TRANSFER_SRC | vk::BufferUsageFlags::TRANSFER_DST;
        let info = vk::BufferCreateInfo::default().size(2 * HALF as u64).usage(usage).push_next(&mut external);
        let guest = d.create_buffer(&info, None).map_err(vk_err("vkCreateBuffer"))?;
        self.defer(move |d| d.destroy_buffer(guest, None));
        let need = d.get_buffer_memory_requirements(guest);
        let coherent = vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
        let index = self.memory_type(need.memory_type_bits & types.memory_type_bits, coherent)?;
        let mut pointer = vk::ImportMemoryHostPointerInfoEXT::default().handle_type(kind).host_pointer(view.cast());
        let info = vk::MemoryAllocateInfo::default()
            .allocation_size(2 * HALF as u64)
            .memory_type_index(index)
            .push_next(&mut pointer);
        let started = std::time::Instant::now();
        let memory = d.allocate_memory(&info, None).map_err(|e| format!("GPU menolak RAM guest: {e:?}"))?;
        let took = started.elapsed();
        // The mapping goes once the import of it has.
        self.defer(move |d| {
            d.free_memory(memory, None);
            drop(ram);
        });
        d.bind_buffer_memory(guest, memory, 0).map_err(vk_err("vkBindBufferMemory"))?;

        // The guest's first half to a buffer of the GPU's own, and other numbers to its second.
        let (seen, seen_at) = self.buffer(HALF as u64)?;
        let (drawn, drawn_at) = self.buffer(HALF as u64)?;
        for i in 0..HALF / 4 {
            drawn_at.cast::<u32>().add(i).write(word(2, i));
        }
        let commands = d
            .create_command_pool(&vk::CommandPoolCreateInfo::default().queue_family_index(family), None)
            .map_err(vk_err("vkCreateCommandPool"))?;
        self.defer(move |d| d.destroy_command_pool(commands, None));
        let cmd = d
            .allocate_command_buffers(&vk::CommandBufferAllocateInfo::default().command_pool(commands).command_buffer_count(1))
            .map_err(vk_err("vkAllocateCommandBuffers"))?[0];
        let once = vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        d.begin_command_buffer(cmd, &once).map_err(vk_err("vkBeginCommandBuffer"))?;
        let half = HALF as u64;
        d.cmd_copy_buffer(cmd, guest, seen, &[vk::BufferCopy { src_offset: 0, dst_offset: 0, size: half }]);
        d.cmd_copy_buffer(cmd, drawn, guest, &[vk::BufferCopy { src_offset: 0, dst_offset: half, size: half }]);
        let to_cpu = [vk::MemoryBarrier::default()
            .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
            .dst_access_mask(vk::AccessFlags::HOST_READ)];
        let (from, to) = (vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::HOST);
        d.cmd_pipeline_barrier(cmd, from, to, vk::DependencyFlags::empty(), &to_cpu, &[], &[]);
        d.end_command_buffer(cmd).map_err(vk_err("vkEndCommandBuffer"))?;
        let fence = d.create_fence(&vk::FenceCreateInfo::default(), None).map_err(vk_err("vkCreateFence"))?;
        self.defer(move |d| d.destroy_fence(fence, None));
        let cmds = [cmd];
        let queue = d.get_device_queue(family, 0);
        d.queue_submit(queue, &[vk::SubmitInfo::default().command_buffers(&cmds)], fence).map_err(vk_err("vkQueueSubmit"))?;
        d.wait_for_fences(&[fence], true, 60_000_000_000).map_err(vk_err("menunggu GPU"))?;

        // What the GPU wrote to the view's second half is the file's first, as the guest sees it.
        let wrong = |at: *const u8, half: u32| (0..HALF / 4).filter(|i| at.cast::<u32>().add(*i).read_volatile() != word(half, *i)).count();
        let (read, written) = (wrong(seen_at, 1), wrong(file, 2));
        if read + written > 0 {
            return Err(format!("isi tidak sama: {read} kata salah dibaca GPU, {written} kata salah ditulis GPU"));
        }
        Ok(format!("2 MiB diimpor dalam {:.1} ms; GPU membaca dan menulis isinya dengan benar", took.as_secs_f64() * 1e3))
    }

    unsafe fn draw(&mut self, family: u32, ns_per_tick: f32) -> Result<Vec<Check>, String> {
        let d = self.device;
        // The render pass: cleared to red, left ready to be copied from.
        let attachment = [vk::AttachmentDescription::default()
            .format(vk::Format::R8G8B8A8_UNORM)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)];
        let color = [vk::AttachmentReference { attachment: 0, layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL }];
        let subpass = [vk::SubpassDescription::default()
            .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
            .color_attachments(&color)];
        let after = [vk::SubpassDependency::default()
            .src_subpass(0)
            .dst_subpass(vk::SUBPASS_EXTERNAL)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
            .dst_stage_mask(vk::PipelineStageFlags::TRANSFER)
            .dst_access_mask(vk::AccessFlags::TRANSFER_READ)];
        let info = vk::RenderPassCreateInfo::default().attachments(&attachment).subpasses(&subpass).dependencies(&after);
        let pass = d.create_render_pass(&info, None).map_err(vk_err("vkCreateRenderPass"))?;
        self.defer(move |d| d.destroy_render_pass(pass, None));

        let (texture, texture_view) = self.image(TEXELS, vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST)?;
        let sampler = d
            .create_sampler(
                &vk::SamplerCreateInfo::default()
                    .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE),
                None,
            )
            .map_err(vk_err("vkCreateSampler"))?;
        self.defer(move |d| d.destroy_sampler(sampler, None));

        // Binding 0 the texture, binding 1 the sampler.
        let slot = |binding, kind| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(binding)
                .descriptor_type(kind)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT)
        };
        let slots = [slot(0, vk::DescriptorType::SAMPLED_IMAGE), slot(1, vk::DescriptorType::SAMPLER)];
        let set_layout = d
            .create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&slots), None)
            .map_err(vk_err("vkCreateDescriptorSetLayout"))?;
        self.defer(move |d| d.destroy_descriptor_set_layout(set_layout, None));
        let sizes = [
            vk::DescriptorPoolSize { ty: vk::DescriptorType::SAMPLED_IMAGE, descriptor_count: 1 },
            vk::DescriptorPoolSize { ty: vk::DescriptorType::SAMPLER, descriptor_count: 1 },
        ];
        let pool = d
            .create_descriptor_pool(&vk::DescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&sizes), None)
            .map_err(vk_err("vkCreateDescriptorPool"))?;
        self.defer(move |d| d.destroy_descriptor_pool(pool, None));
        let set_layouts = [set_layout];
        let set = d
            .allocate_descriptor_sets(&vk::DescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&set_layouts))
            .map_err(vk_err("vkAllocateDescriptorSets"))?[0];
        let image_info = [vk::DescriptorImageInfo::default()
            .image_view(texture_view)
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
        let sampler_info = [vk::DescriptorImageInfo::default().sampler(sampler)];
        let write = |binding, kind| vk::WriteDescriptorSet::default().dst_set(set).dst_binding(binding).descriptor_type(kind);
        d.update_descriptor_sets(
            &[
                write(0, vk::DescriptorType::SAMPLED_IMAGE).image_info(&image_info),
                write(1, vk::DescriptorType::SAMPLER).image_info(&sampler_info),
            ],
            &[],
        );

        let compile = std::time::Instant::now();
        let layout = d
            .create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(&set_layouts), None)
            .map_err(vk_err("vkCreatePipelineLayout"))?;
        self.defer(move |d| d.destroy_pipeline_layout(layout, None));
        let words: Vec<u32> = SPIRV.chunks_exact(4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]])).collect();
        let module = d
            .create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&words), None)
            .map_err(vk_err("vkCreateShaderModule"))?;
        self.defer(move |d| d.destroy_shader_module(module, None));
        let stages = [
            vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::VERTEX).module(module).name(c"vs"),
            vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::FRAGMENT).module(module).name(c"fs"),
        ];
        let blend = [vk::PipelineColorBlendAttachmentState::default().color_write_mask(vk::ColorComponentFlags::RGBA)];
        let dynamic = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let (vertex, assembly, viewport, raster, samples, blending, dynamics) = (
            vk::PipelineVertexInputStateCreateInfo::default(),
            vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST),
            vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1),
            vk::PipelineRasterizationStateCreateInfo::default().line_width(1.0),
            vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1),
            vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend),
            vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic),
        );
        let info = [vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&vertex)
            .input_assembly_state(&assembly)
            .viewport_state(&viewport)
            .rasterization_state(&raster)
            .multisample_state(&samples)
            .color_blend_state(&blending)
            .dynamic_state(&dynamics)
            .layout(layout)
            .render_pass(pass)];
        let pipeline = d
            .create_graphics_pipelines(vk::PipelineCache::null(), &info, None)
            .map_err(|(_, e)| format!("vkCreateGraphicsPipelines: {e:?}"))?[0];
        self.defer(move |d| d.destroy_pipeline(pipeline, None));
        let compiled = compile.elapsed();

        let picture = self.target(pass, SIDE)?;
        let load = self.target(pass, LOAD_SIDE)?;
        let (upload, upload_at) = self.buffer(u64::from(TEXELS * TEXELS * 4))?;
        for i in 0..TEXELS * TEXELS {
            let t = texel(i % TEXELS, i / TEXELS);
            std::ptr::copy_nonoverlapping(t.as_ptr(), upload_at.add(i as usize * 4), 4);
        }
        let bytes = (SIDE * SIDE * 4) as usize;
        let (read, read_at) = self.buffer(bytes as u64)?;

        let queries = d
            .create_query_pool(&vk::QueryPoolCreateInfo::default().query_type(vk::QueryType::TIMESTAMP).query_count(2), None)
            .map_err(vk_err("vkCreateQueryPool"))?;
        self.defer(move |d| d.destroy_query_pool(queries, None));
        let commands = d
            .create_command_pool(&vk::CommandPoolCreateInfo::default().queue_family_index(family), None)
            .map_err(vk_err("vkCreateCommandPool"))?;
        self.defer(move |d| d.destroy_command_pool(commands, None));
        let cmd = d
            .allocate_command_buffers(&vk::CommandBufferAllocateInfo::default().command_pool(commands).command_buffer_count(1))
            .map_err(vk_err("vkAllocateCommandBuffers"))?[0];
        let once = vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        d.begin_command_buffer(cmd, &once).map_err(vk_err("vkBeginCommandBuffer"))?;
        d.cmd_reset_query_pool(cmd, queries, 0, 2);
        let to = |from, to, src, dst| {
            vk::ImageMemoryBarrier::default()
                .image(texture)
                .subresource_range(COLOR)
                .old_layout(from)
                .new_layout(to)
                .src_access_mask(src)
                .dst_access_mask(dst)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        };
        use vk::{AccessFlags as A, ImageLayout as L, PipelineStageFlags as S};
        let none = vk::DependencyFlags::empty();
        d.cmd_pipeline_barrier(cmd, S::TOP_OF_PIPE, S::TRANSFER, none, &[], &[], &[to(L::UNDEFINED, L::TRANSFER_DST_OPTIMAL, A::empty(), A::TRANSFER_WRITE)]);
        d.cmd_copy_buffer_to_image(cmd, upload, texture, L::TRANSFER_DST_OPTIMAL, &[whole(TEXELS)]);
        d.cmd_pipeline_barrier(cmd, S::TRANSFER, S::FRAGMENT_SHADER, none, &[], &[], &[to(L::TRANSFER_DST_OPTIMAL, L::SHADER_READ_ONLY_OPTIMAL, A::TRANSFER_WRITE, A::SHADER_READ)]);

        let render = |t: &Target, draws: u32| {
            let clear = [vk::ClearValue { color: vk::ClearColorValue { float32: [1.0, 0.0, 0.0, 1.0] } }];
            let area = vk::Rect2D { offset: vk::Offset2D::default(), extent: vk::Extent2D { width: t.side, height: t.side } };
            let begin = vk::RenderPassBeginInfo::default().render_pass(pass).framebuffer(t.framebuffer).render_area(area).clear_values(&clear);
            d.cmd_begin_render_pass(cmd, &begin, vk::SubpassContents::INLINE);
            d.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, pipeline);
            d.cmd_bind_descriptor_sets(cmd, vk::PipelineBindPoint::GRAPHICS, layout, 0, &[set], &[]);
            let side = t.side as f32;
            d.cmd_set_viewport(cmd, 0, &[vk::Viewport { x: 0.0, y: 0.0, width: side, height: side, min_depth: 0.0, max_depth: 1.0 }]);
            d.cmd_set_scissor(cmd, 0, &[area]);
            d.cmd_draw(cmd, 3, draws, 0, 0);
            d.cmd_end_render_pass(cmd);
        };
        render(&picture, 1);
        d.cmd_copy_image_to_buffer(cmd, picture.image, L::TRANSFER_SRC_OPTIMAL, read, &[whole(SIDE)]);
        let seen = [vk::BufferMemoryBarrier::default()
            .buffer(read)
            .size(vk::WHOLE_SIZE)
            .src_access_mask(A::TRANSFER_WRITE)
            .dst_access_mask(A::HOST_READ)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)];
        d.cmd_pipeline_barrier(cmd, S::TRANSFER, S::HOST, none, &[], &seen, &[]);
        d.cmd_write_timestamp(cmd, S::BOTTOM_OF_PIPE, queries, 0);
        render(&load, LOAD_DRAWS);
        d.cmd_write_timestamp(cmd, S::BOTTOM_OF_PIPE, queries, 1);
        d.end_command_buffer(cmd).map_err(vk_err("vkEndCommandBuffer"))?;

        let fence = d.create_fence(&vk::FenceCreateInfo::default(), None).map_err(vk_err("vkCreateFence"))?;
        self.defer(move |d| d.destroy_fence(fence, None));
        let cmds = [cmd];
        let queue = d.get_device_queue(family, 0);
        d.queue_submit(queue, &[vk::SubmitInfo::default().command_buffers(&cmds)], fence).map_err(vk_err("vkQueueSubmit"))?;
        d.wait_for_fences(&[fence], true, 60_000_000_000).map_err(vk_err("menunggu GPU"))?;

        let (wrong, first) = wrong_pixels(std::slice::from_raw_parts(read_at, bytes));
        let picture = match first {
            None => check(
                "gpu-render",
                "Rendering GPU",
                Outcome::Lulus,
                format!("Segitiga bertekstur {SIDE}x{SIDE} digambar GPU, {} piksel sesuai\nShader dikompilasi dalam {:.1} ms", SIDE * SIDE, compiled.as_secs_f64() * 1e3),
            ),
            Some((x, y, got, want)) => check(
                "gpu-render",
                "Rendering GPU",
                Outcome::Gagal,
                format!("{wrong} piksel salah; yang pertama ({x}, {y}): {got:?}, seharusnya {want:?}"),
            ),
        };
        let mut ticks = [0u64; 2];
        let timed = d.get_query_pool_results(queries, 0, &mut ticks, vk::QueryResultFlags::TYPE_64 | vk::QueryResultFlags::WAIT);
        let ms = ticks[1].wrapping_sub(ticks[0]) as f64 * f64::from(ns_per_tick) / 1e6;
        let fill = f64::from(LOAD_SIDE) * f64::from(LOAD_SIDE) / 2.0 * f64::from(LOAD_DRAWS);
        let speed = if timed.is_ok() && ms > 0.0 {
            check("gpu-speed", "Kecepatan GPU", Outcome::Info, format!("{:.2} gigapiksel/s bertekstur ({ms:.1} ms menurut jam GPU)", fill / ms / 1e6))
        } else {
            check("gpu-speed", "Kecepatan GPU", Outcome::Info, "jam GPU tidak memberi hasil")
        };
        Ok(vec![picture, speed])
    }
}

/// Two halves of shared memory behind a file that stays open, mapped in order and swapped.
struct GuestRam {
    _file: std::fs::File,
    half: usize,
    file_order: *mut u8,
    view: *mut u8,
}

impl GuestRam {
    fn new(half: usize) -> Result<GuestRam, String> {
        use std::os::fd::{AsRawFd, FromRawFd};
        let err = |what: &str| format!("{what}: {}", std::io::Error::last_os_error());
        // SAFETY: a new descriptor, owned by the file; the maps are of it, and the fixed ones
        // replace halves of the mapping made just before.
        unsafe {
            let fd = libc::memfd_create(c"vphone-diag-ram".as_ptr(), libc::MFD_CLOEXEC);
            if fd < 0 {
                return Err(err("memfd_create"));
            }
            let file = std::fs::File::from_raw_fd(fd);
            file.set_len(2 * half as u64).map_err(|e| format!("ukuran memfd: {e}"))?;
            let map = |at: *mut libc::c_void, len: usize, flags: i32, offset: usize| {
                let p = libc::mmap(at, len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED | flags, file.as_raw_fd(), offset as libc::off_t);
                if p == libc::MAP_FAILED { Err(err("mmap")) } else { Ok(p.cast::<u8>()) }
            };
            let file_order = map(std::ptr::null_mut(), 2 * half, 0, 0)?;
            let view = map(std::ptr::null_mut(), 2 * half, 0, 0)?;
            map(view.cast(), half, libc::MAP_FIXED, half)?;
            map(view.add(half).cast(), half, libc::MAP_FIXED, 0)?;
            Ok(GuestRam { _file: file, half, file_order, view })
        }
    }
}

impl Drop for GuestRam {
    fn drop(&mut self) {
        // SAFETY: both mappings are this value's, and nothing uses them any more.
        unsafe {
            libc::munmap(self.file_order.cast(), 2 * self.half);
            libc::munmap(self.view.cast(), 2 * self.half);
        }
    }
}

const COLOR: vk::ImageSubresourceRange = vk::ImageSubresourceRange {
    aspect_mask: vk::ImageAspectFlags::COLOR,
    base_mip_level: 0,
    level_count: 1,
    base_array_layer: 0,
    layer_count: 1,
};

fn whole(side: u32) -> vk::BufferImageCopy {
    vk::BufferImageCopy::default()
        .image_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).layer_count(1))
        .image_extent(vk::Extent3D { width: side, height: side, depth: 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture() -> Vec<u8> {
        (0..SIDE * SIDE).flat_map(|i| expected(i % SIDE, i / SIDE).unwrap_or([0; 4])).collect()
    }

    #[test]
    fn a_wrong_pixel_is_found_and_the_edge_is_free() {
        let mut p = picture();
        assert_eq!(wrong_pixels(&p), (0, None));
        p[4 * 3] ^= 0x40;
        let (wrong, first) = wrong_pixels(&p);
        assert_eq!((wrong, first.map(|f| (f.0, f.1))), (1, Some((3, 0))));
        // A blank image, a scrambled one and a flipped one are all refused.
        assert!(wrong_pixels(&vec![0; p.len()]).0 > 60_000);
        let flipped: Vec<u8> = picture().chunks_exact((SIDE * 4) as usize).rev().flatten().copied().collect();
        assert!(wrong_pixels(&flipped).0 > 10_000);
    }

    /// Draws with this machine's Vulkan driver. Needs one: `VPHONE_TEST_VULKAN=1 cargo test`.
    #[test]
    fn the_triangle_is_drawn_right_by_a_real_driver() {
        if std::env::var_os("VPHONE_TEST_VULKAN").is_none() {
            return;
        }
        // SAFETY: constant C strings; the loader stays loaded.
        let checks = unsafe {
            let h = libc::dlopen(c"libvulkan.so.1".as_ptr(), libc::RTLD_NOW);
            assert!(!h.is_null(), "no Vulkan loader");
            run(libc::dlsym(h, c"vkGetInstanceProcAddr".as_ptr())).unwrap()
        };
        for c in &checks {
            println!("{c:?}");
        }
        let render = checks.iter().find(|c| c.id == "gpu-render").expect("a picture");
        assert_eq!(render.outcome, Outcome::Lulus, "{}", render.detail);
        let shared = checks.iter().find(|c| c.id == "gpu-guest-ram").expect("the import check");
        assert_eq!(shared.outcome, Outcome::Lulus, "{}", shared.detail);
    }
}
