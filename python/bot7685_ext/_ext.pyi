from collections.abc import Sequence
from typing import Final, Literal

from bot7685_ext.wplace.consts import ColorName

__version__: Final[str]
__build_time__: Final[str]
__git_commit_hash__: Final[str]

class __WplaceModule:
    COLORS_MAP: Final[list[tuple[ColorName, tuple[int, int, int]]]]

    @staticmethod
    def template_compare(
        template_bytes: bytes,
        actual_bytes: bytes,
        include_pixels: bool = False,
        template_crop: tuple[int, int, int, int] | None = None,
    ) -> list[tuple[ColorName, int, int, list[tuple[int, int]]]]: ...
    @staticmethod
    def quantize_template(
        template_bytes: bytes,
        *,
        size: tuple[int, int] | None = None,
        color_metric: Literal["lab", "ciede2000", "compuphase"] = "lab",
        dithering: bool = False,
        allowed_color_ids: Sequence[int] | None = None,
    ) -> bytes: ...
    @staticmethod
    def template_dimensions(template_bytes: bytes) -> tuple[int, int]: ...
    @staticmethod
    def template_thumbnail_rgba(
        template_bytes: bytes,
        size: tuple[int, int],
        template_crop: tuple[int, int, int, int] | None = None,
    ) -> bytes: ...
    @staticmethod
    def template_overlay(
        template_bytes: bytes,
        actual_bytes: bytes,
        overlay_alpha: int,
    ) -> bytes: ...
    @staticmethod
    def group_adjacent(
        points: list[tuple[int, int, int]],
        min_group_size: int,
        merge_distance: float,
    ) -> list[list[tuple[int, int, int]]]: ...
    @staticmethod
    def compose_tiles(
        tiles: list[tuple[tuple[int, int], bytes]],
        coord1: tuple[int, int, int, int],
        coord2: tuple[int, int, int, int],
        background: tuple[int, int, int] | None,
    ) -> bytes: ...

wplace: Final[__WplaceModule]
