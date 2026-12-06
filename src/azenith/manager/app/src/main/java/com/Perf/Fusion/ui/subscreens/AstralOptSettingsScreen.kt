/*
 * Copyright (C) 2026-2027 Zexshia
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

@file:OptIn(ExperimentalMaterial3ExpressiveApi::class, ExperimentalMaterial3Api::class)

package com.Perf.Fusion.ui.subscreens

import com.Perf.Fusion.ui.theme.azShape
import com.Perf.Fusion.ui.navigation.safePopBackStack
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.outlined.Bolt
import androidx.compose.material.icons.outlined.Memory
import androidx.compose.material.icons.outlined.Speed
import androidx.compose.material.icons.outlined.Timer
import androidx.compose.material.icons.outlined.Tune
import androidx.compose.material.icons.outlined.Water
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.NavController
import com.Perf.Fusion.R
import com.Perf.Fusion.ui.component.*
import com.Perf.Fusion.ui.mainscreens.*
import com.Perf.Fusion.ui.navigation.rememberScopedStoreOwner
import com.Perf.Fusion.ui.util.*
import com.Perf.Fusion.ui.viewmodel.TweakViewModel
import kotlin.math.roundToInt
import kotlinx.coroutines.delay

/**
 * Which LazyColumn item holds each searchable row, so a search result can scroll
 * to it. Positional: the list is built inline and the rows carry no keys of their own.
 */
private val ASTRAL_ROW_ITEMS: Map<String, Int> = mapOf(
    "astral.rt" to 2,
    "astral.scope" to 2,
    "astral.priority" to 2,
    "astral.walt" to 4,
    "astral.boost" to 4,
    "astral.uclamp_prime" to 4,
    "astral.uclamp_big" to 4,
    "astral.uclamp_all" to 4,
    "astral.stune_prime" to 4,
    "astral.stune_big" to 4,
)

@Composable
fun AstralOptSettings(
    navController: NavController,
    viewModel: TweakViewModel = viewModel(viewModelStoreOwner = rememberScopedStoreOwner(navController, "main"))
) {
    val scrollBehavior = TopAppBarDefaults.pinnedScrollBehavior(rememberTopAppBarState())
    val context = LocalContext.current
    val listState = rememberLazyListState()
    RegisterGamepadActions(
        enabled = true,
        onBack = {
            navController.safePopBackStack()
            true
        },
        scrollState = listState,
    )

    val jumpPulse = listState.searchJumpTarget(
        owns = { it.startsWith("astral.") },
        indexOf = { id -> ASTRAL_ROW_ITEMS[id] }
    )
    val colorScheme = MaterialTheme.colorScheme

    val isReady by produceState(false) {
        // Allow the navigation slide animation to finish before the root reads start.
        delay(200)
        value = true
        if (!viewModel.isUiLoaded) {
            viewModel.loadAllConfiguration(context)
        }
    }

    Scaffold(
        modifier = Modifier.nestedScroll(scrollBehavior.nestedScrollConnection),
        topBar = {
            AstralOptTopAppBar(
                onBack = { navController.safePopBackStack() },
                scrollBehavior = scrollBehavior
            )
        },
        contentColor = ScaffoldContentColor(),
        containerColor = ScaffoldContainerColor(MaterialTheme.colorScheme.surface)
    ) { innerPadding ->
        LazyColumn(
            state = listState,
            modifier = Modifier
                .fillMaxSize()
                .hazePageSource()
                .gamepadScreenEntry(scopeKey = "subscreen:astralopt"),
            contentPadding = PaddingValues(
                top = innerPadding.calculateTopPadding(),
                start = 16.dp,
                end = 16.dp,
                bottom = 16.dp + WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
            )
        ) {
            item {
                Spacer(modifier = Modifier.height(16.dp))
                ExpressiveList(
                    content = listOf(
                        {
                            ExpressiveInfoCard(
                                supportingContent = { Text(text = stringResource(R.string.astralopt_applies_next_boot)) },
                                leadingContent = { LeadingIcon(icon = Icons.Filled.Info) },
                                containerColor = colorScheme.surfaceContainerLow,
                                onClick = {}
                            )
                        }
                    )
                )
            }

            item { JumpRow(activeId = jumpPulse, entryId = "astral.rt", highlightShape = azShape(14.dp)) { TweaksSectionTitle(stringResource(R.string.section_astral_rt)) } }
            item {
                val rt = viewModel.astralRt
                val scope = viewModel.astralScopeIndex
                val priority = viewModel.astralPriority
                if (isReady && rt != null && scope != null && priority != null) {
                    ExpressiveList(
                        content = listOf(
                            {
                                JumpRow(activeId = jumpPulse, entryId = "astral.rt") {
                                    ExpressiveSwitchItem(
                                        icon = Icons.Outlined.Bolt,
                                        title = stringResource(R.string.astral_rt),
                                        summary = stringResource(R.string.astral_rt_desc),
                                        checked = rt,
                                        onCheckedChange = { viewModel.updateAstralRt(it) },
                                        focusKey = "astral.rt",
                                        focusIndex = 2
                                    )
                                }
                            },
                            {
                                JumpRow(activeId = jumpPulse, entryId = "astral.scope") {
                                    ExpressiveDropdownItem(
                                        icon = Icons.Outlined.Tune,
                                        title = stringResource(R.string.astral_scope),
                                        summary = stringResource(R.string.astral_scope_desc),
                                        items = viewModel.astralScopes,
                                        selectedIndex = scope,
                                        onItemSelected = { viewModel.updateAstralScope(it) }
                                    )
                                }
                            },
                            {
                                LabeledSlider(
                                    icon = Icons.Outlined.Timer,
                                    label = stringResource(R.string.astral_priority),
                                    value = priority,
                                    valueText = priority.roundToInt().toString(),
                                    valueRange = 1f..99f,
                                    steps = 98,
                                    commitOnRelease = true,
                                    valueTextOf = { it.roundToInt().toString() },
                                    onValueChange = { viewModel.updateAstralPriority(it) }
                                )
                            }
                        )
                    )
                } else {
                    SectionLoadingIndicator()
                }
            }

            item { JumpRow(activeId = jumpPulse, entryId = "astral.walt", highlightShape = azShape(14.dp)) { TweaksSectionTitle(stringResource(R.string.section_astral_boost)) } }
            item {
                val walt = viewModel.astralWalt
                val boost = viewModel.astralBoost
                val uclampPrime = viewModel.astralUclampPrime
                val uclampBig = viewModel.astralUclampBig
                val uclampAll = viewModel.astralUclampAll
                val stunePrime = viewModel.astralStunePrime
                val stuneBig = viewModel.astralStuneBig
                if (isReady && walt != null && boost != null && uclampPrime != null &&
                    uclampBig != null && uclampAll != null && stunePrime != null && stuneBig != null) {
                    ExpressiveList(
                        content = listOf(
                            {
                                JumpRow(activeId = jumpPulse, entryId = "astral.walt") {
                                    ExpressiveSwitchItem(
                                        icon = Icons.Outlined.Water,
                                        title = stringResource(R.string.astral_walt),
                                        summary = stringResource(R.string.astral_walt_desc),
                                        checked = walt,
                                        onCheckedChange = { viewModel.updateAstralWalt(it) },
                                        focusKey = "astral.walt",
                                        focusIndex = 4
                                    )
                                }
                            },
                            {
                                JumpRow(activeId = jumpPulse, entryId = "astral.boost") {
                                    ExpressiveSwitchItem(
                                        icon = Icons.Outlined.Speed,
                                        title = stringResource(R.string.astral_boost),
                                        summary = stringResource(R.string.astral_boost_desc),
                                        checked = boost,
                                        onCheckedChange = { viewModel.updateAstralBoost(it) },
                                        focusKey = "astral.boost",
                                        focusIndex = 4
                                    )
                                }
                            },
                            {
                                JumpRow(activeId = jumpPulse, entryId = "astral.uclamp_prime") {
                                    LabeledSlider(
                                        icon = Icons.Outlined.Memory,
                                        label = stringResource(R.string.astral_uclamp_prime),
                                        value = uclampPrime,
                                        valueText = uclampPrime.roundToInt().toString(),
                                        valueRange = 0f..1024f,
                                        steps = 31,
                                        commitOnRelease = true,
                                        valueTextOf = { it.roundToInt().toString() },
                                        onValueChange = { viewModel.updateAstralUclampPrime(it) }
                                    )
                                }
                            },
                            {
                                JumpRow(activeId = jumpPulse, entryId = "astral.uclamp_big") {
                                    LabeledSlider(
                                        icon = Icons.Outlined.Memory,
                                        label = stringResource(R.string.astral_uclamp_big),
                                        value = uclampBig,
                                        valueText = uclampBig.roundToInt().toString(),
                                        valueRange = 0f..1024f,
                                        steps = 31,
                                        commitOnRelease = true,
                                        valueTextOf = { it.roundToInt().toString() },
                                        onValueChange = { viewModel.updateAstralUclampBig(it) }
                                    )
                                }
                            },
                            {
                                JumpRow(activeId = jumpPulse, entryId = "astral.uclamp_all") {
                                    LabeledSlider(
                                        icon = Icons.Outlined.Memory,
                                        label = stringResource(R.string.astral_uclamp_all),
                                        value = uclampAll,
                                        valueText = uclampAll.roundToInt().toString(),
                                        valueRange = 0f..1024f,
                                        steps = 31,
                                        commitOnRelease = true,
                                        valueTextOf = { it.roundToInt().toString() },
                                        onValueChange = { viewModel.updateAstralUclampAll(it) }
                                    )
                                }
                            },
                            {
                                JumpRow(activeId = jumpPulse, entryId = "astral.stune_prime") {
                                    LabeledSlider(
                                        icon = Icons.Outlined.Speed,
                                        label = stringResource(R.string.astral_stune_prime),
                                        value = stunePrime,
                                        valueText = stunePrime.roundToInt().toString(),
                                        valueRange = 0f..100f,
                                        steps = 100,
                                        commitOnRelease = true,
                                        valueTextOf = { it.roundToInt().toString() },
                                        onValueChange = { viewModel.updateAstralStunePrime(it) }
                                    )
                                }
                            },
                            {
                                JumpRow(activeId = jumpPulse, entryId = "astral.stune_big") {
                                    LabeledSlider(
                                        icon = Icons.Outlined.Speed,
                                        label = stringResource(R.string.astral_stune_big),
                                        value = stuneBig,
                                        valueText = stuneBig.roundToInt().toString(),
                                        valueRange = 0f..100f,
                                        steps = 100,
                                        commitOnRelease = true,
                                        valueTextOf = { it.roundToInt().toString() },
                                        onValueChange = { viewModel.updateAstralStuneBig(it) }
                                    )
                                }
                            }
                        )
                    )
                } else {
                    SectionLoadingIndicator()
                }
            }
        }
    }
}

@Composable
fun AstralOptTopAppBar(
    onBack: () -> Unit,
    scrollBehavior: TopAppBarScrollBehavior
) {
    val colorScheme = MaterialTheme.colorScheme

    Box(
        modifier = Modifier
            .fillMaxWidth()
            .gamepadNotFocusable()
            .appBarFade(colorScheme.surface, scrollBehavior.state.overlappedFraction)
            .statusBarsPadding()
    ) {
        TopAppBar(
            title = {
                Text(
                    text = stringResource(R.string.astralopt_settings),
                    fontWeight = FontWeight.Bold
                )
            },
            navigationIcon = {
                IconButton(onClick = onBack) {
                    Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = stringResource(R.string.cd_back))
                }
            },
            colors = TopAppBarDefaults.topAppBarColors(
                containerColor = Color.Transparent,
                scrolledContainerColor = Color.Transparent
            ),
            scrollBehavior = scrollBehavior,
            windowInsets = WindowInsets(0, 0, 0, 0)
        )
    }
}
