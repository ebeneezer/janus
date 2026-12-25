// SPDX-License-Identifier: GPL-3.0-or-later
import { mount } from 'svelte'
import App from './App.svelte'
import './palette.css'
import './layout.css'
import './controls.css'
import './cards.css'

mount(App, {target: document.getElementById('app')!})
import './panes.css'
import "./tasks.css"
import './responsive.css'
