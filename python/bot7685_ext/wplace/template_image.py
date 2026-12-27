import asyncio

from .._ext import wplace

quantize_template = wplace.quantize_template


def template_dimensions(template_bytes: bytes) -> tuple[int, int]:
    return wplace.template_dimensions(template_bytes)


async def template_thumbnail_rgba(
    template_bytes: bytes,
    size: tuple[int, int],
    *,
    template_crop: tuple[int, int, int, int] | None = None,
) -> bytes:
    return await asyncio.to_thread(
        wplace.template_thumbnail_rgba,
        template_bytes,
        size,
        template_crop,
    )
