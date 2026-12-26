import {type BaboonAdtMemberMeta, type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {ArtifactChange, ArtifactChange_JsonCodec, ArtifactChange_UEBACodec} from './ArtifactChange'
import {PreviousFlow, PreviousFlow_JsonCodec, PreviousFlow_UEBACodec} from './PreviousFlow'
import {TaskLink, TaskLink_JsonCodec, TaskLink_UEBACodec} from './TaskLink'
import {TaskPatch, TaskPatch_JsonCodec, TaskPatch_UEBACodec} from './TaskPatch'

export type EventData = EventData_Creation | EventData_Update | EventData_Transition | EventData_Note | EventData_Log | EventData_Decision | EventData_Archive | EventData_Movement | EventData_Relation | EventData_File | EventData_FlowChange | EventData_Retirement | EventData_Adoption | EventData_Pass

export const EventData = {
    BaboonDomainVersion: '1.0.0',
    BaboonDomainIdentifier: 'ori.api',
    BaboonTypeIdentifier: 'ori.api/:#EventData',
    BaboonSameInVersions: ["1.0.0"],
    BaboonForwardReadable: { "1.0.0": "identical" } as { readonly [version: string]: string },
    BaboonMinReaderVersions: { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" } as { readonly [tier: string]: string },
    BaboonAdtTypeIdentifier: 'ori.api/:#EventData',
    jsonCodec(): EventData_JsonCodec {
        return EventData_JsonCodec.instance
    },
    binCodec(): EventData_UEBACodec {
        return EventData_UEBACodec.instance
    }
} as const

export class EventData_Creation implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Creation' as const;
    private readonly _tags: Array<string> | undefined;
    private readonly _question: string | undefined;
    private readonly _desc: string | undefined;
    private readonly _parent: string | undefined;
    private readonly _options: Array<string> | undefined;
    private readonly _patch: TaskPatch | undefined;

    constructor(tags: Array<string> | undefined, question: string | undefined, desc: string | undefined, parent: string | undefined, options: Array<string> | undefined, patch: TaskPatch | undefined) {
        this._tags = tags
        this._question = question
        this._desc = desc
        this._parent = parent
        this._options = options
        this._patch = patch
    }

    public get tags(): Array<string> | undefined {
        return this._tags;
    }
    public get question(): string | undefined {
        return this._question;
    }
    public get desc(): string | undefined {
        return this._desc;
    }
    public get parent(): string | undefined {
        return this._parent;
    }
    public get options(): Array<string> | undefined {
        return this._options;
    }
    public get patch(): TaskPatch | undefined {
        return this._patch;
    }

    public toJSON(): Record<string, unknown> {
        return {
            tags: this._tags !== undefined ? this._tags : undefined,
            question: this._question !== undefined ? this._question : undefined,
            desc: this._desc !== undefined ? this._desc : undefined,
            parent: this._parent !== undefined ? this._parent : undefined,
            options: this._options !== undefined ? this._options : undefined,
            patch: this._patch !== undefined ? this._patch : undefined
        };
    }

    public with(overrides: {tags?: Array<string> | undefined; question?: string | undefined; desc?: string | undefined; parent?: string | undefined; options?: Array<string> | undefined; patch?: TaskPatch | undefined}): EventData_Creation {
        return new EventData_Creation(
            'tags' in overrides ? overrides.tags! : this._tags,
            'question' in overrides ? overrides.question! : this._question,
            'desc' in overrides ? overrides.desc! : this._desc,
            'parent' in overrides ? overrides.parent! : this._parent,
            'options' in overrides ? overrides.options! : this._options,
            'patch' in overrides ? overrides.patch! : this._patch
        );
    }

    public static fromPlain(obj: {tags: Array<string> | undefined; question: string | undefined; desc: string | undefined; parent: string | undefined; options: Array<string> | undefined; patch: TaskPatch | undefined}): EventData_Creation {
        return new EventData_Creation(
            obj.tags,
            obj.question,
            obj.desc,
            obj.parent,
            obj.options,
            obj.patch
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Creation.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Creation.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Creation'
    public baboonTypeIdentifier() {
        return EventData_Creation.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Creation.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Creation.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Creation.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Creation.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Creation_JsonCodec {
        return EventData_Creation_JsonCodec.instance
    }
    public static binCodec(): EventData_Creation_UEBACodec {
        return EventData_Creation_UEBACodec.instance
    }
}

export class EventData_Creation_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Creation): unknown {
        if (this !== EventData_Creation_JsonCodec.lazyInstance.value) {
          return EventData_Creation_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "tags": value.tags === undefined ? null : Array.from(value.tags),
            "question": value.question === undefined ? null : value.question,
            "desc": value.desc === undefined ? null : value.desc,
            "parent": value.parent === undefined ? null : value.parent,
            "options": value.options === undefined ? null : Array.from(value.options),
            "patch": value.patch === undefined ? null : TaskPatch_JsonCodec.instance.encode(BaboonCodecContext.Default, value.patch),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Creation {
        if (this !== EventData_Creation_JsonCodec .lazyInstance.value) {
            return EventData_Creation_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Creation (
            obj["tags"] === undefined || obj["tags"] === null ? undefined : obj["tags"] === undefined || obj["tags"] === null ? undefined : (obj["tags"] as unknown[]).map(item => item as string),
            obj["question"] === undefined || obj["question"] === null ? undefined : obj["question"] === undefined || obj["question"] === null ? undefined : obj["question"] as string,
            obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] as string,
            obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] as string,
            obj["options"] === undefined || obj["options"] === null ? undefined : obj["options"] === undefined || obj["options"] === null ? undefined : (obj["options"] as unknown[]).map(item => item as string),
            obj["patch"] === undefined || obj["patch"] === null ? undefined : obj["patch"] === undefined || obj["patch"] === null ? undefined : TaskPatch_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["patch"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Creation_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Creation_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Creation'
    public baboonTypeIdentifier() {
        return EventData_Creation_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Creation_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Creation_JsonCodec())
    public static get instance(): EventData_Creation_JsonCodec {
        return EventData_Creation_JsonCodec.lazyInstance.value
    }
}

export class EventData_Creation_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Creation, writer: BaboonBinWriter): void {
        if (this !== EventData_Creation_UEBACodec.lazyInstance.value) {
            EventData_Creation_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.tags === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.tags).length);
                for (const item of value.tags) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.question === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.question);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.desc === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.desc);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.parent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.parent);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.options === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.options).length);
                for (const item of value.options) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.patch === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TaskPatch_UEBACodec.instance.encode(ctx, value.patch, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.tags === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.tags).length);
                for (const item of value.tags) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.question === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.question);
            }
            if (value.desc === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.desc);
            }
            if (value.parent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.parent);
            }
            if (value.options === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.options).length);
                for (const item of value.options) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.patch === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TaskPatch_UEBACodec.instance.encode(ctx, value.patch, writer);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Creation {
        if (this !== EventData_Creation_UEBACodec .lazyInstance.value) {
            return EventData_Creation_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 6);
        if (ctx.useIndices && indexCount !== 6) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const tags = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const question = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const desc = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const parent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const options = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const patch = (BinTools.readByte(reader) === 0 ? undefined : TaskPatch_UEBACodec.instance.decode(ctx, reader));
        return new EventData_Creation(
            tags,
            question,
            desc,
            parent,
            options,
            patch,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Creation_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Creation_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Creation'
    public baboonTypeIdentifier() {
        return EventData_Creation_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Creation_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Creation_UEBACodec())
    public static get instance(): EventData_Creation_UEBACodec {
        return EventData_Creation_UEBACodec.lazyInstance.value
    }
}

export class EventData_Update implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Update' as const;
    private readonly _patch: TaskPatch;
    private readonly _tagsAdded: Array<string> | undefined;
    private readonly _tagsRemoved: Array<string> | undefined;

    constructor(patch: TaskPatch, tagsAdded: Array<string> | undefined, tagsRemoved: Array<string> | undefined) {
        this._patch = patch
        this._tagsAdded = tagsAdded
        this._tagsRemoved = tagsRemoved
    }

    public get patch(): TaskPatch {
        return this._patch;
    }
    public get tagsAdded(): Array<string> | undefined {
        return this._tagsAdded;
    }
    public get tagsRemoved(): Array<string> | undefined {
        return this._tagsRemoved;
    }

    public toJSON(): Record<string, unknown> {
        return {
            patch: this._patch,
            tagsAdded: this._tagsAdded !== undefined ? this._tagsAdded : undefined,
            tagsRemoved: this._tagsRemoved !== undefined ? this._tagsRemoved : undefined
        };
    }

    public with(overrides: {patch?: TaskPatch; tagsAdded?: Array<string> | undefined; tagsRemoved?: Array<string> | undefined}): EventData_Update {
        return new EventData_Update(
            'patch' in overrides ? overrides.patch! : this._patch,
            'tagsAdded' in overrides ? overrides.tagsAdded! : this._tagsAdded,
            'tagsRemoved' in overrides ? overrides.tagsRemoved! : this._tagsRemoved
        );
    }

    public static fromPlain(obj: {patch: TaskPatch; tagsAdded: Array<string> | undefined; tagsRemoved: Array<string> | undefined}): EventData_Update {
        return new EventData_Update(
            obj.patch,
            obj.tagsAdded,
            obj.tagsRemoved
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Update.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Update.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Update'
    public baboonTypeIdentifier() {
        return EventData_Update.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Update.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Update.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Update.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Update.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Update_JsonCodec {
        return EventData_Update_JsonCodec.instance
    }
    public static binCodec(): EventData_Update_UEBACodec {
        return EventData_Update_UEBACodec.instance
    }
}

export class EventData_Update_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Update): unknown {
        if (this !== EventData_Update_JsonCodec.lazyInstance.value) {
          return EventData_Update_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "patch": TaskPatch_JsonCodec.instance.encode(BaboonCodecContext.Default, value.patch),
            "tagsAdded": value.tagsAdded === undefined ? null : Array.from(value.tagsAdded),
            "tagsRemoved": value.tagsRemoved === undefined ? null : Array.from(value.tagsRemoved),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Update {
        if (this !== EventData_Update_JsonCodec .lazyInstance.value) {
            return EventData_Update_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Update (
            TaskPatch_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["patch"]),
            obj["tagsAdded"] === undefined || obj["tagsAdded"] === null ? undefined : obj["tagsAdded"] === undefined || obj["tagsAdded"] === null ? undefined : (obj["tagsAdded"] as unknown[]).map(item => item as string),
            obj["tagsRemoved"] === undefined || obj["tagsRemoved"] === null ? undefined : obj["tagsRemoved"] === undefined || obj["tagsRemoved"] === null ? undefined : (obj["tagsRemoved"] as unknown[]).map(item => item as string),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Update_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Update_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Update'
    public baboonTypeIdentifier() {
        return EventData_Update_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Update_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Update_JsonCodec())
    public static get instance(): EventData_Update_JsonCodec {
        return EventData_Update_JsonCodec.lazyInstance.value
    }
}

export class EventData_Update_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Update, writer: BaboonBinWriter): void {
        if (this !== EventData_Update_UEBACodec.lazyInstance.value) {
            EventData_Update_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                TaskPatch_UEBACodec.instance.encode(ctx, value.patch, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.tagsAdded === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.tagsAdded).length);
                for (const item of value.tagsAdded) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.tagsRemoved === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.tagsRemoved).length);
                for (const item of value.tagsRemoved) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            TaskPatch_UEBACodec.instance.encode(ctx, value.patch, writer);
            if (value.tagsAdded === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.tagsAdded).length);
                for (const item of value.tagsAdded) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.tagsRemoved === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.tagsRemoved).length);
                for (const item of value.tagsRemoved) {
                    BinTools.writeString(writer, item);
                }
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Update {
        if (this !== EventData_Update_UEBACodec .lazyInstance.value) {
            return EventData_Update_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const patch = TaskPatch_UEBACodec.instance.decode(ctx, reader);
        const tagsAdded = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const tagsRemoved = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        return new EventData_Update(
            patch,
            tagsAdded,
            tagsRemoved,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Update_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Update_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Update'
    public baboonTypeIdentifier() {
        return EventData_Update_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Update_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Update_UEBACodec())
    public static get instance(): EventData_Update_UEBACodec {
        return EventData_Update_UEBACodec.lazyInstance.value
    }
}

export class EventData_Transition implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Transition' as const;
    private readonly _patch: TaskPatch | undefined;
    private readonly _tagsAdded: Array<string> | undefined;
    private readonly _tagsRemoved: Array<string> | undefined;

    constructor(patch: TaskPatch | undefined, tagsAdded: Array<string> | undefined, tagsRemoved: Array<string> | undefined) {
        this._patch = patch
        this._tagsAdded = tagsAdded
        this._tagsRemoved = tagsRemoved
    }

    public get patch(): TaskPatch | undefined {
        return this._patch;
    }
    public get tagsAdded(): Array<string> | undefined {
        return this._tagsAdded;
    }
    public get tagsRemoved(): Array<string> | undefined {
        return this._tagsRemoved;
    }

    public toJSON(): Record<string, unknown> {
        return {
            patch: this._patch !== undefined ? this._patch : undefined,
            tagsAdded: this._tagsAdded !== undefined ? this._tagsAdded : undefined,
            tagsRemoved: this._tagsRemoved !== undefined ? this._tagsRemoved : undefined
        };
    }

    public with(overrides: {patch?: TaskPatch | undefined; tagsAdded?: Array<string> | undefined; tagsRemoved?: Array<string> | undefined}): EventData_Transition {
        return new EventData_Transition(
            'patch' in overrides ? overrides.patch! : this._patch,
            'tagsAdded' in overrides ? overrides.tagsAdded! : this._tagsAdded,
            'tagsRemoved' in overrides ? overrides.tagsRemoved! : this._tagsRemoved
        );
    }

    public static fromPlain(obj: {patch: TaskPatch | undefined; tagsAdded: Array<string> | undefined; tagsRemoved: Array<string> | undefined}): EventData_Transition {
        return new EventData_Transition(
            obj.patch,
            obj.tagsAdded,
            obj.tagsRemoved
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Transition.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Transition.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Transition'
    public baboonTypeIdentifier() {
        return EventData_Transition.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Transition.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Transition.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Transition.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Transition.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Transition_JsonCodec {
        return EventData_Transition_JsonCodec.instance
    }
    public static binCodec(): EventData_Transition_UEBACodec {
        return EventData_Transition_UEBACodec.instance
    }
}

export class EventData_Transition_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Transition): unknown {
        if (this !== EventData_Transition_JsonCodec.lazyInstance.value) {
          return EventData_Transition_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "patch": value.patch === undefined ? null : TaskPatch_JsonCodec.instance.encode(BaboonCodecContext.Default, value.patch),
            "tagsAdded": value.tagsAdded === undefined ? null : Array.from(value.tagsAdded),
            "tagsRemoved": value.tagsRemoved === undefined ? null : Array.from(value.tagsRemoved),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Transition {
        if (this !== EventData_Transition_JsonCodec .lazyInstance.value) {
            return EventData_Transition_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Transition (
            obj["patch"] === undefined || obj["patch"] === null ? undefined : obj["patch"] === undefined || obj["patch"] === null ? undefined : TaskPatch_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["patch"]),
            obj["tagsAdded"] === undefined || obj["tagsAdded"] === null ? undefined : obj["tagsAdded"] === undefined || obj["tagsAdded"] === null ? undefined : (obj["tagsAdded"] as unknown[]).map(item => item as string),
            obj["tagsRemoved"] === undefined || obj["tagsRemoved"] === null ? undefined : obj["tagsRemoved"] === undefined || obj["tagsRemoved"] === null ? undefined : (obj["tagsRemoved"] as unknown[]).map(item => item as string),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Transition_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Transition_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Transition'
    public baboonTypeIdentifier() {
        return EventData_Transition_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Transition_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Transition_JsonCodec())
    public static get instance(): EventData_Transition_JsonCodec {
        return EventData_Transition_JsonCodec.lazyInstance.value
    }
}

export class EventData_Transition_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Transition, writer: BaboonBinWriter): void {
        if (this !== EventData_Transition_UEBACodec.lazyInstance.value) {
            EventData_Transition_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.patch === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TaskPatch_UEBACodec.instance.encode(ctx, value.patch, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.tagsAdded === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.tagsAdded).length);
                for (const item of value.tagsAdded) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.tagsRemoved === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.tagsRemoved).length);
                for (const item of value.tagsRemoved) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.patch === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TaskPatch_UEBACodec.instance.encode(ctx, value.patch, writer);
            }
            if (value.tagsAdded === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.tagsAdded).length);
                for (const item of value.tagsAdded) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.tagsRemoved === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.tagsRemoved).length);
                for (const item of value.tagsRemoved) {
                    BinTools.writeString(writer, item);
                }
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Transition {
        if (this !== EventData_Transition_UEBACodec .lazyInstance.value) {
            return EventData_Transition_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const patch = (BinTools.readByte(reader) === 0 ? undefined : TaskPatch_UEBACodec.instance.decode(ctx, reader));
        const tagsAdded = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const tagsRemoved = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        return new EventData_Transition(
            patch,
            tagsAdded,
            tagsRemoved,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Transition_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Transition_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Transition'
    public baboonTypeIdentifier() {
        return EventData_Transition_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Transition_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Transition_UEBACodec())
    public static get instance(): EventData_Transition_UEBACodec {
        return EventData_Transition_UEBACodec.lazyInstance.value
    }
}

export class EventData_Note implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Note' as const;
    private readonly _text: string;

    constructor(text: string) {
        this._text = text
    }

    public get text(): string {
        return this._text;
    }

    public toJSON(): Record<string, unknown> {
        return {
            text: this._text
        };
    }

    public with(overrides: {text?: string}): EventData_Note {
        return new EventData_Note(
            'text' in overrides ? overrides.text! : this._text
        );
    }

    public static fromPlain(obj: {text: string}): EventData_Note {
        return new EventData_Note(
            obj.text
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Note.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Note.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Note'
    public baboonTypeIdentifier() {
        return EventData_Note.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Note.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Note.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Note.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Note.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Note_JsonCodec {
        return EventData_Note_JsonCodec.instance
    }
    public static binCodec(): EventData_Note_UEBACodec {
        return EventData_Note_UEBACodec.instance
    }
}

export class EventData_Note_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Note): unknown {
        if (this !== EventData_Note_JsonCodec.lazyInstance.value) {
          return EventData_Note_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "text": value.text,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Note {
        if (this !== EventData_Note_JsonCodec .lazyInstance.value) {
            return EventData_Note_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Note (
            obj["text"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Note_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Note_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Note'
    public baboonTypeIdentifier() {
        return EventData_Note_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Note_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Note_JsonCodec())
    public static get instance(): EventData_Note_JsonCodec {
        return EventData_Note_JsonCodec.lazyInstance.value
    }
}

export class EventData_Note_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Note, writer: BaboonBinWriter): void {
        if (this !== EventData_Note_UEBACodec.lazyInstance.value) {
            EventData_Note_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.text);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.text);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Note {
        if (this !== EventData_Note_UEBACodec .lazyInstance.value) {
            return EventData_Note_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const text = BinTools.readString(reader);
        return new EventData_Note(
            text,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Note_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Note_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Note'
    public baboonTypeIdentifier() {
        return EventData_Note_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Note_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Note_UEBACodec())
    public static get instance(): EventData_Note_UEBACodec {
        return EventData_Note_UEBACodec.lazyInstance.value
    }
}

export class EventData_Log implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Log' as const;
    private readonly _text: string;

    constructor(text: string) {
        this._text = text
    }

    public get text(): string {
        return this._text;
    }

    public toJSON(): Record<string, unknown> {
        return {
            text: this._text
        };
    }

    public with(overrides: {text?: string}): EventData_Log {
        return new EventData_Log(
            'text' in overrides ? overrides.text! : this._text
        );
    }

    public static fromPlain(obj: {text: string}): EventData_Log {
        return new EventData_Log(
            obj.text
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Log.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Log.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Log'
    public baboonTypeIdentifier() {
        return EventData_Log.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Log.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Log.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Log.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Log.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Log_JsonCodec {
        return EventData_Log_JsonCodec.instance
    }
    public static binCodec(): EventData_Log_UEBACodec {
        return EventData_Log_UEBACodec.instance
    }
}

export class EventData_Log_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Log): unknown {
        if (this !== EventData_Log_JsonCodec.lazyInstance.value) {
          return EventData_Log_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "text": value.text,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Log {
        if (this !== EventData_Log_JsonCodec .lazyInstance.value) {
            return EventData_Log_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Log (
            obj["text"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Log_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Log_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Log'
    public baboonTypeIdentifier() {
        return EventData_Log_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Log_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Log_JsonCodec())
    public static get instance(): EventData_Log_JsonCodec {
        return EventData_Log_JsonCodec.lazyInstance.value
    }
}

export class EventData_Log_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Log, writer: BaboonBinWriter): void {
        if (this !== EventData_Log_UEBACodec.lazyInstance.value) {
            EventData_Log_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.text);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.text);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Log {
        if (this !== EventData_Log_UEBACodec .lazyInstance.value) {
            return EventData_Log_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const text = BinTools.readString(reader);
        return new EventData_Log(
            text,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Log_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Log_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Log'
    public baboonTypeIdentifier() {
        return EventData_Log_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Log_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Log_UEBACodec())
    public static get instance(): EventData_Log_UEBACodec {
        return EventData_Log_UEBACodec.lazyInstance.value
    }
}

export class EventData_Decision implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Decision' as const;
    private readonly _question: string;
    private readonly _answer: string | undefined;
    private readonly _option: bigint | undefined;

    constructor(question: string, answer: string | undefined, option: bigint | undefined) {
        this._question = question
        this._answer = answer
        this._option = option
    }

    public get question(): string {
        return this._question;
    }
    public get answer(): string | undefined {
        return this._answer;
    }
    public get option(): bigint | undefined {
        return this._option;
    }

    public toJSON(): Record<string, unknown> {
        return {
            question: this._question,
            answer: this._answer !== undefined ? this._answer : undefined,
            option: this._option !== undefined ? this._option : undefined
        };
    }

    public with(overrides: {question?: string; answer?: string | undefined; option?: bigint | undefined}): EventData_Decision {
        return new EventData_Decision(
            'question' in overrides ? overrides.question! : this._question,
            'answer' in overrides ? overrides.answer! : this._answer,
            'option' in overrides ? overrides.option! : this._option
        );
    }

    public static fromPlain(obj: {question: string; answer: string | undefined; option: bigint | undefined}): EventData_Decision {
        return new EventData_Decision(
            obj.question,
            obj.answer,
            obj.option
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Decision.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Decision.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Decision'
    public baboonTypeIdentifier() {
        return EventData_Decision.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Decision.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Decision.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Decision.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Decision.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Decision_JsonCodec {
        return EventData_Decision_JsonCodec.instance
    }
    public static binCodec(): EventData_Decision_UEBACodec {
        return EventData_Decision_UEBACodec.instance
    }
}

export class EventData_Decision_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Decision): unknown {
        if (this !== EventData_Decision_JsonCodec.lazyInstance.value) {
          return EventData_Decision_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "question": value.question,
            "answer": value.answer === undefined ? null : value.answer,
            "option": value.option === undefined ? null : value.option.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Decision {
        if (this !== EventData_Decision_JsonCodec .lazyInstance.value) {
            return EventData_Decision_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Decision (
            obj["question"] as string,
            obj["answer"] === undefined || obj["answer"] === null ? undefined : obj["answer"] === undefined || obj["answer"] === null ? undefined : obj["answer"] as string,
            obj["option"] === undefined || obj["option"] === null ? undefined : obj["option"] === undefined || obj["option"] === null ? undefined : BaboonInt64.read(obj["option"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Decision_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Decision_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Decision'
    public baboonTypeIdentifier() {
        return EventData_Decision_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Decision_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Decision_JsonCodec())
    public static get instance(): EventData_Decision_JsonCodec {
        return EventData_Decision_JsonCodec.lazyInstance.value
    }
}

export class EventData_Decision_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Decision, writer: BaboonBinWriter): void {
        if (this !== EventData_Decision_UEBACodec.lazyInstance.value) {
            EventData_Decision_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.question);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answer === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.answer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.option === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.option);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.question);
            if (value.answer === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.answer);
            }
            if (value.option === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.option);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Decision {
        if (this !== EventData_Decision_UEBACodec .lazyInstance.value) {
            return EventData_Decision_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const question = BinTools.readString(reader);
        const answer = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const option = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        return new EventData_Decision(
            question,
            answer,
            option,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Decision_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Decision_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Decision'
    public baboonTypeIdentifier() {
        return EventData_Decision_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Decision_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Decision_UEBACodec())
    public static get instance(): EventData_Decision_UEBACodec {
        return EventData_Decision_UEBACodec.lazyInstance.value
    }
}

export class EventData_Archive implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Archive' as const;
    private readonly _root: string | undefined;
    private readonly _disposition: string | undefined;

    constructor(root: string | undefined, disposition: string | undefined) {
        this._root = root
        this._disposition = disposition
    }

    public get root(): string | undefined {
        return this._root;
    }
    public get disposition(): string | undefined {
        return this._disposition;
    }

    public toJSON(): Record<string, unknown> {
        return {
            root: this._root !== undefined ? this._root : undefined,
            disposition: this._disposition !== undefined ? this._disposition : undefined
        };
    }

    public with(overrides: {root?: string | undefined; disposition?: string | undefined}): EventData_Archive {
        return new EventData_Archive(
            'root' in overrides ? overrides.root! : this._root,
            'disposition' in overrides ? overrides.disposition! : this._disposition
        );
    }

    public static fromPlain(obj: {root: string | undefined; disposition: string | undefined}): EventData_Archive {
        return new EventData_Archive(
            obj.root,
            obj.disposition
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Archive.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Archive.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Archive'
    public baboonTypeIdentifier() {
        return EventData_Archive.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Archive.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Archive.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Archive.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Archive.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Archive_JsonCodec {
        return EventData_Archive_JsonCodec.instance
    }
    public static binCodec(): EventData_Archive_UEBACodec {
        return EventData_Archive_UEBACodec.instance
    }
}

export class EventData_Archive_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Archive): unknown {
        if (this !== EventData_Archive_JsonCodec.lazyInstance.value) {
          return EventData_Archive_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "root": value.root === undefined ? null : value.root,
            "disposition": value.disposition === undefined ? null : value.disposition,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Archive {
        if (this !== EventData_Archive_JsonCodec .lazyInstance.value) {
            return EventData_Archive_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Archive (
            obj["root"] === undefined || obj["root"] === null ? undefined : obj["root"] === undefined || obj["root"] === null ? undefined : obj["root"] as string,
            obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Archive_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Archive_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Archive'
    public baboonTypeIdentifier() {
        return EventData_Archive_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Archive_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Archive_JsonCodec())
    public static get instance(): EventData_Archive_JsonCodec {
        return EventData_Archive_JsonCodec.lazyInstance.value
    }
}

export class EventData_Archive_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Archive, writer: BaboonBinWriter): void {
        if (this !== EventData_Archive_UEBACodec.lazyInstance.value) {
            EventData_Archive_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.root === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.root);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.disposition === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.disposition);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.root === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.root);
            }
            if (value.disposition === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.disposition);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Archive {
        if (this !== EventData_Archive_UEBACodec .lazyInstance.value) {
            return EventData_Archive_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const root = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const disposition = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new EventData_Archive(
            root,
            disposition,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Archive_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Archive_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Archive'
    public baboonTypeIdentifier() {
        return EventData_Archive_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Archive_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Archive_UEBACodec())
    public static get instance(): EventData_Archive_UEBACodec {
        return EventData_Archive_UEBACodec.lazyInstance.value
    }
}

export class EventData_Movement implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Movement' as const;
    private readonly _id: string | undefined;
    private readonly _sourceProject: string | undefined;
    private readonly _sourceId: string | undefined;
    private readonly _destinationProject: string | undefined;
    private readonly _destinationId: string | undefined;
    private readonly _sourceParent: string | undefined;
    private readonly _destinationParent: string | undefined;

    constructor(id: string | undefined, sourceProject: string | undefined, sourceId: string | undefined, destinationProject: string | undefined, destinationId: string | undefined, sourceParent: string | undefined, destinationParent: string | undefined) {
        this._id = id
        this._sourceProject = sourceProject
        this._sourceId = sourceId
        this._destinationProject = destinationProject
        this._destinationId = destinationId
        this._sourceParent = sourceParent
        this._destinationParent = destinationParent
    }

    public get id(): string | undefined {
        return this._id;
    }
    public get sourceProject(): string | undefined {
        return this._sourceProject;
    }
    public get sourceId(): string | undefined {
        return this._sourceId;
    }
    public get destinationProject(): string | undefined {
        return this._destinationProject;
    }
    public get destinationId(): string | undefined {
        return this._destinationId;
    }
    public get sourceParent(): string | undefined {
        return this._sourceParent;
    }
    public get destinationParent(): string | undefined {
        return this._destinationParent;
    }

    public toJSON(): Record<string, unknown> {
        return {
            id: this._id !== undefined ? this._id : undefined,
            sourceProject: this._sourceProject !== undefined ? this._sourceProject : undefined,
            sourceId: this._sourceId !== undefined ? this._sourceId : undefined,
            destinationProject: this._destinationProject !== undefined ? this._destinationProject : undefined,
            destinationId: this._destinationId !== undefined ? this._destinationId : undefined,
            sourceParent: this._sourceParent !== undefined ? this._sourceParent : undefined,
            destinationParent: this._destinationParent !== undefined ? this._destinationParent : undefined
        };
    }

    public with(overrides: {id?: string | undefined; sourceProject?: string | undefined; sourceId?: string | undefined; destinationProject?: string | undefined; destinationId?: string | undefined; sourceParent?: string | undefined; destinationParent?: string | undefined}): EventData_Movement {
        return new EventData_Movement(
            'id' in overrides ? overrides.id! : this._id,
            'sourceProject' in overrides ? overrides.sourceProject! : this._sourceProject,
            'sourceId' in overrides ? overrides.sourceId! : this._sourceId,
            'destinationProject' in overrides ? overrides.destinationProject! : this._destinationProject,
            'destinationId' in overrides ? overrides.destinationId! : this._destinationId,
            'sourceParent' in overrides ? overrides.sourceParent! : this._sourceParent,
            'destinationParent' in overrides ? overrides.destinationParent! : this._destinationParent
        );
    }

    public static fromPlain(obj: {id: string | undefined; sourceProject: string | undefined; sourceId: string | undefined; destinationProject: string | undefined; destinationId: string | undefined; sourceParent: string | undefined; destinationParent: string | undefined}): EventData_Movement {
        return new EventData_Movement(
            obj.id,
            obj.sourceProject,
            obj.sourceId,
            obj.destinationProject,
            obj.destinationId,
            obj.sourceParent,
            obj.destinationParent
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Movement.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Movement.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Movement'
    public baboonTypeIdentifier() {
        return EventData_Movement.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Movement.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Movement.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Movement.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Movement.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Movement_JsonCodec {
        return EventData_Movement_JsonCodec.instance
    }
    public static binCodec(): EventData_Movement_UEBACodec {
        return EventData_Movement_UEBACodec.instance
    }
}

export class EventData_Movement_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Movement): unknown {
        if (this !== EventData_Movement_JsonCodec.lazyInstance.value) {
          return EventData_Movement_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "id": value.id === undefined ? null : value.id,
            "sourceProject": value.sourceProject === undefined ? null : value.sourceProject,
            "sourceId": value.sourceId === undefined ? null : value.sourceId,
            "destinationProject": value.destinationProject === undefined ? null : value.destinationProject,
            "destinationId": value.destinationId === undefined ? null : value.destinationId,
            "sourceParent": value.sourceParent === undefined ? null : value.sourceParent,
            "destinationParent": value.destinationParent === undefined ? null : value.destinationParent,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Movement {
        if (this !== EventData_Movement_JsonCodec .lazyInstance.value) {
            return EventData_Movement_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Movement (
            obj["id"] === undefined || obj["id"] === null ? undefined : obj["id"] === undefined || obj["id"] === null ? undefined : obj["id"] as string,
            obj["sourceProject"] === undefined || obj["sourceProject"] === null ? undefined : obj["sourceProject"] === undefined || obj["sourceProject"] === null ? undefined : obj["sourceProject"] as string,
            obj["sourceId"] === undefined || obj["sourceId"] === null ? undefined : obj["sourceId"] === undefined || obj["sourceId"] === null ? undefined : obj["sourceId"] as string,
            obj["destinationProject"] === undefined || obj["destinationProject"] === null ? undefined : obj["destinationProject"] === undefined || obj["destinationProject"] === null ? undefined : obj["destinationProject"] as string,
            obj["destinationId"] === undefined || obj["destinationId"] === null ? undefined : obj["destinationId"] === undefined || obj["destinationId"] === null ? undefined : obj["destinationId"] as string,
            obj["sourceParent"] === undefined || obj["sourceParent"] === null ? undefined : obj["sourceParent"] === undefined || obj["sourceParent"] === null ? undefined : obj["sourceParent"] as string,
            obj["destinationParent"] === undefined || obj["destinationParent"] === null ? undefined : obj["destinationParent"] === undefined || obj["destinationParent"] === null ? undefined : obj["destinationParent"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Movement_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Movement_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Movement'
    public baboonTypeIdentifier() {
        return EventData_Movement_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Movement_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Movement_JsonCodec())
    public static get instance(): EventData_Movement_JsonCodec {
        return EventData_Movement_JsonCodec.lazyInstance.value
    }
}

export class EventData_Movement_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Movement, writer: BaboonBinWriter): void {
        if (this !== EventData_Movement_UEBACodec.lazyInstance.value) {
            EventData_Movement_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.id === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.id);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.sourceProject === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.sourceProject);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.sourceId === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.sourceId);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.destinationProject === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.destinationProject);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.destinationId === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.destinationId);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.sourceParent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.sourceParent);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.destinationParent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.destinationParent);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.id === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.id);
            }
            if (value.sourceProject === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.sourceProject);
            }
            if (value.sourceId === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.sourceId);
            }
            if (value.destinationProject === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.destinationProject);
            }
            if (value.destinationId === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.destinationId);
            }
            if (value.sourceParent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.sourceParent);
            }
            if (value.destinationParent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.destinationParent);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Movement {
        if (this !== EventData_Movement_UEBACodec .lazyInstance.value) {
            return EventData_Movement_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 7);
        if (ctx.useIndices && indexCount !== 7) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const id = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const sourceProject = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const sourceId = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const destinationProject = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const destinationId = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const sourceParent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const destinationParent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new EventData_Movement(
            id,
            sourceProject,
            sourceId,
            destinationProject,
            destinationId,
            sourceParent,
            destinationParent,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Movement_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Movement_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Movement'
    public baboonTypeIdentifier() {
        return EventData_Movement_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Movement_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Movement_UEBACodec())
    public static get instance(): EventData_Movement_UEBACodec {
        return EventData_Movement_UEBACodec.lazyInstance.value
    }
}

export class EventData_Relation implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Relation' as const;
    private readonly _link: TaskLink;

    constructor(link: TaskLink) {
        this._link = link
    }

    public get link(): TaskLink {
        return this._link;
    }

    public toJSON(): Record<string, unknown> {
        return {
            link: this._link
        };
    }

    public with(overrides: {link?: TaskLink}): EventData_Relation {
        return new EventData_Relation(
            'link' in overrides ? overrides.link! : this._link
        );
    }

    public static fromPlain(obj: {link: TaskLink}): EventData_Relation {
        return new EventData_Relation(
            obj.link
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Relation.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Relation.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Relation'
    public baboonTypeIdentifier() {
        return EventData_Relation.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Relation.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Relation.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Relation.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Relation.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Relation_JsonCodec {
        return EventData_Relation_JsonCodec.instance
    }
    public static binCodec(): EventData_Relation_UEBACodec {
        return EventData_Relation_UEBACodec.instance
    }
}

export class EventData_Relation_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Relation): unknown {
        if (this !== EventData_Relation_JsonCodec.lazyInstance.value) {
          return EventData_Relation_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "link": TaskLink_JsonCodec.instance.encode(BaboonCodecContext.Default, value.link),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Relation {
        if (this !== EventData_Relation_JsonCodec .lazyInstance.value) {
            return EventData_Relation_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Relation (
            TaskLink_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["link"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Relation_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Relation_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Relation'
    public baboonTypeIdentifier() {
        return EventData_Relation_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Relation_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Relation_JsonCodec())
    public static get instance(): EventData_Relation_JsonCodec {
        return EventData_Relation_JsonCodec.lazyInstance.value
    }
}

export class EventData_Relation_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Relation, writer: BaboonBinWriter): void {
        if (this !== EventData_Relation_UEBACodec.lazyInstance.value) {
            EventData_Relation_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                TaskLink_UEBACodec.instance.encode(ctx, value.link, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            TaskLink_UEBACodec.instance.encode(ctx, value.link, writer);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Relation {
        if (this !== EventData_Relation_UEBACodec .lazyInstance.value) {
            return EventData_Relation_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const link = TaskLink_UEBACodec.instance.decode(ctx, reader);
        return new EventData_Relation(
            link,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Relation_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Relation_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Relation'
    public baboonTypeIdentifier() {
        return EventData_Relation_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Relation_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Relation_UEBACodec())
    public static get instance(): EventData_Relation_UEBACodec {
        return EventData_Relation_UEBACodec.lazyInstance.value
    }
}

export class EventData_File implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#File' as const;
    private readonly _artifactChange: ArtifactChange;

    constructor(artifactChange: ArtifactChange) {
        this._artifactChange = artifactChange
    }

    public get artifactChange(): ArtifactChange {
        return this._artifactChange;
    }

    public toJSON(): Record<string, unknown> {
        return {
            artifactChange: this._artifactChange
        };
    }

    public with(overrides: {artifactChange?: ArtifactChange}): EventData_File {
        return new EventData_File(
            'artifactChange' in overrides ? overrides.artifactChange! : this._artifactChange
        );
    }

    public static fromPlain(obj: {artifactChange: ArtifactChange}): EventData_File {
        return new EventData_File(
            obj.artifactChange
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_File.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_File.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#File'
    public baboonTypeIdentifier() {
        return EventData_File.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_File.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_File.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_File.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_File.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_File_JsonCodec {
        return EventData_File_JsonCodec.instance
    }
    public static binCodec(): EventData_File_UEBACodec {
        return EventData_File_UEBACodec.instance
    }
}

export class EventData_File_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_File): unknown {
        if (this !== EventData_File_JsonCodec.lazyInstance.value) {
          return EventData_File_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "artifactChange": ArtifactChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.artifactChange),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_File {
        if (this !== EventData_File_JsonCodec .lazyInstance.value) {
            return EventData_File_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_File (
            ArtifactChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["artifactChange"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_File_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_File_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#File'
    public baboonTypeIdentifier() {
        return EventData_File_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_File_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_File_JsonCodec())
    public static get instance(): EventData_File_JsonCodec {
        return EventData_File_JsonCodec.lazyInstance.value
    }
}

export class EventData_File_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_File, writer: BaboonBinWriter): void {
        if (this !== EventData_File_UEBACodec.lazyInstance.value) {
            EventData_File_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                ArtifactChange_UEBACodec.instance.encode(ctx, value.artifactChange, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            ArtifactChange_UEBACodec.instance.encode(ctx, value.artifactChange, writer);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_File {
        if (this !== EventData_File_UEBACodec .lazyInstance.value) {
            return EventData_File_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const artifactChange = ArtifactChange_UEBACodec.instance.decode(ctx, reader);
        return new EventData_File(
            artifactChange,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_File_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_File_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#File'
    public baboonTypeIdentifier() {
        return EventData_File_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_File_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_File_UEBACodec())
    public static get instance(): EventData_File_UEBACodec {
        return EventData_File_UEBACodec.lazyInstance.value
    }
}

export class EventData_FlowChange implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#FlowChange' as const;
    private readonly _instance: bigint | undefined;
    private readonly _previousState: string | undefined;
    private readonly _state: string | undefined;
    private readonly _previous: PreviousFlow | undefined;
    private readonly _result: string | undefined;
    private readonly _checkpoint: string | undefined;
    private readonly _outcome: string | undefined;
    private readonly _waitKey: string | undefined;

    constructor(instance: bigint | undefined, previousState: string | undefined, state: string | undefined, previous: PreviousFlow | undefined, result: string | undefined, checkpoint: string | undefined, outcome: string | undefined, waitKey: string | undefined) {
        this._instance = instance
        this._previousState = previousState
        this._state = state
        this._previous = previous
        this._result = result
        this._checkpoint = checkpoint
        this._outcome = outcome
        this._waitKey = waitKey
    }

    public get instance(): bigint | undefined {
        return this._instance;
    }
    public get previousState(): string | undefined {
        return this._previousState;
    }
    public get state(): string | undefined {
        return this._state;
    }
    public get previous(): PreviousFlow | undefined {
        return this._previous;
    }
    public get result(): string | undefined {
        return this._result;
    }
    public get checkpoint(): string | undefined {
        return this._checkpoint;
    }
    public get outcome(): string | undefined {
        return this._outcome;
    }
    public get waitKey(): string | undefined {
        return this._waitKey;
    }

    public toJSON(): Record<string, unknown> {
        return {
            instance: this._instance !== undefined ? this._instance : undefined,
            previousState: this._previousState !== undefined ? this._previousState : undefined,
            state: this._state !== undefined ? this._state : undefined,
            previous: this._previous !== undefined ? this._previous : undefined,
            result: this._result !== undefined ? this._result : undefined,
            checkpoint: this._checkpoint !== undefined ? this._checkpoint : undefined,
            outcome: this._outcome !== undefined ? this._outcome : undefined,
            waitKey: this._waitKey !== undefined ? this._waitKey : undefined
        };
    }

    public with(overrides: {instance?: bigint | undefined; previousState?: string | undefined; state?: string | undefined; previous?: PreviousFlow | undefined; result?: string | undefined; checkpoint?: string | undefined; outcome?: string | undefined; waitKey?: string | undefined}): EventData_FlowChange {
        return new EventData_FlowChange(
            'instance' in overrides ? overrides.instance! : this._instance,
            'previousState' in overrides ? overrides.previousState! : this._previousState,
            'state' in overrides ? overrides.state! : this._state,
            'previous' in overrides ? overrides.previous! : this._previous,
            'result' in overrides ? overrides.result! : this._result,
            'checkpoint' in overrides ? overrides.checkpoint! : this._checkpoint,
            'outcome' in overrides ? overrides.outcome! : this._outcome,
            'waitKey' in overrides ? overrides.waitKey! : this._waitKey
        );
    }

    public static fromPlain(obj: {instance: bigint | undefined; previousState: string | undefined; state: string | undefined; previous: PreviousFlow | undefined; result: string | undefined; checkpoint: string | undefined; outcome: string | undefined; waitKey: string | undefined}): EventData_FlowChange {
        return new EventData_FlowChange(
            obj.instance,
            obj.previousState,
            obj.state,
            obj.previous,
            obj.result,
            obj.checkpoint,
            obj.outcome,
            obj.waitKey
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_FlowChange.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_FlowChange.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#FlowChange'
    public baboonTypeIdentifier() {
        return EventData_FlowChange.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_FlowChange.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_FlowChange.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_FlowChange.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_FlowChange.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_FlowChange_JsonCodec {
        return EventData_FlowChange_JsonCodec.instance
    }
    public static binCodec(): EventData_FlowChange_UEBACodec {
        return EventData_FlowChange_UEBACodec.instance
    }
}

export class EventData_FlowChange_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_FlowChange): unknown {
        if (this !== EventData_FlowChange_JsonCodec.lazyInstance.value) {
          return EventData_FlowChange_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "instance": value.instance === undefined ? null : value.instance.toString(),
            "previousState": value.previousState === undefined ? null : value.previousState,
            "state": value.state === undefined ? null : value.state,
            "previous": value.previous === undefined ? null : PreviousFlow_JsonCodec.instance.encode(BaboonCodecContext.Default, value.previous),
            "result": value.result === undefined ? null : value.result,
            "checkpoint": value.checkpoint === undefined ? null : value.checkpoint,
            "outcome": value.outcome === undefined ? null : value.outcome,
            "waitKey": value.waitKey === undefined ? null : value.waitKey,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_FlowChange {
        if (this !== EventData_FlowChange_JsonCodec .lazyInstance.value) {
            return EventData_FlowChange_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_FlowChange (
            obj["instance"] === undefined || obj["instance"] === null ? undefined : obj["instance"] === undefined || obj["instance"] === null ? undefined : BaboonInt64.read(obj["instance"], "i64/u64"),
            obj["previousState"] === undefined || obj["previousState"] === null ? undefined : obj["previousState"] === undefined || obj["previousState"] === null ? undefined : obj["previousState"] as string,
            obj["state"] === undefined || obj["state"] === null ? undefined : obj["state"] === undefined || obj["state"] === null ? undefined : obj["state"] as string,
            obj["previous"] === undefined || obj["previous"] === null ? undefined : obj["previous"] === undefined || obj["previous"] === null ? undefined : PreviousFlow_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["previous"]),
            obj["result"] === undefined || obj["result"] === null ? undefined : obj["result"] === undefined || obj["result"] === null ? undefined : obj["result"] as string,
            obj["checkpoint"] === undefined || obj["checkpoint"] === null ? undefined : obj["checkpoint"] === undefined || obj["checkpoint"] === null ? undefined : obj["checkpoint"] as string,
            obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] as string,
            obj["waitKey"] === undefined || obj["waitKey"] === null ? undefined : obj["waitKey"] === undefined || obj["waitKey"] === null ? undefined : obj["waitKey"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_FlowChange_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_FlowChange_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#FlowChange'
    public baboonTypeIdentifier() {
        return EventData_FlowChange_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_FlowChange_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_FlowChange_JsonCodec())
    public static get instance(): EventData_FlowChange_JsonCodec {
        return EventData_FlowChange_JsonCodec.lazyInstance.value
    }
}

export class EventData_FlowChange_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_FlowChange, writer: BaboonBinWriter): void {
        if (this !== EventData_FlowChange_UEBACodec.lazyInstance.value) {
            EventData_FlowChange_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.instance === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.instance);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.previousState === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.previousState);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.state === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.state);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.previous === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                PreviousFlow_UEBACodec.instance.encode(ctx, value.previous, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.result === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.result);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.checkpoint === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.checkpoint);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.outcome === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.outcome);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.waitKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.waitKey);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.instance === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.instance);
            }
            if (value.previousState === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.previousState);
            }
            if (value.state === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.state);
            }
            if (value.previous === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                PreviousFlow_UEBACodec.instance.encode(ctx, value.previous, writer);
            }
            if (value.result === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.result);
            }
            if (value.checkpoint === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.checkpoint);
            }
            if (value.outcome === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.outcome);
            }
            if (value.waitKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.waitKey);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_FlowChange {
        if (this !== EventData_FlowChange_UEBACodec .lazyInstance.value) {
            return EventData_FlowChange_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 8);
        if (ctx.useIndices && indexCount !== 8) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const instance = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const previousState = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const state = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const previous = (BinTools.readByte(reader) === 0 ? undefined : PreviousFlow_UEBACodec.instance.decode(ctx, reader));
        const result = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const checkpoint = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const outcome = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const waitKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new EventData_FlowChange(
            instance,
            previousState,
            state,
            previous,
            result,
            checkpoint,
            outcome,
            waitKey,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_FlowChange_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_FlowChange_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#FlowChange'
    public baboonTypeIdentifier() {
        return EventData_FlowChange_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_FlowChange_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_FlowChange_UEBACodec())
    public static get instance(): EventData_FlowChange_UEBACodec {
        return EventData_FlowChange_UEBACodec.lazyInstance.value
    }
}

export class EventData_Retirement implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Retirement' as const;
    private readonly _retiredInstance: bigint;
    private readonly _root: string;

    constructor(retiredInstance: bigint, root: string) {
        this._retiredInstance = retiredInstance
        this._root = root
    }

    public get retiredInstance(): bigint {
        return this._retiredInstance;
    }
    public get root(): string {
        return this._root;
    }

    public toJSON(): Record<string, unknown> {
        return {
            retiredInstance: this._retiredInstance,
            root: this._root
        };
    }

    public with(overrides: {retiredInstance?: bigint; root?: string}): EventData_Retirement {
        return new EventData_Retirement(
            'retiredInstance' in overrides ? overrides.retiredInstance! : this._retiredInstance,
            'root' in overrides ? overrides.root! : this._root
        );
    }

    public static fromPlain(obj: {retiredInstance: bigint; root: string}): EventData_Retirement {
        return new EventData_Retirement(
            obj.retiredInstance,
            obj.root
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Retirement.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Retirement.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Retirement'
    public baboonTypeIdentifier() {
        return EventData_Retirement.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Retirement.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Retirement.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Retirement.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Retirement.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Retirement_JsonCodec {
        return EventData_Retirement_JsonCodec.instance
    }
    public static binCodec(): EventData_Retirement_UEBACodec {
        return EventData_Retirement_UEBACodec.instance
    }
}

export class EventData_Retirement_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Retirement): unknown {
        if (this !== EventData_Retirement_JsonCodec.lazyInstance.value) {
          return EventData_Retirement_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "retiredInstance": value.retiredInstance.toString(),
            "root": value.root,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Retirement {
        if (this !== EventData_Retirement_JsonCodec .lazyInstance.value) {
            return EventData_Retirement_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Retirement (
            BaboonInt64.read(obj["retiredInstance"], "i64/u64"),
            obj["root"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Retirement_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Retirement_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Retirement'
    public baboonTypeIdentifier() {
        return EventData_Retirement_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Retirement_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Retirement_JsonCodec())
    public static get instance(): EventData_Retirement_JsonCodec {
        return EventData_Retirement_JsonCodec.lazyInstance.value
    }
}

export class EventData_Retirement_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Retirement, writer: BaboonBinWriter): void {
        if (this !== EventData_Retirement_UEBACodec.lazyInstance.value) {
            EventData_Retirement_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.retiredInstance);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.root);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.retiredInstance);
            BinTools.writeString(writer, value.root);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Retirement {
        if (this !== EventData_Retirement_UEBACodec .lazyInstance.value) {
            return EventData_Retirement_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const retiredInstance = BinTools.readI64(reader);
        const root = BinTools.readString(reader);
        return new EventData_Retirement(
            retiredInstance,
            root,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Retirement_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Retirement_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Retirement'
    public baboonTypeIdentifier() {
        return EventData_Retirement_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Retirement_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Retirement_UEBACodec())
    public static get instance(): EventData_Retirement_UEBACodec {
        return EventData_Retirement_UEBACodec.lazyInstance.value
    }
}

export class EventData_Adoption implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Adoption' as const;
    private readonly _adopted: bigint;
    private readonly _cap: bigint | undefined;
    private readonly _deadline: string | undefined;

    constructor(adopted: bigint, cap: bigint | undefined, deadline: string | undefined) {
        this._adopted = adopted
        this._cap = cap
        this._deadline = deadline
    }

    public get adopted(): bigint {
        return this._adopted;
    }
    public get cap(): bigint | undefined {
        return this._cap;
    }
    public get deadline(): string | undefined {
        return this._deadline;
    }

    public toJSON(): Record<string, unknown> {
        return {
            adopted: this._adopted,
            cap: this._cap !== undefined ? this._cap : undefined,
            deadline: this._deadline !== undefined ? this._deadline : undefined
        };
    }

    public with(overrides: {adopted?: bigint; cap?: bigint | undefined; deadline?: string | undefined}): EventData_Adoption {
        return new EventData_Adoption(
            'adopted' in overrides ? overrides.adopted! : this._adopted,
            'cap' in overrides ? overrides.cap! : this._cap,
            'deadline' in overrides ? overrides.deadline! : this._deadline
        );
    }

    public static fromPlain(obj: {adopted: bigint; cap: bigint | undefined; deadline: string | undefined}): EventData_Adoption {
        return new EventData_Adoption(
            obj.adopted,
            obj.cap,
            obj.deadline
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Adoption.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Adoption.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Adoption'
    public baboonTypeIdentifier() {
        return EventData_Adoption.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Adoption.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Adoption.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Adoption.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Adoption.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Adoption_JsonCodec {
        return EventData_Adoption_JsonCodec.instance
    }
    public static binCodec(): EventData_Adoption_UEBACodec {
        return EventData_Adoption_UEBACodec.instance
    }
}

export class EventData_Adoption_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Adoption): unknown {
        if (this !== EventData_Adoption_JsonCodec.lazyInstance.value) {
          return EventData_Adoption_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "adopted": value.adopted.toString(),
            "cap": value.cap === undefined ? null : value.cap.toString(),
            "deadline": value.deadline === undefined ? null : value.deadline,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Adoption {
        if (this !== EventData_Adoption_JsonCodec .lazyInstance.value) {
            return EventData_Adoption_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Adoption (
            BaboonInt64.read(obj["adopted"], "i64/u64"),
            obj["cap"] === undefined || obj["cap"] === null ? undefined : obj["cap"] === undefined || obj["cap"] === null ? undefined : BaboonInt64.read(obj["cap"], "i64/u64"),
            obj["deadline"] === undefined || obj["deadline"] === null ? undefined : obj["deadline"] === undefined || obj["deadline"] === null ? undefined : obj["deadline"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Adoption_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Adoption_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Adoption'
    public baboonTypeIdentifier() {
        return EventData_Adoption_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Adoption_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Adoption_JsonCodec())
    public static get instance(): EventData_Adoption_JsonCodec {
        return EventData_Adoption_JsonCodec.lazyInstance.value
    }
}

export class EventData_Adoption_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Adoption, writer: BaboonBinWriter): void {
        if (this !== EventData_Adoption_UEBACodec.lazyInstance.value) {
            EventData_Adoption_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.adopted);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.cap === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.cap);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.deadline === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.deadline);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.adopted);
            if (value.cap === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.cap);
            }
            if (value.deadline === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.deadline);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Adoption {
        if (this !== EventData_Adoption_UEBACodec .lazyInstance.value) {
            return EventData_Adoption_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const adopted = BinTools.readI64(reader);
        const cap = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const deadline = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new EventData_Adoption(
            adopted,
            cap,
            deadline,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Adoption_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Adoption_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Adoption'
    public baboonTypeIdentifier() {
        return EventData_Adoption_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Adoption_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Adoption_UEBACodec())
    public static get instance(): EventData_Adoption_UEBACodec {
        return EventData_Adoption_UEBACodec.lazyInstance.value
    }
}

export class EventData_Pass implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#EventData]#Pass' as const;
    private readonly _key: string;
    private readonly _round: bigint;
    private readonly _assignment: string;
    private readonly _outcome: string | undefined;

    constructor(key: string, round: bigint, assignment: string, outcome: string | undefined) {
        this._key = key
        this._round = round
        this._assignment = assignment
        this._outcome = outcome
    }

    public get key(): string {
        return this._key;
    }
    public get round(): bigint {
        return this._round;
    }
    public get assignment(): string {
        return this._assignment;
    }
    public get outcome(): string | undefined {
        return this._outcome;
    }

    public toJSON(): Record<string, unknown> {
        return {
            key: this._key,
            round: this._round,
            assignment: this._assignment,
            outcome: this._outcome !== undefined ? this._outcome : undefined
        };
    }

    public with(overrides: {key?: string; round?: bigint; assignment?: string; outcome?: string | undefined}): EventData_Pass {
        return new EventData_Pass(
            'key' in overrides ? overrides.key! : this._key,
            'round' in overrides ? overrides.round! : this._round,
            'assignment' in overrides ? overrides.assignment! : this._assignment,
            'outcome' in overrides ? overrides.outcome! : this._outcome
        );
    }

    public static fromPlain(obj: {key: string; round: bigint; assignment: string; outcome: string | undefined}): EventData_Pass {
        return new EventData_Pass(
            obj.key,
            obj.round,
            obj.assignment,
            obj.outcome
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Pass.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Pass.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Pass'
    public baboonTypeIdentifier() {
        return EventData_Pass.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return EventData_Pass.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return EventData_Pass.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return EventData_Pass.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Pass.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): EventData_Pass_JsonCodec {
        return EventData_Pass_JsonCodec.instance
    }
    public static binCodec(): EventData_Pass_UEBACodec {
        return EventData_Pass_UEBACodec.instance
    }
}

export class EventData_Pass_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Pass): unknown {
        if (this !== EventData_Pass_JsonCodec.lazyInstance.value) {
          return EventData_Pass_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "key": value.key,
            "round": value.round.toString(),
            "assignment": value.assignment,
            "outcome": value.outcome === undefined ? null : value.outcome,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData_Pass {
        if (this !== EventData_Pass_JsonCodec .lazyInstance.value) {
            return EventData_Pass_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new EventData_Pass (
            obj["key"] as string,
            BaboonInt64.read(obj["round"], "i64/u64"),
            obj["assignment"] as string,
            obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Pass_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Pass_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Pass'
    public baboonTypeIdentifier() {
        return EventData_Pass_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Pass_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Pass_JsonCodec())
    public static get instance(): EventData_Pass_JsonCodec {
        return EventData_Pass_JsonCodec.lazyInstance.value
    }
}

export class EventData_Pass_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData_Pass, writer: BaboonBinWriter): void {
        if (this !== EventData_Pass_UEBACodec.lazyInstance.value) {
            EventData_Pass_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.key);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.round);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.assignment);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.outcome === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.outcome);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.key);
            BinTools.writeI64(writer, value.round);
            BinTools.writeString(writer, value.assignment);
            if (value.outcome === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.outcome);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Pass {
        if (this !== EventData_Pass_UEBACodec .lazyInstance.value) {
            return EventData_Pass_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const key = BinTools.readString(reader);
        const round = BinTools.readI64(reader);
        const assignment = BinTools.readString(reader);
        const outcome = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new EventData_Pass(
            key,
            round,
            assignment,
            outcome,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_Pass_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_Pass_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#EventData]#Pass'
    public baboonTypeIdentifier() {
        return EventData_Pass_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_Pass_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_Pass_UEBACodec())
    public static get instance(): EventData_Pass_UEBACodec {
        return EventData_Pass_UEBACodec.lazyInstance.value
    }
}


export class EventData_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: EventData): unknown {
        if (this !== EventData_JsonCodec.lazyInstance.value) {
          return EventData_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        if (value instanceof EventData_Creation) {
                return { "Creation": EventData_Creation_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Update) {
                return { "Update": EventData_Update_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Transition) {
                return { "Transition": EventData_Transition_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Note) {
                return { "Note": EventData_Note_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Log) {
                return { "Log": EventData_Log_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Decision) {
                return { "Decision": EventData_Decision_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Archive) {
                return { "Archive": EventData_Archive_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Movement) {
                return { "Movement": EventData_Movement_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Relation) {
                return { "Relation": EventData_Relation_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_File) {
                return { "File": EventData_File_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_FlowChange) {
                return { "FlowChange": EventData_FlowChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Retirement) {
                return { "Retirement": EventData_Retirement_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Adoption) {
                return { "Adoption": EventData_Adoption_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof EventData_Pass) {
                return { "Pass": EventData_Pass_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
        throw new Error("Unhandled ADT branch: " + (value as {constructor?: {name?: string}}).constructor?.name);
    }
    public decode(ctx: BaboonCodecContext, json: unknown): EventData {
        if (this !== EventData_JsonCodec .lazyInstance.value) {
            return EventData_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        const key = Object.keys(obj)[0];
        switch (key) {
            case "Creation": return EventData_Creation_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Update": return EventData_Update_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Transition": return EventData_Transition_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Note": return EventData_Note_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Log": return EventData_Log_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Decision": return EventData_Decision_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Archive": return EventData_Archive_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Movement": return EventData_Movement_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Relation": return EventData_Relation_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "File": return EventData_File_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "FlowChange": return EventData_FlowChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Retirement": return EventData_Retirement_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Adoption": return EventData_Adoption_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Pass": return EventData_Pass_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
            default: throw new Error("Unknown ADT branch: " + key);
        }
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#EventData'
    public baboonTypeIdentifier() {
        return EventData_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_JsonCodec())
    public static get instance(): EventData_JsonCodec {
        return EventData_JsonCodec.lazyInstance.value
    }
}

export class EventData_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: EventData, writer: BaboonBinWriter): void {
        if (this !== EventData_UEBACodec.lazyInstance.value) {
            EventData_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (value instanceof EventData_Creation) {
                BinTools.writeByte(writer, 0);
                EventData_Creation_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Update) {
                BinTools.writeByte(writer, 1);
                EventData_Update_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Transition) {
                BinTools.writeByte(writer, 2);
                EventData_Transition_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Note) {
                BinTools.writeByte(writer, 3);
                EventData_Note_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Log) {
                BinTools.writeByte(writer, 4);
                EventData_Log_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Decision) {
                BinTools.writeByte(writer, 5);
                EventData_Decision_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Archive) {
                BinTools.writeByte(writer, 6);
                EventData_Archive_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Movement) {
                BinTools.writeByte(writer, 7);
                EventData_Movement_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Relation) {
                BinTools.writeByte(writer, 8);
                EventData_Relation_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_File) {
                BinTools.writeByte(writer, 9);
                EventData_File_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_FlowChange) {
                BinTools.writeByte(writer, 10);
                EventData_FlowChange_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Retirement) {
                BinTools.writeByte(writer, 11);
                EventData_Retirement_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Adoption) {
                BinTools.writeByte(writer, 12);
                EventData_Adoption_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof EventData_Pass) {
                BinTools.writeByte(writer, 13);
                EventData_Pass_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
        throw new Error("Unhandled ADT branch: " + (value as {constructor?: {name?: string}}).constructor?.name);
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData {
        if (this !== EventData_UEBACodec .lazyInstance.value) {
            return EventData_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const tag = BinTools.readByte(reader);
        switch (tag) {
            case 0: return EventData_Creation_UEBACodec.instance.decode(ctx, reader)
                case 1: return EventData_Update_UEBACodec.instance.decode(ctx, reader)
                case 2: return EventData_Transition_UEBACodec.instance.decode(ctx, reader)
                case 3: return EventData_Note_UEBACodec.instance.decode(ctx, reader)
                case 4: return EventData_Log_UEBACodec.instance.decode(ctx, reader)
                case 5: return EventData_Decision_UEBACodec.instance.decode(ctx, reader)
                case 6: return EventData_Archive_UEBACodec.instance.decode(ctx, reader)
                case 7: return EventData_Movement_UEBACodec.instance.decode(ctx, reader)
                case 8: return EventData_Relation_UEBACodec.instance.decode(ctx, reader)
                case 9: return EventData_File_UEBACodec.instance.decode(ctx, reader)
                case 10: return EventData_FlowChange_UEBACodec.instance.decode(ctx, reader)
                case 11: return EventData_Retirement_UEBACodec.instance.decode(ctx, reader)
                case 12: return EventData_Adoption_UEBACodec.instance.decode(ctx, reader)
                case 13: return EventData_Pass_UEBACodec.instance.decode(ctx, reader)
            default: throw new Error("Unknown ADT branch tag: " + tag);
        }
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return EventData_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return EventData_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#EventData'
    public baboonTypeIdentifier() {
        return EventData_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#EventData'
    public baboonAdtTypeIdentifier() {
        return EventData_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new EventData_UEBACodec())
    public static get instance(): EventData_UEBACodec {
        return EventData_UEBACodec.lazyInstance.value
    }
}