from gi.repository import GObject

from typing import Callable

from buffer import config_manager
from buffer import const
from buffer.utils import get_logger


class MigrationAssistant(GObject.Object):
    """Version migration assistant."""

    def __init__(self) -> None:
        super().__init__()
        self.__logger = get_logger(__name__)
        self.__version_migrations: dict[str, Callable[[], None]] = {}

    def handle_version_migration(self) -> None:
        """Handle any version migration."""
        previous_version = config_manager.get_last_launched_version()
        current_version = const.VERSION
        if "-" in current_version:
            current_version = current_version.split("-")[0]
        if previous_version != current_version:
            if previous_version != "":
                if current_version > previous_version:
                    self.__logger.info(f"Updating to v{current_version}")
                    if current_version in self.__version_migrations:
                        self.__version_migrations[current_version]()
                else:
                    self.__logger.info(f"Downgrading to v{current_version}?")
            config_manager.set_last_launched_version(current_version)
