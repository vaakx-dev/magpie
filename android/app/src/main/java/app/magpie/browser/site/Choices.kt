package app.magpie.browser.site

import app.magpie.browser.storage.Retention

data class Choices<K : Any, T : Any>(val disk: Map<K, T> = emptyMap(), val memory: Map<K, T?> = emptyMap()) {
    fun of(site: K, retention: Retention): T? = when (retention) {
        Retention.Disk -> disk[site]
        Retention.Memory -> if (site in memory) memory[site] else disk[site]
    }

    fun with(site: K, choice: T?, retention: Retention): Choices<K, T> = when (retention) {
        Retention.Disk -> copy(disk = if (choice == null) disk - site else disk + (site to choice))
        Retention.Memory -> copy(memory = memory + (site to choice))
    }

    fun sites(retention: Retention): Set<K> = (disk.keys + memory.keys).filter { of(it, retention) != null }.toSet()

    fun forgetMemory(): Choices<K, T> = copy(memory = emptyMap())
}
