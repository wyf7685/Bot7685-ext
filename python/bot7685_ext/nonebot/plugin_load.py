from __future__ import annotations

import inspect
from collections.abc import Callable
from importlib.machinery import SourceFileLoader
from types import ModuleType
from typing import TYPE_CHECKING, Literal, cast, overload
from typing_extensions import deprecated

if TYPE_CHECKING:
    from nonebot.plugin import Plugin, PluginMetadata
else:
    Plugin = PluginMetadata = object

type _HookWithoutArgs = Callable[[], object]
type _HookWithPlugin = Callable[[Plugin], object]
type _HookWithPluginAndExc = Callable[[Plugin, Exception | None], object]
type _HookWithExc = Callable[[Exception | None], object]

type BeforePluginLoadHook = _HookWithPlugin | _HookWithoutArgs
type AfterPluginLoadHook = _HookWithPluginAndExc | _HookWithExc
type AfterPluginLoadSkipExcHook = _HookWithPlugin | _HookWithoutArgs

_before_plugin_load_hooks: list[tuple[BeforePluginLoadHook, set[str] | None, int]] = []
_after_plugin_load_hooks: list[
    tuple[AfterPluginLoadHook | AfterPluginLoadSkipExcHook, set[str] | None, bool, int]
] = []


@overload
def on_plugin_load[F: BeforePluginLoadHook](
    when: Literal["before"],
    /,
    *,
    plugin_id: str | set[str] | None = None,
) -> Callable[[F], F]: ...
@overload
def on_plugin_load[F: AfterPluginLoadHook](
    when: Literal["after"],
    /,
    *,
    plugin_id: str | set[str] | None = None,
) -> Callable[[F], F]: ...
@overload
def on_plugin_load[F: AfterPluginLoadSkipExcHook](
    when: Literal["after"],
    /,
    *,
    plugin_id: str | set[str] | None = None,
    skip_on_exc: Literal[True],
) -> Callable[[F], F]: ...


def on_plugin_load(
    when: Literal["before", "after"],
    /,
    *,
    plugin_id: str | set[str] | None = None,
    skip_on_exc: bool = False,
) -> Callable[..., Callable]:
    if when not in {"before", "after"}:
        raise ValueError(f"Invalid hook type: {when!r}")
    if isinstance(plugin_id, str):
        plugin_id = {plugin_id}

    def decorator(func: Callable) -> Callable:
        sig = inspect.signature(func)
        if when == "before":
            candidate_arg_counts = (1, 0)
            hook_kind = "Before plugin load hook"
            expected = "zero or one positional argument"
        elif skip_on_exc:
            candidate_arg_counts = (1, 0)
            hook_kind = "After plugin load hook with skip_on_exc=True"
            expected = "zero or one positional argument"
        else:
            candidate_arg_counts = (2, 1)
            hook_kind = "After plugin load hook"
            expected = "one or two positional arguments"

        sentinel = object()
        for n_args in candidate_arg_counts:
            try:
                sig.bind(*(sentinel,) * n_args)
            except TypeError:
                continue
            break
        else:
            raise TypeError(
                f"{hook_kind} {func} must be callable with {expected}, "
                f"but got signature {sig}"
            )

        if when == "before":
            _before_plugin_load_hooks.append((func, plugin_id, n_args))
        else:
            _after_plugin_load_hooks.append((func, plugin_id, skip_on_exc, n_args))

        return func

    return decorator


@deprecated("Use on_plugin_load('before') instead")
def before_plugin_load[F: BeforePluginLoadHook](func: F) -> F:
    return on_plugin_load("before")(func)


@deprecated("Use on_plugin_load('after') instead")
def after_plugin_load[F: AfterPluginLoadHook](func: F) -> F:
    return on_plugin_load("after")(func)


def _run_before_plugin_load_hooks(plugin: Plugin) -> None:
    for hook, plugin_ids, n_params in _before_plugin_load_hooks:
        try:
            if plugin_ids is None or plugin.id_ in plugin_ids:
                args = (plugin,) if n_params == 1 else ()
                hook(*args)
        except Exception:
            from nonebot import logger

            logger.exception(
                f"Error in before plugin load hook {hook} for plugin {plugin.id_!r}"
            )


def _run_after_plugin_load_hooks(plugin: Plugin, exc: Exception | None) -> None:
    for hook, plugin_ids, skip_on_exc, n_params in _after_plugin_load_hooks:
        try:
            if plugin_ids is None or plugin.id_ in plugin_ids:
                if skip_on_exc:
                    if exc is None:
                        args = (plugin,) if n_params == 1 else ()
                        cast("AfterPluginLoadSkipExcHook", hook)(*args)
                else:
                    if n_params == 2:
                        cast("_HookWithPluginAndExc", hook)(plugin, exc)
                    else:
                        cast("_HookWithExc", hook)(exc)
        except Exception:
            from nonebot import logger

            logger.exception(
                f"Error in after plugin load hook {hook} for plugin {plugin.id_!r}"
            )


class HookedLoader(SourceFileLoader):
    def exec_module(self, module: ModuleType) -> None:
        from nonebot.plugin import _current_plugin

        plugin = _current_plugin.get()
        if plugin is None:
            return super().exec_module(module)

        _run_before_plugin_load_hooks(plugin)
        try:
            super().exec_module(module)
        except Exception as exc:
            _run_after_plugin_load_hooks(plugin, exc)
            raise
        else:
            # get plugin metadata
            metadata: PluginMetadata | None = getattr(module, "__plugin_meta__", None)
            plugin.metadata = metadata
            _run_after_plugin_load_hooks(plugin, None)


def mount_plugin_loader_hook() -> None:
    from nonebot.plugin.manager import PluginLoader

    PluginLoader.__bases__ = (HookedLoader,)


def unmount_plugin_loader_hook() -> None:
    from nonebot.plugin.manager import PluginLoader

    PluginLoader.__bases__ = (SourceFileLoader,)


__all__ = [
    "after_plugin_load",
    "before_plugin_load",
    "mount_plugin_loader_hook",
    "on_plugin_load",
    "unmount_plugin_loader_hook",
]
