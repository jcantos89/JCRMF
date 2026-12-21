# Arch Linux "limpo" para testar o AppImage.
# Só o que qualquer desktop Arch já tem (X11/Wayland, Mesa, fontes, banco MIME) + fuse2, exigido por AppImages.
# Propositalmente SEM gtk3/webkit2gtk: o AppImage precisa trazê-los.
FROM archlinux:latest
RUN pacman -Syu --noconfirm --needed \
        libx11 libxcb fontconfig freetype2 harfbuzz fribidi wayland libdrm mesa ttf-dejavu shared-mime-info fuse2 \
    && pacman -Scc --noconfirm
RUN useradd -m usuario
WORKDIR /home/usuario
