import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';

document.documentElement.classList.toggle('android', navigator.userAgent.includes('Android'));
mount(App, { target: document.getElementById('app')! });
