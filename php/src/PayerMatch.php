<?php

namespace Negahi\Pardakht;

/** Whether the order's payer is who paid. */
enum PayerMatch: string
{
    case Yes = 'yes';
    case No = 'no';
    /** Nothing proves it, and nothing speaks against it. */
    case Unknown = 'unknown';
}
